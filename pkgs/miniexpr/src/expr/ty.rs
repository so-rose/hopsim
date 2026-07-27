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

#![cfg(feature = "alloc")]

//! Defines a fast and flexible expression, [`Expr`], which supports evaluation.

use crate::{Constant, Op, Var, VarStoreOp};
use allocator_api2::{alloc::Allocator, vec::Vec};
use strum::IntoEnumIterator;

//####################
//# - struct: Expression
//####################
/// General-purpose scalar-like expression which can be "evaluated".
///
/// Depending on the internal type, "evaluation" might compute a number,
/// a vector, a generated string of code, or something completely different.
///
/// # Choosing the Type
/// There is only one important restriction: The input and output of all scalar
/// operations **must be the same type** (aka. closed).
///
/// This is **surprisingly restrictive**:
/// - Integers: **Not Allowed**. For example, `Div(3, 2)` is not an integer.
/// - Reals: **Not Allowed**. General real numbers include `-1`, but
///   `sqrt(-1) = ?` has _no real solution_.
/// - Floats: **Allowed**. Wait, what? Well, `sqrt(-1) = NaN` is a perfectly valid
///   float. _Technically, floats represent extended reals_.
///
/// So long as this restriction is upheld, the utilized type may be anything
/// with "number-like" and "scalar-like" semantics:
/// - Any kind of numerical scalar incl. floats, floats with physical unit
///   metadata, complex numbers, etc. .
/// - Any kind of _vectorized_ numerical scalar operated on by-element.
/// - A string of characters representing code that's being build, one operation
///   at a time.
/// - A node of an AST representing an internal representation of a computer
///   program that's being generated.
///
/// # Representation
/// The expression is represented as operations and values, and laid out in
/// order to make evaluation straightforward.
///
/// # Memory
/// [`Expr`] stores expressions using two arrays:
/// - `ops`: A preallocated array of type `RealOp` and size `StackSize`.
/// - `consts`: A preallocated array of size `StackSize`.
///
/// To ensure lightweight memory usage, the discriminant of `RealOp` was manually
/// set to `u8`, aka. one byte.
/// Therefore, overhead of `RealExpr` is minimal:
///
/// - `total_bytes_consts = StackSize * sizeof(RealOp) = StackSize`
/// - `total_bytes_ops = StackSize * sizeof(T)`
/// - `total_bytes = total_bytes_ops + total_bytes_consts = StackSize + StackSize * sizeof(T)`
pub struct Expr<T, A: Allocator = allocator_api2::alloc::Global> {
	/// Operations to evaluate the expression with.
	ops: Vec<Op, A>,

	/// Values to evaluate the expression with.
	values: Vec<T, A>,
}

//####################
//# - impl[Debug | Clone]
//####################
impl<T, A> core::fmt::Debug for Expr<T, A>
where
	T: core::fmt::Debug,
	A: Allocator,
{
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		f.debug_struct("Expr")
			.field("ops", &self.ops)
			.field("values", &self.values)
			.finish()
	}
}

impl<T, A> Clone for Expr<T, A>
where
	T: Clone,
	A: Allocator + Clone,
{
	fn clone(&self) -> Self {
		Self {
			ops: self.ops.clone(),
			values: self.values.clone(),
		}
	}
}

