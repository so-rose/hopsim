// hopsim: var.rs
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

//! Implements various -related types and operations on [`Expr`].

use super::{Expr, ops::OpError};
use crate::Var;
use allocator_api2::alloc::Allocator;

//####################
//# - struct: Variable "Stub"
//# ###################
/// Representation of a variable derived from an expression, which permits
/// generating new "variable expressions" for use in more complicated
/// expressions.
pub struct VarExprStub<T, A>
where
	A: Allocator,
{
	/// Variable represented by this stub.
	var: Var,

	/// Original expression to insert the first time [`Self::mv`] or
	/// [`Self::cp`] is used.
	///
	/// Non-`None` before the first usage of [`Self::mv`] or [`Self::cp`].
	expr: Option<Expr<T, A>>,

	/// Allocators to use for generated expression.
	///
	/// Non-`None` after the first usage of [`Self::cp`].
	allocator: A,
}

impl<T, A> core::fmt::Debug for VarExprStub<T, A>
where
	T: core::fmt::Debug,
	A: Allocator + core::fmt::Debug,
{
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		f.debug_struct("VarStub")
			.field("var", &self.var)
			.field("expr", &self.expr)
			.field("allocator", &self.allocator)
			.finish()
	}
}

impl<T, A> Clone for VarExprStub<T, A>
where
	T: Clone,
	A: Allocator + Clone,
{
	fn clone(&self) -> Self {
		Self {
			var: self.var,
			expr: self.expr.clone(),
			allocator: self.allocator.clone(),
		}
	}
}

impl<T, A> VarExprStub<T, A>
where
	A: Allocator + Clone,
{
	/// Attempt to generate a variable expression, whose first instruction is
	/// to load an existing variable (w/move) for further use.
	pub fn try_mv(mut self) -> Result<Expr<T, A>, VarExprStubError> {
		match self.expr.take() {
			Some(mut expr) => {
				// Ensure enough capacity is reserved to fill `ops` with a
				// variable-move operation (currently it ends w/variable-store).
				let min_ops_capacity =
					expr.ops().len().checked_add(1).ok_or({
						core::hint::cold_path();
						OpError::ReqOpsCapacityExceedsUMax
					})?;
				expr.try_ensure_ops_capacity(min_ops_capacity)
					.map_err(OpError::OpsMallocFailed)?;

				// SAFETY: This is safe because of the manual capacity
				// reservation.
				unsafe { expr.fill_ops_unchecked([self.var.load_op()]) };
				// TODO: Use a more dedicated 'move_op', not simply 'load_op'.

				Ok(expr)
			}
			None => Expr::try_mv_var_in(self.allocator, self.var)
				.map_err(VarExprStubError::CreateMoveVarExpr),
		}
	}

	/// Attempt to generate a variable expression, whose first instruction is
	/// to load an existing variable (w/copy) for further use.
	pub fn try_cp(&mut self) -> Result<Expr<T, A>, VarExprStubError> {
		match self.expr.take() {
			Some(mut expr) => {
				// Ensure enough capacity is reserved to fill `ops` with a
				// variable-move operation (currently it ends w/variable-store).
				let min_ops_capacity =
					expr.ops().len().checked_add(1).ok_or({
						core::hint::cold_path();
						OpError::ReqOpsCapacityExceedsUMax
					})?;
				expr.try_ensure_ops_capacity(min_ops_capacity)
					.map_err(OpError::OpsMallocFailed)?;

				// SAFETY: This is safe because of the manual capacity
				// reservation.
				unsafe { expr.fill_ops_unchecked([self.var.load_op()]) };
				// TODO: Use a more dedicated 'copy_op', not simply 'load_op'.

				Ok(expr)
			}
			None => Expr::try_cp_var_in(self.allocator.clone(), self.var)
				.map_err(VarExprStubError::CreateCopyVarExpr),
		}
	}
	/// Invallible variant of [`Self::try_mv`].
	///
	/// # Panics
	/// Panics when [`Self::try_mv`] would error.
	pub fn mv(self) -> Expr<T, A> {
		self.try_mv().expect(
			"unable to generate copy-based variable-expression while building \
			 expression",
		)
	}

	/// Invallible variant of [`Self::try_cp`].
	///
	/// # Panics
	/// Panics when [`Self::try_cp`] would error.
	pub fn cp(&mut self) -> Expr<T, A> {
		self.try_cp().expect(
			"unable to generate copy-based variable-expression while building \
			 expression",
		)
	}
}

