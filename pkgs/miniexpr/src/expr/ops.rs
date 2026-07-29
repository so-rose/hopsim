// hopsim: ops.rs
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

//! Implements various operations on [`Expr`], including overloads that make it
//! much more convenient to work with Rust code.

use super::Expr;
use crate::{
	Abs, Arg, BinaryOp, Cbrt, Constant, Cos, Cosh, Dot, Exp, Exp2, ExpM1,
	HasPhysicalConstants, Ln, Log2, Log10, Magnitude, Max, Min, Op, Pow, Recip,
	Round, Sin, Sinh, Sqrt, Tan, Tanh, UnaryMax, UnaryMin, UnaryOp,
};
use allocator_api2::alloc::Allocator;

//####################
//# - impl: Fallible Operators
//# ###################
impl<T, A> Expr<T, A>
where
	A: Allocator,
{
	/// Attempt to apply a binary operation between two expressions.
	pub fn try_binary_op_with_expr<AR: Allocator>(
		mut self,
		op: BinaryOp,
		rhs: Expr<T, AR>,
	) -> Result<Self, OpError> {
		// Ensure there are enough variable slots available for both expressions
		// to be able to independently access all of their variables within one
		// new expression.
		let (vars_in_lhs, vars_in_rhs) =
			(self.count_of_vars(), rhs.count_of_vars());
		let required_vars = vars_in_lhs + vars_in_rhs;
		if required_vars > Op::max_vars_per_expr() {
			Err(OpError::ReqVarsExceedsMax { required_vars })?
		}

		// Ensure enough capacity is reserved to fill `ops` with `rhs_ops`,
		// as well as one extra operation.
		let min_ops_capacity = self
			.ops()
			.len()
			.checked_add(rhs.ops().len())
			.ok_or({
				core::hint::cold_path();
				OpError::ReqOpsCapacityExceedsUMax
			})?
			.checked_add(1)
			.ok_or({
				core::hint::cold_path();
				OpError::ReqOpsCapacityExceedsUMax
			})?;
		self.try_ensure_ops_capacity(min_ops_capacity)
			.map_err(OpError::OpsMallocFailed)?;

		// Ensure enough capacity is reserved to fill `values` with
		// `rhs_values`.
		let min_values_capacity =
			self.values().len().checked_add(rhs.values().len()).ok_or({
				core::hint::cold_path();
				OpError::ReqOpsCapacityExceedsUMax
			})?;
		self.try_ensure_values_capacity(min_values_capacity)
			.map_err(OpError::ValuesMallocFailed)?;

		// Extract the RHS expr into its raw parts.
		let (rhs_ops, rhs_values) = rhs.into_parts();

		// TODO: Rewrite RHS variable operations to fit into available variables
		// on LHS.
		// - First we should make a LUT of RHS vars to LHS vars.
		// - Then, we just iterate over RHS ops and rename any load/store of
		//   vars with the altered numbers.
		// When that is done, we can remove this conditional panic.
		// Until then, it will be generally UNSOUND to use make use of
		// operations between two expressions that BOTH have variables.
		if vars_in_lhs > 0 && vars_in_rhs > 0 {
			todo!(
				"binary operations between expressions that both have \
				 variables are not yet implemented"
			)
		}

		// SAFETY: This is safe because of the manual capacity reservation.
		unsafe { self.fill_ops_unchecked(rhs_ops) }
		// SAFETY: This is safe because of the manual capacity reservation.
		unsafe { self.fill_ops_unchecked([op.into()]) }
		// SAFETY: This is safe because of the manual capacity reservation.
		unsafe { self.fill_values_unchecked(rhs_values) }

		Ok(self)
	}

	/// Attempt to apply a binary operation between an expression and a value.
	pub fn try_binary_op_with_value(
		mut self,
		op: BinaryOp,
		value: T,
	) -> Result<Self, OpError> {
		// Ensure enough capacity is reserved to fill `ops` with two extra ops.
		let min_ops_capacity = self.ops().len().checked_add(2).ok_or({
			core::hint::cold_path();
			OpError::ReqOpsCapacityExceedsUMax
		})?;
		self.try_ensure_ops_capacity(min_ops_capacity)
			.map_err(OpError::OpsMallocFailed)?;

		// Ensure enough capacity is reserved to fill `values` with one extra
		// constant.
		let min_values_capacity =
			self.values().len().checked_add(1).ok_or({
				core::hint::cold_path();
				OpError::ReqOpsCapacityExceedsUMax
			})?;
		self.try_ensure_values_capacity(min_values_capacity)
			.map_err(OpError::ValuesMallocFailed)?;

		// SAFETY: This is safe because of the manual capacity reservation.
		unsafe { self.fill_ops_unchecked([Op::Constant, op.into()]) }
		// SAFETY: This is safe because of the manual capacity reservation.
		unsafe { self.fill_values_unchecked([value]) }

		Ok(self)
	}

	/// Attempt to apply a binary operation between an expression and a
	/// predefined constant.
	pub fn try_binary_op_with_constant(
		mut self,
		op: BinaryOp,
		constant_op: Constant,
	) -> Result<Self, OpError> {
		// Ensure enough capacity is reserved to fill `ops` with two extra ops.
		let min_ops_capacity = self.ops().len().checked_add(2).ok_or({
			core::hint::cold_path();
			OpError::ReqOpsCapacityExceedsUMax
		})?;
		self.try_ensure_ops_capacity(min_ops_capacity)
			.map_err(OpError::OpsMallocFailed)?;

		// SAFETY: This is safe because of the manual capacity reservation
		// above.
		unsafe { self.fill_ops_unchecked([constant_op.into(), op.into()]) }

		Ok(self)
	}

	/// Attempt to apply a binary operation between an expression and a new
	/// expression argument.
	pub fn try_binary_op_with_arg(
		mut self,
		op: BinaryOp,
	) -> Result<Self, OpError> {
		// Ensure enough capacity is reserved to fill `ops` with two extra ops.
		let min_ops_capacity = self.ops().len().checked_add(2).ok_or({
			core::hint::cold_path();
			OpError::ReqOpsCapacityExceedsUMax
		})?;
		self.try_ensure_ops_capacity(min_ops_capacity)
			.map_err(OpError::OpsMallocFailed)?;

		// SAFETY: This is safe because of the manual capacity reservation
		// above.
		unsafe { self.fill_ops_unchecked([Op::Arg, op.into()]) }

		Ok(self)
	}

	/// Attempt to apply a unary operation to the expression.
	pub fn try_unary_arg(mut self, op: UnaryOp) -> Result<Self, OpError> {
		// Ensure enough capacity is reserved to fill `ops` with two extra ops.
		let min_ops_capacity = self.ops().len().checked_add(1).ok_or({
			core::hint::cold_path();
			OpError::ReqOpsCapacityExceedsUMax
		})?;
		self.try_ensure_ops_capacity(min_ops_capacity)
			.map_err(OpError::OpsMallocFailed)?;

		// SAFETY: This is safe because of the manual capacity reservation
		// above.
		unsafe { self.fill_ops_unchecked([op.into()]) }

		Ok(self)
	}
}