//####################
//# - impl: Methods
//####################
impl<T, A> Expr<T, A>
where
	A: Allocator,
{
	//####################
	//# - Access
	//####################
	/// Consume the expression, extracting operations and values.
	#[inline]
	pub fn into_parts(self) -> (Vec<Op, A>, Vec<T, A>) {
		(self.ops, self.values)
	}

	/// Get expression operations as a slice.
	#[inline]
	pub fn ops(&self) -> &[Op] {
		&self.ops
	}
	/// Get expression values as a slice.
	#[inline]
	pub fn values(&self) -> &[T] {
		&self.values
	}

	/// Access the expression operations by mutable reference.
	///
	/// # Safety
	/// This method does not itself exhibit undefined behavior, but is nonetheless
	/// marked `unsafe`, since it allows arbitrary changes to [`Self::ops`].
	///
	/// This, in turn, might result in an invalid expression, and therefore undefined
	/// behavior from that point forward.
	#[inline]
	pub unsafe fn ops_mut(&mut self) -> &mut [Op] {
		&mut self.ops
	}
	/// Access the expression operations by mutable reference.
	///
	/// Unlike its counterpart [`Self::ops_mut`], it's not unsafe to swap the values
	/// of expression values. However, it's suggested to prefer [`crate::Arg`] for
	/// cases where one desires the expression to be altered when run (like calling a function).
	#[inline]
	pub fn values_mut(&mut self) -> &mut [T] {
		&mut self.values
	}

	//####################
	//# - Arg/Var Management
	//####################
	/// Count the number of times the given operation occurs in the expression.
	pub fn count_of_ops(&self, op: Op) -> usize {
		self.ops.iter().filter(|_op| **_op == op).count()
	}
	/// Get the number of arguments currently taken by the expression.
	pub fn count_of_args(&self) -> usize {
		self.count_of_ops(Op::Arg)
	}
	/// Count the number of variables in use.
	///
	/// Relies on the property of all valid expressions, that each variable
	/// in use must have exactly one [`VarStoreOp`] in [`Self::ops`].
	pub fn count_of_vars(&self) -> usize {
		self.ops
			.iter()
			.filter(|op| VarStoreOp::try_from(**op).is_ok())
			.count()
	}

	/// The unique index of [`Self::ops`] where the given argument (index) is introduced.
	///
	/// Returns [`Option::None`] when the argument index is not found in the expression.
	pub fn idx_of_argop(&self, arg: usize) -> Option<usize> {
		self.ops()
			.iter()
			.enumerate()
			.filter(|(_idx_op, op)| **op == Op::Arg)
			.nth(arg)
			.map(|(idx_op, _op)| idx_op)
	}
	/// The index of [`Self::ops`] where the given variable is first stored.
	///
	/// Returns [`Option::None`] when the given variable is never stored during expression
	/// evaluation.
	pub fn idx_of_var_storeop(&self, var: Var) -> Option<usize> {
		self.ops()
			.iter()
			.enumerate()
			.find(|(_idx_op, op)| **op == var.store_op())
			.map(|(idx_op, _op)| idx_op)
	}

	/// Get the next [`Var`] that does not (yet) have a 'store' instruction, and is therefore
	/// available for use.
	///
	/// Returns [`Option::None`] when all variables are in use.
	pub fn next_unused_var(&self) -> Option<Var> {
		Var::iter().find(|var| self.idx_of_var_storeop(*var).is_none())
	}

	//####################
	//# - Memory Management
	//####################
	/// Current allocated capacity of [`Self::ops`], counted in elements of [`Op`].
	#[inline]
	pub fn ops_capacity(&self) -> usize {
		self.ops.capacity()
	}
	/// Current allocated capacity of [`Self::values`], counted in elements of `T`.
	#[inline]
	pub fn values_capacity(&self) -> usize {
		self.values.capacity()
	}

	/// Attempt to reserve enough memory for [`Self::ops`] to contain
	/// a given number of `additional` elements.
	///
	/// This can be used (carefully!) to prevent allocation-related panics.
	pub fn try_ensure_ops_capacity(
		&mut self,
		min_ops_capacity: usize,
	) -> Result<(), allocator_api2::collections::TryReserveError> {
		if let Some(capacity_to_reserve) =
			min_ops_capacity.checked_sub(self.ops.capacity())
		{
			self.ops.try_reserve(capacity_to_reserve)?;
		}
		Ok(())
	}
	/// Attempt to reserve enough memory for [`Self::values`] to contain
	/// a given number of `additional` elements.
	///
	/// This can be used (carefully!) to prevent allocation-related panics.
	pub fn try_ensure_values_capacity(
		&mut self,
		min_values_capacity: usize,
	) -> Result<(), allocator_api2::collections::TryReserveError> {
		if let Some(capacity_to_reserve) =
			min_values_capacity.checked_sub(self.values.capacity())
		{
			self.values.try_reserve(capacity_to_reserve)?
		}
		Ok(())
	}

	/// Fill `self.ops` with elements from an iterable, within `self.ops.capacity()`.
	///
	/// # Safety
	/// This method exhibits undefined behavior in the following cases:
	/// - When `self.ops.len() + [#elements yielded by iterator] > self.ops.capacity()`.
	pub unsafe fn fill_ops_unchecked(&mut self, ops: impl IntoIterator<Item = Op>) {
		for op in ops {
			unsafe { self.ops.push_within_capacity(op).unwrap_unchecked() }
		}
	}
	/// Fill [`Self::values`] with elements from an iterable.
	///
	/// # Safety
	/// This method exhibits undefined behavior in the following cases:
	/// - When `self.values.len() + [#elements yielded by iterator] > self.values.capacity()`.
	pub unsafe fn fill_values_unchecked(&mut self, values: impl IntoIterator<Item = T>) {
		for constant in values {
			unsafe {
				self.values
					.push_within_capacity(constant)
					.unwrap_unchecked()
			}
		}
	}

	/// Insert an operation without checking that the resulting expression makes sense.
	///
	/// This method allocates when `self.ops.len() + 2 < self.ops.capacity()`.
	///
	/// # Safety
	/// This method exhibits undefined behavior in the following cases:
	/// - When inserting this operation in this location causes the expression
	///   to become invalid.
	/// - Whenever `idx_op > self.ops.len()`.
	///
	/// # Panics
	/// When an allocation is attempted, and that allocation then fails.
	/// _This panic can be prevented using [`Self::try_ensure_ops_capacity`]_.
	pub unsafe fn insert_op_unchecked(&mut self, idx_op: usize, op: Op) {
		// Insist to the compiler that the only documented panic-condition of
		// `self.ops.insert` is, in fact, not satisfied.
		//
		// NOTE: Whoa, yeah, this looks iffy. Replacing a panic (maybe)
		// with UB (guaranteed)? It is iffy. One could even say that
		// it's... `unsafe`!
		//
		// Look, the point of `unsafe` is to get rid of all those pesky
		// (branching) checks. That's what "unchecked" and `unsafe` means.
		// That one should be most careful has been communicated.
		//
		// I felt it would be wrong to leave a panic in a location where the
		// user of the method is already required to take responsibility for
		// some very gnarly nuances. It feels dishonest to leave half of a bad
		// guardrail in place.
		unsafe { core::hint::assert_unchecked(idx_op <= self.ops.len()) }

		self.ops.insert(idx_op, op);
	}
}
impl<T, A> Expr<T, A>
where
	A: Allocator + Clone,
{
	/// Clone the expression's internal allocator.
	pub fn clone_allocator(&self) -> A {
		// NOTE: We use the ops allocator, but both allocators are the same.
		self.ops.allocator().clone()
	}
}

