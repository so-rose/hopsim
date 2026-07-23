// hopsim: convert.rs
// Copyright (C) 2026 hopsim Project Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

#![cfg(feature = "alloc")]

//! Defines conversions to and from [`crate::Expr`].

use super::Expr;
use allocator_api2::{alloc::Allocator, vec::Vec};

//####################
//# - trait: Convert from Expr
//####################
/// Fallible conversion from [`Expr`].
pub trait TryFromExpr<T, A>: Sized
where
	A: Allocator,
{
	/// Error type to use when the conversion fails.
	type Error: core::error::Error;

	/// Attempt to convert an [`Expr`] to this type.
	fn try_from_expr(expr: Expr<T, A>) -> Result<Self, Self::Error>;
}

impl<T, K, A> TryFromExpr<T, A> for Expr<K, A>
where
	K: From<T>,
	A: Allocator + Clone,
{
	type Error = TryConvertExprError;

	fn try_from_expr(expr: Expr<T, A>) -> Result<Self, Self::Error> {
		let (ops, old_constants) = expr.into_parts();
		let constants = {
			let mut constants: Vec<K, A> =
				Vec::new_in(old_constants.allocator().clone());
			constants.try_reserve(old_constants.len())?;

			for old_constant in old_constants {
				// Guaranteed to succeed, since 'try_reserve' made the space.
				let _ = constants.push_within_capacity(old_constant.into());
			}

			constants
		};

		Ok(unsafe { Self::from_parts_unchecked(ops, constants) })
	}
}

/// Error describing why an [`Expr`] to [`Expr`] conversion failed.
#[derive(Debug, Clone, thiserror::Error)]
pub enum TryConvertExprError {
	/// Unable to allocate enough memory to contain the constants of the converted expression.
	#[error("failed to allocate memory for post-cast constants")]
	AllocateConstants(#[from] allocator_api2::collections::TryReserveError),
}

//####################
//# - trait: Cast from Expr
//####################
/// Fallible, lossy cast from [`Expr`].
pub trait TryCastFromExpr<T, A>: Sized
where
	T: num_traits::NumCast,
	A: Allocator,
{
	/// Error type to use when the cast fails.
	type Error: core::error::Error;

	/// Attempt to cast an [`Expr`] to this type.
	fn try_cast_from_expr(expr: Expr<T, A>) -> Result<Self, Self::Error>;
}

impl<T, K, A> TryCastFromExpr<T, A> for Expr<K, A>
where
	T: num_traits::NumCast,
	K: num_traits::NumCast,
	A: Allocator + Clone,
{
	type Error = TryCastExprError;

	fn try_cast_from_expr(expr: Expr<T, A>) -> Result<Self, Self::Error> {
		let (ops, old_constants) = expr.into_parts();
		let constants = {
			let mut constants: Vec<K, A> =
				Vec::new_in(old_constants.allocator().clone());
			constants.try_reserve(old_constants.len())?;

			for old_constant in old_constants {
				// Guaranteed to succeed, since 'try_reserve' made the space.
				let _ = constants.push_within_capacity(
					num_traits::NumCast::from(old_constant).ok_or_else(|| {
						TryCastExprError::Cast {
							old_type_name: std::any::type_name::<T>(),
							new_type_name: std::any::type_name::<K>(),
						}
					})?,
				);
			}

			constants
		};

		Ok(unsafe { Self::from_parts_unchecked(ops, constants) })
	}
}

/// Error describing why an [`Expr`] to [`Expr`] cast failed.
#[derive(Debug, Clone, thiserror::Error)]
pub enum TryCastExprError {
	/// Unable to allocate enough memory to contain the constants of the converted expression.
	#[error("failed to allocate memory for post-cast constants")]
	AllocateConstants(#[from] allocator_api2::collections::TryReserveError),

	/// Unable to perform the cast in a sensible manner.
	#[error(
		"failed to cast constant of old type '{old_type_name}' to '{new_type_name}'"
	)]
	Cast {
		/// Name of the inner type (`T`) from which the cast was attempted.
		old_type_name: &'static str,
		/// Name of the inner type (`K`) to which the cast was attempted.
		new_type_name: &'static str,
	},
}

//####################
//# - trait: Convert to Expr
//####################
/// Fallible conversion to [`Expr`].
pub trait TryIntoExpr<K, A>: Sized
where
	A: Allocator,
{
	/// Error type to use when the conversion fails.
	type Error: core::error::Error;

	/// Attempt to convert this type to an [`Expr`].
	fn try_into_expr(self) -> Result<Expr<K, A>, Self::Error>;
}

impl<T, K, A> TryIntoExpr<K, A> for Expr<T, A>
where
	K: From<T>,
	A: Allocator + Clone,
{
	type Error = TryConvertExprError;

	fn try_into_expr(self) -> Result<Expr<K, A>, Self::Error> {
		Expr::try_from_expr(self)
	}
}

//####################
//# - trait: Cast to Expr
//####################
/// Fallible, lossy conversion to [`Expr`].
pub trait TryCastIntoExpr<K, A>: Sized
where
	K: num_traits::NumCast,
	A: Allocator,
{
	/// Error type to use when the cast fails.
	type Error: core::error::Error;

	/// Attempt to cast this type to an [`Expr`].
	fn try_cast_into_expr(self) -> Result<Expr<K, A>, Self::Error>;
}

impl<T, K, A> TryCastIntoExpr<K, A> for Expr<T, A>
where
	T: num_traits::NumCast,
	K: num_traits::NumCast,
	A: Allocator + Clone,
{
	type Error = TryCastExprError;

	fn try_cast_into_expr(self) -> Result<Expr<K, A>, Self::Error> {
		Expr::try_cast_from_expr(self)
	}
}