//####################
//# - impl: Zero-Operator w/num_traits::Zero
//# ###################
impl<T, A> Expr<T, A>
where
	T: num_traits::Zero,
	A: Allocator + Clone,
{
	/// Create a new expression that contains and evaluates to
	/// a single value, `T::zero()`.
	pub fn zero_in(allocator: A) -> Result<Self, &'static str> {
		Self::try_value_in(allocator, T::zero())
	}
}

impl<T, A> num_traits::Zero for Expr<T, A>
where
	T: PartialEq + num_traits::Zero,
	A: Allocator + Clone + Default,
{
	/// Equivalent of [`Self::zero_in`], with the default allocator.
	///
	/// # Panics
	/// Panics if memory cannot be allocated for the new zeroed expression.
	fn zero() -> Self {
		Self::zero_in(A::default()).unwrap()
	}

	/// Whether this expression consists of a single constant exactly equal
	/// to `T::zero()`.
	///
	/// Note that even if this expression evaluates to `T::zero()`, this method
	/// will not always return `true`. It will **only** return `true` if this
	/// expression contains exactly one constant, which is equal to `T::zero()`,
	/// and if that constant is accompanied by exactly one operation,
	/// [`Op::Constant`]. [`Op::Constant`].
	fn is_zero(&self) -> bool {
		self.ops().len() == 1
			&& *self.ops().first().unwrap() == Op::Constant
			&& self.values().len() == 1
			&& self.values().first().unwrap() == &T::zero()
	}
}