//####################
//# - impl: Expr Creation
//####################
impl<T, A> Expr<T, A>
where
	A: Allocator,
{
	/// Create an expression from raw operations and values.
	///
	/// # Safety
	/// This method exhibits undefined behavior in the following cases:
	/// - When the resulting expression is invalid, due to improper choices of `ops`
	///   and `values` form an invalid expression.
	pub unsafe fn from_parts_unchecked(ops: Vec<Op, A>, values: Vec<T, A>) -> Self {
		Self { ops, values }
	}
}
impl<T, A> Expr<T, A>
where
	A: Allocator + Clone,
{
	//####################
	//# - Fallible Creation w/Explicit Allocator
	//####################
	/// Create a new expression from a single value.
	#[inline]
	pub fn try_value_in(allocator: A, value: T) -> Result<Self, &'static str> {
		unsafe { Self::try_from_iters_in(allocator, [Op::Constant], [value]) }
	}
	/// Create a new expression from a single, predefined constant.
	#[inline]
	pub fn try_constant_in(
		allocator: A,
		expr_constant: Constant,
	) -> Result<Self, &'static str> {
		unsafe { Self::try_from_iters_in(allocator, [expr_constant.into()], []) }
	}
	/// Create a new expression from a single, predefined constant.
	#[inline]
	pub fn try_arg_in(allocator: A) -> Result<Self, &'static str> {
		unsafe { Self::try_from_iters_in(allocator, [Op::Arg], []) }
	}
	/// Create a new expression from a variable-move (load) op.
	///
	/// Note that while this expression is valid, it cannot be evaluated,
	/// since the variable is not loaded before use. Such "variable based
	/// expressions" are the only kind of valid expression that cannot be
	/// evaluated.
	#[inline]
	pub fn try_mv_var_in(allocator: A, var: Var) -> Result<Self, &'static str> {
		unsafe { Self::try_from_iters_in(allocator, [var.load_op()], []) }
		// TODO: Use a more dedicated 'move_op', not simply 'load_op'.
	}
	/// Create a new expression from a variable-copy (load) op.
	///
	/// Note that while this expression is valid, it cannot be evaluated,
	/// since the variable is not loaded before use. Such "variable based
	/// expressions" are the only kind of valid expression that cannot be
	/// evaluated.
	#[inline]
	pub fn try_cp_var_in(allocator: A, var: Var) -> Result<Self, &'static str> {
		unsafe { Self::try_from_iters_in(allocator, [var.load_op()], []) }
		// TODO: Use a more dedicated 'copy_op', not simply 'load_op'.
	}
	/// Create an expression from raw operations and values.
	///
	/// # Safety
	/// This method exhibits undefined behavior in the following cases:
	/// - `ops` and `values` must together form a "valid" expression,
	///   otherwise evaluation is undefined behavior.
	pub unsafe fn try_from_iters_in(
		allocator: A,
		ops: impl IntoIterator<Item = Op>,
		values: impl IntoIterator<Item = T>,
	) -> Result<Self, &'static str> {
		let mut _ops = Vec::new_in(allocator.clone());
		for op in ops {
			if let Err(value) = _ops.push_within_capacity(op) {
				_ops.try_reserve(1).map_err(
					|_| "failed to reserve space while creating vector from iterator",
				)?;
				// Guaranteed to succeed, since try_reserve() worked.
				let _ = _ops.push_within_capacity(value);
			}
		}

		let mut _values = Vec::new_in(allocator);
		for value in values {
			if let Err(value) = _values.push_within_capacity(value) {
				_values.try_reserve(1).map_err(
					|_| "failed to reserve space while creating vector from iterator",
				)?;
				// Guaranteed to succeed, since try_reserve() worked.
				let _ = _values.push_within_capacity(value);
			}
		}

		Ok(unsafe { Self::from_parts_unchecked(_ops, _values) })
	}
}
impl<T, A> Expr<T, A>
where
	A: Allocator + Clone + Default,
{
	//####################
	//# - Fallible Creation w/Default Allocator
	//####################
	/// Alias for [`Self::try_value_in`] w/default allocator.
	#[inline]
	pub fn try_value(value: T) -> Result<Self, &'static str> {
		Self::try_value_in(A::default(), value)
	}
	/// Alias for [`Self::try_constant_in`] w/default allocator.
	#[inline]
	pub fn try_constant(constant: Constant) -> Result<Self, &'static str> {
		Self::try_constant_in(A::default(), constant)
	}
	/// Alias for [`Self::try_arg_in`] w/default allocator.
	#[inline]
	pub fn try_arg() -> Result<Self, &'static str> {
		Self::try_arg_in(A::default())
	}
	/// Alias for [`Self::try_mv_var_in`] w/default allocator.
	#[inline]
	pub fn try_mv_var(var: Var) -> Result<Self, &'static str> {
		Self::try_mv_var_in(A::default(), var)
	}
	/// Alias for [`Self::try_cp_var_in`] w/default allocator.
	#[inline]
	pub fn try_cp_var(var: Var) -> Result<Self, &'static str> {
		Self::try_cp_var_in(A::default(), var)
	}
	/// Alias for [`Self::try_from_iters_in`] w/default allocator.
	///
	/// # Safety
	/// See safety docs for [`Self::try_from_iters_in`].
	pub unsafe fn try_from_iters(
		ops: impl IntoIterator<Item = Op>,
		values: impl IntoIterator<Item = T>,
	) -> Result<Self, &'static str> {
		unsafe { Self::try_from_iters_in(A::default(), ops, values) }
	}

	//####################
	//# - Infallible Creation w/Default Allocator
	//####################
	/// Alias for [`Self::try_value`] w/panic instead of [`Result`].
	///
	/// # Panics
	/// Panics if [`Self::try_value`] would error.
	#[inline]
	pub fn value(value: T) -> Self {
		Self::try_value(value).unwrap()
	}
	/// Alias for [`Self::try_constant`] w/panic instead of [`Result`].
	///
	/// # Panics
	/// Panics if [`Self::try_constant`] would error.
	#[inline]
	pub fn constant(constant: Constant) -> Self {
		Self::try_constant(constant).unwrap()
	}
	/// Alias for [`Self::try_arg`] w/panic instead of [`Result`].
	///
	/// # Panics
	/// Panics if [`Self::try_arg`] would error.
	#[inline]
	pub fn arg() -> Self {
		Self::try_arg().unwrap()
	}
	/// Alias for [`Self::try_mv_var`] w/panic instead of [`Result`].
	///
	/// # Panics
	/// Panics if [`Self::try_mv_var`] would error.
	#[inline]
	pub fn mv_var(var: Var) -> Self {
		Self::try_mv_var(var).unwrap()
	}
	/// Alias for [`Self::try_cp_var`] w/panic instead of [`Result`].
	///
	/// # Panics
	/// Panics if [`Self::try_cp_var`] would error.
	#[inline]
	pub fn cp_var(var: Var) -> Self {
		Self::try_cp_var(var).unwrap()
	}
	/// Alias for [`Self::try_from_iters`] w/panic instead of [`Result`].
	///
	/// # Panics
	/// Panics if [`Self::try_from_iters`] would error.
	///
	/// # Safety
	/// See safety docs for [`Self::try_from_iters_in`].
	pub unsafe fn from_iters(
		ops: impl IntoIterator<Item = Op>,
		values: impl IntoIterator<Item = T>,
	) -> Self {
		unsafe { Self::try_from_iters(ops, values) }.unwrap()
	}
}