/// Error encountered while generating a variable expression from a variable
/// stub.
#[derive(Debug, Clone, thiserror::Error)]
pub enum VarExprStubError {
	/// Encountered while performing actions related to the variable-expr
	/// generation operation.
	#[error(transparent)]
	Op(#[from] OpError),

	/// Encountered while trying to create a variable expression w/move
	/// instruction.
	#[error(
		"unable to create a variable expression for loading variable by moving"
	)]
	CreateMoveVarExpr(&'static str),

	/// Encountered while trying to create a variable expression w/copy
	/// instruction.
	#[error(
		"unable to create a variable expression for loading variable by \
		 copying"
	)]
	CreateCopyVarExpr(&'static str),
}

//####################
//# - impl: Variable Operations on Expr
//# ###################
impl<T, A> Expr<T, A>
where
	T: PartialEq,
	A: Allocator + Clone,
{
	/// Store the current expression output in an available variable slot,
	/// returning a [`VarStub`] so it can be used to continue building an
	/// expression.
	pub fn try_store(mut self) -> Result<VarExprStub<T, A>, VarStoreOpError> {
		// Determine if the given variable already has data stored within it.
		//
		// NOTE: For simplicity, we've decided that all variable slots in valid
		// expressions are "write-once". This eliminates the need to track
		// "liveness" and other nonsense that isn't required for simple and
		// fast, expression-evaluation.
		match self.next_unused_var() {
			Some(var) => {
				// Ensure enough capacity is reserved to fill `ops` with one
				// operation, the variable-store operation.
				let min_ops_capacity =
					self.ops().len().checked_add(1).ok_or({
						core::hint::cold_path();
						VarStoreOpError::ReqOpsCapacityExceedsUMax
					})?;
				self.try_ensure_ops_capacity(min_ops_capacity)
					.map_err(VarStoreOpError::OpsMallocFailed)?;

				// Fill `ops` with a variable-store operation.
				//
				// SAFETY: This is safe because of the manual capacity
				// reservation above.
				unsafe { self.fill_ops_unchecked([var.store_op()]) }

				let allocator = self.clone_allocator();
				Ok(VarExprStub {
					var,
					expr: Some(self),
					allocator,
				})
			}
			None => Err(VarStoreOpError::NoAvailableVarSlot),
		}
		// if !self.ops().contains(&var.store_op()) {
		// 	// Ensure enough capacity is reserved to fill `ops` with two extra
		// ops. 	let min_ops_capacity = self.ops().len().checked_add(2).ok_or({
		// 		core::hint::cold_path();
		// 		VarStoreOpError::ReqOpsCapacityExceedsUMax
		// 	})?;
		// 	self.try_ensure_ops_capacity(min_ops_capacity)
		// 		.map_err(VarStoreOpError::OpsMallocFailed)?;

		// 	// SAFETY: This is safe because of the manual capacity reservation
		// above. 	unsafe { self.fill_ops_unchecked([var.store_op(),
		// var.load_op()]) }

		// 	Ok(self)
		//} else {
		// 	Err(VarStoreOpError::NoAvailableVarSlot)
		//}
	}

	/// Equivalent to [`Self::try_store_in_var`], but panics on error.
	pub fn store(self) -> VarExprStub<T, A> {
		self.try_store().unwrap()
	}
}

/// Error encountered while trying to compose a variable-store operation onto an
/// expression.
#[derive(Debug, Clone, thiserror::Error)]
pub enum VarStoreOpError {
	/// Encountered when the variable-store operation would overwrite an
	/// existing variable.
	///
	/// In valid expressions, each variable may only be written to exactly once.
	#[error(
		"unable to store expression to a variable, since all variable slots \
		 are already in use"
	)]
	NoAvailableVarSlot,

	/// Encountered when memory could not be allocated for one additional
	/// operation.
	#[error("unable to allocate memory for the store-variable operation")]
	OpsMallocFailed(#[from] allocator_api2::collections::TryReserveError),

	/// Encountered when the newly required number of operations would exceed
	/// [`usize::MAX`].
	#[error(
		"unable to compose var-store, since that would make the final \
		 expression's `ops.capacity() > usize::MAX`"
	)]
	ReqOpsCapacityExceedsUMax,
}