// TODO: One-Operator

//####################
//# - impl: Binary Ops (RHS = Expr<T>)
//# ###################
/// Implements a binary operation on [`Expr`] w/another [`Expr`] as the
/// right-hand side.
macro_rules! impl_binary_op_with_expr {
	($trait:path, $ttrait:path, $method:ident, $op:path) => {
		impl<T, AL, AR> $trait for Expr<T, AL>
		where
			T: $ttrait,
			AL: Allocator,
			AR: Allocator,
		{
			type Output = Self;

			/// Apply a binary operation between two expressions.
			///
			/// # Panics
			/// This method will panic whenever
			/// [`Self::try_binary_op_with_expr`] returns an error.
			fn $method(self, rhs: Expr<T, AR>) -> Self::Output {
				self.try_binary_op_with_expr($op.into(), rhs).unwrap()
			}
		}
	};
}

impl_binary_op_with_expr!(
	core::ops::Add<Expr<T, AR>>,
	core::ops::Add,
	add,
	BinaryOp::Add
);
impl_binary_op_with_expr!(
	core::ops::Sub<Expr<T, AR>>,
	core::ops::Sub,
	sub,
	BinaryOp::Sub
);
impl_binary_op_with_expr!(
	core::ops::Mul<Expr<T, AR>>,
	core::ops::Mul,
	mul,
	BinaryOp::Mul
);
impl_binary_op_with_expr!(
	core::ops::Div<Expr<T, AR>>,
	core::ops::Div,
	div,
	BinaryOp::Div
);
impl_binary_op_with_expr!(
	core::ops::Rem<Expr<T, AR>>,
	core::ops::Rem,
	rem,
	BinaryOp::Rem
);
impl_binary_op_with_expr!(Pow<Expr<T, AR>>, Pow, pow, BinaryOp::Pow);
impl_binary_op_with_expr!(Min<Expr<T, AR>>, Min, min, BinaryOp::Min);
impl_binary_op_with_expr!(Max<Expr<T, AR>>, Max, max, BinaryOp::Max);
impl_binary_op_with_expr!(Dot<Expr<T, AR>>, Dot, dot, BinaryOp::Dot);

//####################
//# - impl: Binary Ops (RHS = T)
//# ###################
/// Implements a binary operation on [`Expr`] w/a single value `T` as the
/// right-hand side.
macro_rules! impl_binary_op_with_value {
	($trait:path, $ttrait:path, $method:ident, $op:path) => {
		impl<T, A> $trait for Expr<T, A>
		where
			T: $ttrait,
			A: Allocator,
		{
			type Output = Self;

			/// Apply a binary operation between an expression and a value.
			///
			/// # Panics
			/// This method will panic whenever
			/// [`Self::try_binary_op_with_expr`] returns an error.
			fn $method(self, rhs: T) -> Self::Output {
				self.try_binary_op_with_value($op.into(), rhs).unwrap()
			}
		}
	};
}

impl_binary_op_with_value!(
	core::ops::Add<T>,
	core::ops::Add,
	add,
	BinaryOp::Add
);
impl_binary_op_with_value!(
	core::ops::Sub<T>,
	core::ops::Sub,
	sub,
	BinaryOp::Sub
);
impl_binary_op_with_value!(
	core::ops::Mul<T>,
	core::ops::Mul,
	mul,
	BinaryOp::Mul
);
impl_binary_op_with_value!(
	core::ops::Div<T>,
	core::ops::Div,
	div,
	BinaryOp::Div
);
impl_binary_op_with_value!(
	core::ops::Rem<T>,
	core::ops::Rem,
	rem,
	BinaryOp::Rem
);
impl_binary_op_with_value!(Pow<T>, Pow, pow, BinaryOp::Pow);
impl_binary_op_with_value!(Min<T>, Min, min, BinaryOp::Min);
impl_binary_op_with_value!(Max<T>, Max, max, BinaryOp::Max);
impl_binary_op_with_value!(Dot<T>, Dot, dot, BinaryOp::Dot);