//####################
//# - impl[PartialEq | Eq | Hash]
//####################
impl<T, A> PartialEq for Expr<T, A>
where
	T: PartialEq,
	A: Allocator,
{
	/// Expressions are equal when all operations and values match exactly.
	///
	/// This behavior is rather stringent: For instance, the expressions
	/// `2.0+2.0` and `4.0` will **not** be equal.
	fn eq(&self, other: &Self) -> bool {
		self.ops == other.ops && self.values == other.values
	}
}

impl<T, A> Eq for Expr<T, A>
where
	T: PartialEq + Eq,
	A: Allocator,
{
}

impl<T, A> core::hash::Hash for Expr<T, A>
where
	T: core::hash::Hash,
	A: Allocator,
{
	fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
		self.ops.hash(state);
		self.values.hash(state);
	}
}

//####################
//# - impl: Default (w/fallible variant)
//####################
impl<T, A> Expr<T, A>
where
	T: Default,
	A: Allocator + Clone,
{
	/// Attempt to create an expression with a default value, using a
	/// specific allocator.
	pub fn try_default_in(allocator: A) -> Result<Self, &'static str> {
		Self::try_value_in(allocator, T::default())
	}

	/// Alias for [`Self::try_default_in`] w/panic instead of [`Result`].
	///
	/// # Panics
	/// Panics if [`Self::try_default_in`] would error.
	pub fn default_in(allocator: A) -> Self {
		Self::try_default_in(allocator).unwrap()
	}
}

impl<T, A> Default for Expr<T, A>
where
	T: Default,
	A: Allocator + Clone + Default,
{
	/// A single-value expression with `T`'s default value.
	///
	/// # Panics
	/// Panics if memory cannot be allocated for the single-value expression.
	fn default() -> Self {
		Self::default_in(A::default())
	}
}
