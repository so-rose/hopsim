// hopsim: ty.rs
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

//! Simple type representing an object that might be a scalar, vector, or
//! matrix.

//####################
//# - enum: Shaped Value
//# ###################
/// Value that might be a scalar, vector, or some kind of square matrix.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Shaped<T, const DIMS: usize> {
	/// Behaves like a scalar value w/type `T`.
	Scalar(T),
	/// Behaves like a row-vector w/elements of type `T`.
	RowVec([T; DIMS]),
	/// Behaves like a col-vector w/elements of type `T`.
	ColVec([T; DIMS]),
	/// Behaves like a diagonal matrix w/elements of type `T`.
	DiagMat([T; DIMS]),
	/// Behaves like a square row-major matrix w/elements of type `T`.
	SqRowMat([[T; DIMS]; DIMS]),
	/// Behaves like a square column-major matrix w/elements of type `T`.
	SqColMat([[T; DIMS]; DIMS]),
}

//####################
//# - impl: Default (w/fallible variant)
//# ###################
impl<T, const DIMS: usize> Default for Shaped<T, DIMS>
where
	T: Default,
{
	fn default() -> Self {
		Shaped::Scalar(T::default())
	}
}

//####################
//# - impl(s): Number Traits
//# ###################
impl<T, const DIMS: usize> num_traits::FromPrimitive for Shaped<T, DIMS>
where
	T: num_traits::FromPrimitive,
{
	fn from_i8(n: i8) -> Option<Self> {
		T::from_i8(n).map(Shaped::Scalar)
	}
	fn from_i16(n: i16) -> Option<Self> {
		T::from_i16(n).map(Shaped::Scalar)
	}
	fn from_i32(n: i32) -> Option<Self> {
		T::from_i32(n).map(Shaped::Scalar)
	}
	fn from_i64(n: i64) -> Option<Self> {
		T::from_i64(n).map(Shaped::Scalar)
	}
	fn from_i128(n: i128) -> Option<Self> {
		T::from_i128(n).map(Shaped::Scalar)
	}
	fn from_isize(n: isize) -> Option<Self> {
		T::from_isize(n).map(Shaped::Scalar)
	}
	fn from_u8(n: u8) -> Option<Self> {
		T::from_u8(n).map(Shaped::Scalar)
	}
	fn from_u16(n: u16) -> Option<Self> {
		T::from_u16(n).map(Shaped::Scalar)
	}
	fn from_u32(n: u32) -> Option<Self> {
		T::from_u32(n).map(Shaped::Scalar)
	}
	fn from_u64(n: u64) -> Option<Self> {
		T::from_u64(n).map(Shaped::Scalar)
	}
	fn from_u128(n: u128) -> Option<Self> {
		T::from_u128(n).map(Shaped::Scalar)
	}
	fn from_usize(n: usize) -> Option<Self> {
		T::from_usize(n).map(Shaped::Scalar)
	}
	fn from_f32(n: f32) -> Option<Self> {
		T::from_f32(n).map(Shaped::Scalar)
	}
	fn from_f64(n: f64) -> Option<Self> {
		T::from_f64(n).map(Shaped::Scalar)
	}
}

//####################
//# - impl: Variant Take/Unwrap Methods
//# ###################
/// Convenience macro used to implement `try_take_*` and `unwrap_*` methods on
/// [`Shaped`], including a sensible error type.
macro_rules! impl_take_and_unwrap_variant {
	($try_take:ident, $unwrap:ident, $inner_type:ty, $error:ident, $variant:ident, $docname:literal) => {
		impl<T, const DIMS: usize> Shaped<T, DIMS> {
			#[doc = concat!(r"Attempt to take a ", $docname, r" value out of this [`Shaped`].")]
			pub fn $try_take(self) -> Result<$inner_type, $error<T, DIMS>> {
				match self {
					Self::$variant(raw) => Ok(raw),
					_ => Err($error(self)),
				}
			}
		}
		impl<T, const DIMS: usize> Shaped<T, DIMS> where T: core::fmt::Debug {
			#[doc = concat!(r"Infallible alias for [`Self::", stringify!($try_take), r"`].")]
			#[doc = r""]
			#[doc = r"# Panics"]
			#[doc = concat!(r"When [`Self::", stringify!($try_take), r"`] would return an error.")]
			pub fn $unwrap(self) -> $inner_type {
				self.$try_take().unwrap()
			}
		}

		#[doc = concat!(r"Error encountered during [`Shaped::", stringify!($try_take), r"`].")]
		#[derive(Debug, Clone, thiserror::Error)]
		#[error("unable to take out (extract) a {docname} from a [`Shaped`]", docname = $docname)]
		pub struct $error<T, const DIMS: usize>(Shaped<T, DIMS>);
	}
}

impl_take_and_unwrap_variant!(
	try_take_scalar,
	unwrap_scalar,
	T,
	TakeScalarError,
	Scalar,
	"scalar"
);
impl_take_and_unwrap_variant!(
	try_take_rowvec,
	unwrap_rowvec,
	[T; DIMS],
	TakeRowVecError,
	RowVec,
	"row vector"
);
impl_take_and_unwrap_variant!(
	try_take_colvec,
	unwrap_colvec,
	[T; DIMS],
	TakeColVecError,
	ColVec,
	"column vector"
);
impl_take_and_unwrap_variant!(
	try_take_diagmat,
	unwrap_diagmat,
	[T; DIMS],
	TakeDiagMatError,
	DiagMat,
	"diagonal matrix"
);
impl_take_and_unwrap_variant!(
	try_take_sqrowmat,
	unwrap_sqrowmat,
	[[T; DIMS]; DIMS],
	TakeSqRowMatError,
	SqRowMat,
	"square row-major matrix"
);
impl_take_and_unwrap_variant!(
	try_take_sqcolmat,
	unwrap_sqcolmat,
	[[T; DIMS]; DIMS],
	TakeSqColMatError,
	SqColMat,
	"square column-major matrix"
);

/// Error encountered during one of the `try_take_*` methods of [`Shaped`],
/// when the inner variant was not found to be the same as the variant whose
/// extraction was requested.
#[derive(Debug, Clone, thiserror::Error)]
pub enum TakeVariantError<T, const DIMS: usize> {
	/// Alias for [`TakeScalarError`].
	#[error(transparent)]
	Scalar(#[from] TakeScalarError<T, DIMS>),

	/// Alias for [`TakeRowVecError`].
	#[error(transparent)]
	RowVec(#[from] TakeRowVecError<T, DIMS>),

	/// Alias for [`TakeColVecError`].
	#[error(transparent)]
	ColVec(#[from] TakeColVecError<T, DIMS>),

	/// Alias for [`TakeDiagMatError`].
	#[error(transparent)]
	DiagMat(#[from] TakeDiagMatError<T, DIMS>),

	/// Alias for [`TakeSqRowMatError`].
	#[error(transparent)]
	SqRowMat(#[from] TakeSqRowMatError<T, DIMS>),

	/// Alias for [`TakeSqColMatError`].
	#[error(transparent)]
	SqColMat(#[from] TakeSqColMatError<T, DIMS>),
}