//####################
//# - impl: Binary Ops (RHS = miniexpr::Constant)
//# ###################
/// Implements a binary operation on [`Expr`] w/[`crate::Constant`] as the
/// right-hand side.
macro_rules! impl_binary_op_with_constant {
	($trait:path, $ttrait:path, $method:ident, $op:path) => {
		impl<T, A> $trait for Expr<T, A>
		where
			T: $ttrait,
			A: Allocator,
		{
			type Output = Self;

			/// Apply a binary operation between an expression and a predefined
			/// constant.
			///
			/// # Panics
			/// This method will panic whenever
			/// [`Self::try_binary_op_with_constant`] returns an error.
			fn $method(self, rhs: Constant) -> Self::Output {
				self.try_binary_op_with_constant($op.into(), rhs).unwrap()
			}
		}
	};
}

impl_binary_op_with_constant!(
	core::ops::Add<Constant>,
	core::ops::Add,
	add,
	BinaryOp::Add
);
impl_binary_op_with_constant!(
	core::ops::Sub<Constant>,
	core::ops::Sub,
	sub,
	BinaryOp::Sub
);
impl_binary_op_with_constant!(
	core::ops::Mul<Constant>,
	core::ops::Mul,
	mul,
	BinaryOp::Mul
);
impl_binary_op_with_constant!(
	core::ops::Div<Constant>,
	core::ops::Div,
	div,
	BinaryOp::Div
);
impl_binary_op_with_constant!(
	core::ops::Rem<Constant>,
	core::ops::Rem,
	rem,
	BinaryOp::Rem
);
impl_binary_op_with_constant!(Pow<Constant>, Pow, pow, BinaryOp::Pow);
impl_binary_op_with_constant!(Min<Constant>, Min, min, BinaryOp::Min);
impl_binary_op_with_constant!(Max<Constant>, Max, max, BinaryOp::Max);
impl_binary_op_with_constant!(Dot<Constant>, Dot, dot, BinaryOp::Dot);

//####################
//# - impl: Binary Ops (RHS = miniexpr::Arg)
//# ###################
/// Implements a binary operation on [`Expr`] w/[`crate::Arg`], a new argument,
/// as the right-hand side.
macro_rules! impl_binary_op_with_arg {
	($trait:path, $ttrait:path, $method:ident, $op:path) => {
		impl<T, A> $trait for Expr<T, A>
		where
			T: HasPhysicalConstants + $ttrait,
			A: Allocator,
		{
			type Output = Self;

			/// Apply a binary operation between an expression and a new
			/// argument.
			///
			/// # Panics
			/// This method will panic whenever [`Self::try_binary_op_with_arg`]
			/// returns an error.
			fn $method(self, _rhs: Arg) -> Self::Output {
				self.try_binary_op_with_arg($op.into()).unwrap()
			}
		}
	};
}

impl_binary_op_with_arg!(
	core::ops::Add<Arg>,
	core::ops::Add,
	add,
	BinaryOp::Add
);
impl_binary_op_with_arg!(
	core::ops::Sub<Arg>,
	core::ops::Sub,
	sub,
	BinaryOp::Sub
);
impl_binary_op_with_arg!(
	core::ops::Mul<Arg>,
	core::ops::Mul,
	mul,
	BinaryOp::Mul
);
impl_binary_op_with_arg!(
	core::ops::Div<Arg>,
	core::ops::Div,
	div,
	BinaryOp::Div
);
impl_binary_op_with_arg!(
	core::ops::Rem<Arg>,
	core::ops::Rem,
	rem,
	BinaryOp::Rem
);
impl_binary_op_with_arg!(Pow<Arg>, Pow, pow, BinaryOp::Pow);
impl_binary_op_with_arg!(Min<Arg>, Min, min, BinaryOp::Min);
impl_binary_op_with_arg!(Max<Arg>, Max, max, BinaryOp::Max);
impl_binary_op_with_arg!(Dot<Arg>, Dot, dot, BinaryOp::Dot);

//####################
//# - impl: Unary Ops
//# ###################
/// Implements a unary operation on [`Expr`], by binding it to an equivalent
/// [`Op`].
macro_rules! impl_unary_op {
	($trait:path, $method:ident, $op:path) => {
		impl<T> $trait for Expr<T>
		where
			T: $trait,
		{
			type Output = Self;

			/// Construct a new expression, by applying this operation.
			///
			/// # Panics
			/// This method will panic in the following cases:
			/// - If `self.ops` cannot be extended by one, due to memory
			///   allocation failure.
			fn $method(self) -> Self::Output {
				self.try_unary_arg($op).unwrap()
			}
		}
	};
}

impl_unary_op!(core::ops::Neg, neg, UnaryOp::Neg);
impl_unary_op!(Abs, abs, UnaryOp::Abs);
impl_unary_op!(Recip, recip, UnaryOp::Recip);
impl_unary_op!(Sqrt, sqrt, UnaryOp::Sqrt);
impl_unary_op!(Cbrt, cbrt, UnaryOp::Cbrt);
impl_unary_op!(Round, round, UnaryOp::Round);
impl_unary_op!(UnaryMin, unary_min, UnaryOp::UnaryMin);
impl_unary_op!(UnaryMax, unary_max, UnaryOp::UnaryMax);
impl_unary_op!(Magnitude, magnitude, UnaryOp::Magnitude);
impl_unary_op!(Exp, exp, UnaryOp::Exp);
impl_unary_op!(ExpM1, exp_m1, UnaryOp::ExpM1);
impl_unary_op!(Exp2, exp2, UnaryOp::Exp2);
impl_unary_op!(Ln, ln, UnaryOp::Ln);
impl_unary_op!(Log2, log2, UnaryOp::Log2);
impl_unary_op!(Log10, log10, UnaryOp::Log10);
impl_unary_op!(Cos, cos, UnaryOp::Cos);
impl_unary_op!(Sin, sin, UnaryOp::Sin);
impl_unary_op!(Tan, tan, UnaryOp::Tan);
impl_unary_op!(Cosh, cosh, UnaryOp::Cosh);
impl_unary_op!(Sinh, sinh, UnaryOp::Sinh);
impl_unary_op!(Tanh, tanh, UnaryOp::Tanh);

//####################
//# - enum: Operator Errors
//# ###################
/// Error encountered while building an expression using a binary operation.
#[derive(Debug, Clone, thiserror::Error)]
pub enum OpError {
	/// Encountered when the newly required number of variables would exceed
	/// [`Op::max_vars_per_expr`].
	#[error(
		"unable to implement binary op, since the final expression would \
		 require too many variables ({required_vars:?} variables)"
	)]
	ReqVarsExceedsMax {
		/// Number of variables that would be required by the final expression,
		/// if that amount did not exceed the total.
		required_vars: usize,
	},

	/// Encountered when the newly required number of operations would exceed
	/// [`usize::MAX`].
	#[error(
		"unable to implement binary op, since that would make the final \
		 expression's `ops.capacity() > usize::MAX`"
	)]
	ReqOpsCapacityExceedsUMax,

	/// Encountered when the newly required number of operations would exceed
	/// [`usize::MAX`].
	#[error(
		"unable to implement binary op, since that would make the final \
		 expression's `values.capacity() > usize::MAX`"
	)]
	ReqValuesCapacityExceedsUMax,

	/// Encountered when memory could not be allocated for one additional
	/// operation.
	#[error("unable to allocate memory for the store-variable operation")]
	OpsMallocFailed(allocator_api2::collections::TryReserveError),

	/// Encountered when memory could not be allocated for one additional
	/// operation.
	#[error("unable to allocate memory for the store-variable operation")]
	ValuesMallocFailed(allocator_api2::collections::TryReserveError),
}
