// hopsim: eval.rs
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

//! Defines methods on [`Expr`] used for expression evaluation.

use super::Expr;
use crate::{
	Abs, Cbrt, Cos, Cosh, Dot, Exp, Exp2, ExpM1, HasPhysicalConstants, Ln,
	Log2, Log10, Magnitude, Max, Min, Op, Pow, Recip, Round, Sin, Sinh, Sqrt,
	Tan, Tanh, UnaryMax, UnaryMin,
};
use allocator_api2::{alloc::Allocator, vec::Vec};

//####################
//# - impl: Evaluation-Related Properties
//# ###################
impl<T, A> Expr<T, A>
where
	A: Allocator,
{
	/// The smallest required capacity of any `stack` vector used to evaluate
	/// this expression.
	///
	/// Used to prepare `stack` for use in [`Self::eval_with_stack_unchecked`].
	pub fn min_stack_capacity(&self) -> usize {
		self.ops().len()
	}
}

//####################
//# - impl: Evaluation
//# ###################
impl<T> Expr<T, allocator_api2::alloc::Global>
where
	T: core::fmt::Debug
		+ Clone
		+ Default
		+ core::ops::Add<Output = T>
		+ core::ops::Sub<Output = T>
		+ core::ops::Mul<Output = T>
		+ core::ops::Div<Output = T>
		+ core::ops::Rem<Output = T>
		+ Pow<T, Output = T>
		+ Min<Output = T>
		+ Max<Output = T>
		+ Dot<Output = T>
		+ core::ops::Neg<Output = T>
		+ Abs<Output = T>
		+ Recip<Output = T>
		+ Sqrt<Output = T>
		+ Cbrt<Output = T>
		+ Round<Output = T>
		+ UnaryMin<Output = T>
		+ UnaryMax<Output = T>
		+ Magnitude<Output = T>
		+ Exp<Output = T>
		+ ExpM1<Output = T>
		+ Exp2<Output = T>
		+ Ln<Output = T>
		+ Log2<Output = T>
		+ Log10<Output = T>
		+ Cos<Output = T>
		+ Sin<Output = T>
		+ Tan<Output = T>
		+ Cosh<Output = T>
		+ Sinh<Output = T>
		+ Tanh<Output = T>
		+ HasPhysicalConstants,
{
	/// Equivalent to [`Self::eval_in`] w/default stack allocator
	/// ([`allocator_api2::alloc::Global`]).
	pub fn eval<const N: usize>(&self, args: [T; N]) -> T {
		// TODO: See the note on `args` type in eval_with_stack.

		self.try_eval(args).unwrap()
	}
	/// Equivalent to [`Self::eval_in`] w/default stack allocator
	/// ([`allocator_api2::alloc::Global`]).
	pub fn try_eval<const N: usize>(
		&self,
		args: [T; N],
	) -> Result<T, EvalWithStackError<T, N>> {
		// TODO: See the note on `args` type in eval_with_stack.

		self.try_eval_in(allocator_api2::alloc::Global, args)
	}
}

impl<T, A> Expr<T, A>
where
	T: core::fmt::Debug
		+ Clone
		+ Default
		+ core::ops::Add<Output = T>
		+ core::ops::Sub<Output = T>
		+ core::ops::Mul<Output = T>
		+ core::ops::Div<Output = T>
		+ core::ops::Rem<Output = T>
		+ Pow<T, Output = T>
		+ Min<Output = T>
		+ Max<Output = T>
		+ Dot<Output = T>
		+ core::ops::Neg<Output = T>
		+ Abs<Output = T>
		+ Recip<Output = T>
		+ Sqrt<Output = T>
		+ Cbrt<Output = T>
		+ Round<Output = T>
		+ UnaryMin<Output = T>
		+ UnaryMax<Output = T>
		+ Magnitude<Output = T>
		+ Exp<Output = T>
		+ ExpM1<Output = T>
		+ Exp2<Output = T>
		+ Ln<Output = T>
		+ Log2<Output = T>
		+ Log10<Output = T>
		+ Cos<Output = T>
		+ Sin<Output = T>
		+ Tan<Output = T>
		+ Cosh<Output = T>
		+ Sinh<Output = T>
		+ Tanh<Output = T>
		+ HasPhysicalConstants,
	A: Allocator,
{
	/// Equivalent to [`Self::eval_with_stack`], using a newly allocated stack.
	pub fn try_eval_in<const N: usize, SA>(
		&self,
		stack_allocator: SA,
		args: [T; N],
	) -> Result<T, EvalWithStackError<T, N>>
	where
		SA: Allocator,
	{
		// TODO: See the note on `args` type in eval_with_stack.

		// Evaluate this expression using a new, empty stack.
		//
		// NOTE: eval_with_stack will take care of allocating sufficient stack
		// space
		let mut stack = Vec::new_in(stack_allocator);
		self.try_eval_with_stack(args, &mut stack)
	}

	/// Safe variant of [`Self::eval_with_stack_unchecked`].
	///
	/// For a more convenient, substantially less performant "just evaluate"
	/// method, prefer [`Self::eval`] or [`Self::eval_in`] (noting the
	/// allocation of a new stack for each evaluation).
	///
	/// # Use of Stack
	/// It is suggested that `stack` be empty before use here, although that is
	/// not strictly required.
	///
	/// For more details on preparing `stack`, see
	/// [`Self::eval_with_stack_unchecked`].
	pub fn try_eval_with_stack<const N: usize, SA>(
		&self,
		args: [T; N],
		stack: &mut Vec<T, SA>,
	) -> Result<T, EvalWithStackError<T, N>>
	where
		SA: Allocator,
	{
		// TODO: I would love to let `args: impl IntoIterator<Item = T>`, but
		// the issue is that iterators have no length. We have to check the
		// length in order to safely invoke `eval_with_stack_unchecked`.
		//
		// Of course, iterators do have `.size_hint()`, but that value is
		// _explicitly_ documented as being untrustworthy for use in `unsafe`.
		// The solution is `core::iter::TrustedLen`, but that's only available
		// in nightly. If/when that stabilizes, then that's the correct
		// solution here.
		//
		// For now, what I want is a stop-gap: Explicit, has length, has `impl
		// IntoIterator`, doesn't have extra side-effects (like a specific
		// choice of allocator). That describes an array w/const generic length
		// - something which, incidentally, has a really clean syntax (`expr.
		// eval([1.0, 5.0])`)!

		// Ensure that the stack has allocated capacity for both the current
		// contents of `stack`, but also for
		let required_stack_capacity =
			match stack.len().checked_add(self.min_stack_capacity()) {
				Some(required_stack_capacity)
					if required_stack_capacity
						> isize::MAX.try_into().unwrap() =>
				{
					core::hint::cold_path();
					Err(EvalWithStackError::ReqStackCapacityExceedsIMax)
				}
				Some(required_stack_capacity) => Ok(required_stack_capacity),
				None => {
					core::hint::cold_path();
					Err(EvalWithStackError::ReqStackCapacityExceedsUMax)
				}
			}?;
		if stack.capacity() < required_stack_capacity {
			stack.try_reserve(required_stack_capacity - stack.capacity())?
		}

		// Ensure the number of args matches the number of expected args.
		let count_of_args = self.count_of_args();
		if args.len() == count_of_args {
			// SAFETY: Three factors are satisfied for this to be safe:
			// 1. The length of `args` has been verified to be equal to
			//    `self.count_of_args()`.
			// 2. The capacity of `stack` has been verified to be able to
			//    contain an additional number of elements equal to at least
			//    `self.min_stack_capacity()`.
			// 3. This expression is guaranteed well-formed by design, since
			//    this entire crate conspires to ensure that it is impossible to
			//    create a malformed expression using only safe methods (any
			//    deviation from this is to be treated as a very serious bug).
			Ok(unsafe { self.eval_with_stack_unchecked(args, stack) })
		} else if args.len() > count_of_args {
			Err(EvalWithStackError::TooManyArgs { args })
		} else {
			Err(EvalWithStackError::TooFewArgs { args })
		}
	}

	/// Evaluate this expression, returning its output.
	///
	/// For a more convenient, substantially less performant "just evaluate"
	/// method, prefer [`Self::eval`] or [`Self::eval_in`] (noting the
	/// allocation of a new stack for each evaluation).
	///
	/// For a safe, negligably less performant wrapper (adding adds only two
	/// branches per evaluation), prefer [`Self::eval_with_stack`].
	///
	/// If you want to use this specific method, then the easiest way to satisfy
	/// the safety requirements are to follow a few simple rules:
	/// 1. Only construct expressions using safe methods incl. operator
	///    overloads. _It (should be) impossible to construct invalid
	///    expressions using only safe code._
	/// 2. Ensure that the capacity of `stack` is at least as large as indicated
	///    by [`Self::min_stack_capacity`].
	/// 3. Ensure that `args` has exactly the same length as
	///    [`Self::count_of_args`].
	///
	///
	/// # Algorithm
	/// This is a stack-based interpreter of a very limited expression bytecode,
	/// with operations stored in reverse Łukasiewicz notation (RPN).
	///
	/// More than a little bit of `unsafe` is used to eliminate runtime branches
	/// and bound-checks. As such, it is exceptionally important to ensure that
	/// [`Expr`] is constructed using only safe methods (which should guarantee
	/// that [`Expr`] is well-formed), and that `args` is chosen to be long
	/// enough.
	///
	///
	/// # Performance
	/// **Always profile your code before micro-optimizing.**
	///
	/// ## Allocating and Reusing the Stack
	/// In many useful programs, the distinction between this and [`Self::eval`]
	/// will be academic.
	///
	/// With that said, if expressions need to be evaluated in an intense
	/// hot-loop, then appropriate decisions about `stack` should be among the
	/// first optimizations:
	/// - By reusing a `stack` vector between expression evaluations,
	///   expressions do not need to wait for deallocating the old stack and
	///   allocating the new stack. Instead, expression evaluation can thus
	///   proceed entirely without allocation!
	/// - If the required size of `stack` is sufficiently small, and the program
	///   does not otherwise struggle with register contention, then use of a
	///   stack-based allocator for `stack` may help the CPU decide to keep
	///   "hot" values in a closer cache level, decreasing the memory latency of
	///   the expression evaluation. _Result may vary!_
	///
	/// ## Use of `Clone`
	/// `T.clone()` is used only in the following scenarios:
	/// - Each time a value is loaded from `self.values`.
	/// - Each time a stored variable is loaded.
	///
	/// It's recommended to choose `T`s for which cloning is cheap, and in
	/// particular, to only use cheaply-cloned `T`s to populate `self.values`.
	///
	/// ## Philosophy
	/// In general method makes every effort to maximize performance, at the
	/// cost of using more than a little bit of `unsafe`. This is certainly not
	/// a perfect tradeoff, but do consider that [`Expr`] is an interpreter
	/// designed to be used in inner hot-loops: This region is extremely
	/// sensitive to both correctness, and to performance. In my opinion,
	/// a correctness proof might be the best "next step" in terms of increasing
	/// safety within the constraint of highly performant reliability - this is
	/// not an uncommon measure to employ for interpreters, even those far more
	/// complicated than this one!
	///
	/// It is cautiously hoped that relying more on provable correctness than
	/// runtime checks will help the compiler make better decisions across many
	/// architectures (note that this kind of thing can never, ever be
	/// guaranteed). In principle, this approach should results in fewer
	/// branches and checks layered on top of the raw `T` operations, which
	/// should hopefully make the total bytecode simpler / easier / possible to
	/// optimize (keeping in mind that **all** interpreters have some overhead).
	///
	/// ## AOT or JIT
	/// [`Expr`] will never itself support ahead-of-time or just-in-time
	/// compilation, despite the explicit goal of performance.
	/// At most, [`Expr`] supports certain pre-validated rewrites for
	/// convenience and optimization.
	///
	/// The reason is simple: The flexibility of a generic `T` is an invariant.
	/// Most useful optimizations beyond what is already provided are specific
	/// to choices of `T`.
	///
	/// This is not as limiting as it might sound: In fact, it's a strength.
	/// Code generation, for instance, is "supported" by creating a type `T`
	/// that "records" what is done to it, so that when `Expr<T>` is evaluated,
	/// the result will be a string that can be compiled to proper machine
	/// code!
	///
	///
	/// # Panics
	/// This method should not _itself_ ever panic.
	///
	/// **However**, it cannot be precluded that the traits on `T` might
	/// themselves lead to panics. Therefore, a complete lack of panics will
	/// depend immensely on the choice of `T`, and on how its operations are
	/// implemented.
	///
	/// _It should be noted that floating-point types tend to be good choices of
	/// `T`, since they tend to use valid values such `NaN` to express
	/// operations that don't make sense, instead of simply aborting with a
	/// panic._
	///
	/// # Safety
	/// This method _always_ exhibits undefined behavior in the following cases:
	/// - When the number of [`Op::Arg`] entries in [`Self::ops`] exceeds the
	///   length of the given `args` iterator.
	/// - When, just after evaluating any [`Op`], `stack.len() ==
	///   stack.capacity()`, such that pushing the computed result would cause
	///   `stack` to exceed its preallocated capacity.
	///
	/// In the rare and dangeous case where [`Expr`] cannot be presumed to be
	/// "well-formed", then this method may additionally cause UB in the
	/// following cases:
	/// - When the number of [`Op::Constant`] entries in [`Self::ops`] exceeds
	///   `self.values.len()`.
	/// - When, upon encountering any variable-store [`Op`], `stack.len() == 0`.
	/// - When, upon encountering any binary [`Op`], `stack.len() < 2`.
	/// - When, upon encountering any unary [`Op`], `stack.len() == 0`.
	/// - When evaluation has finished, but a result cannot be extracted, since
	///   `stack.len() == 0`.
	///
	/// Hopefully it is clear why [`Expr`] goes to such lengths to ensure that
	/// safe methods cannot result in a malformed [`Expr`]: That frees this
	/// method so that it may be presumed to be "well-formed" if the user has
	/// only used safe methods to construct it. To us, "well-formed" means
	/// "always evaluates safely given appropriate arguments".
	pub unsafe fn eval_with_stack_unchecked<SA>(
		&self,
		args: impl IntoIterator<Item = T>,
		stack: &mut Vec<T, SA>,
	) -> T
	where
		SA: Allocator,
	{
		let mut args = args.into_iter();
		let mut consts = self.values().iter();
		let mut vars = [T::default(), T::default()];

		// Evaluate one operation at a time, altering the stack incrementally
		// until the only remaining value on the stack is the result.
		//
		// SAFETY: All `core::hint::unreachable_unchecked()` exist in an
		// inner pre-filtered post-match, and are thus safe by design.
		for op in self.ops() {
			let output = match op {
				// "Program" Operations
				Op::Constant => {
					// SAFETY: UB if the number of `Op::Constant` operations
					// in `self.ops` exceeds `self.values.len()`.
					unsafe { consts.next().unwrap_unchecked() }.clone()
				}
				Op::Arg => {
					// SAFETY: UB if the number of `Op::Arg` operations
					// in `self.ops` exceeds `args.len()`.
					unsafe { args.next().unwrap_unchecked() }
				}
				Op::StVar1 | Op::StVar2 => {
					// SAFETY: UB if the stack is empty at this point.
					let v = unsafe { stack.pop().unwrap_unchecked() };

					match op {
						Op::StVar1 => {
							// SAFETY: Cannot be UB, since `vars[0]` is
							// explicitly initialized.
							*unsafe { vars.get_unchecked_mut(0) } = v;
						}
						Op::StVar2 => {
							// SAFETY: Cannot be UB, since `vars[1]` is
							// explicitly initialized.
							*unsafe { vars.get_unchecked_mut(1) } = v;
						}
						_ => unsafe { core::hint::unreachable_unchecked() },
					}
					continue;
				}
				Op::LdVar1 | Op::LdVar2 => match op {
					Op::LdVar1 => {
						// SAFETY: Cannot be UB, since `vars[0]` is explicitly
						// initialized.
						unsafe { vars.get_unchecked(0) }.clone()
					}
					Op::LdVar2 => {
						// SAFETY: Cannot be UB, since `vars[1]` is explicitly
						// initialized.
						unsafe { vars.get_unchecked(1) }.clone()
					}
					_ => unsafe { core::hint::unreachable_unchecked() },
				},

				// Binary Operators
				Op::Add
				| Op::Sub
				| Op::Mul
				| Op::Div
				| Op::Rem
				| Op::Pow
				| Op::Min
				| Op::Max
				| Op::Dot => {
					// SAFETY: UB if the stack contains less than two elements
					// at this point.
					let (r, l) = unsafe {
						(
							stack.pop().unwrap_unchecked(),
							stack.pop().unwrap_unchecked(),
						)
					};

					match op {
						Op::Add => l + r,
						Op::Sub => l - r,
						Op::Mul => l * r,
						Op::Div => l / r,
						Op::Rem => l % r,
						Op::Pow => l.pow(r),
						Op::Max => l.max(r),
						Op::Min => l.min(r),
						Op::Dot => l.dot(r),
						_ => unsafe { core::hint::unreachable_unchecked() },
					}
				}

				// Unary Operations
				Op::Neg
				| Op::Abs
				| Op::Recip
				| Op::Sqrt
				| Op::Cbrt
				| Op::Round
				| Op::UnaryMin
				| Op::UnaryMax
				| Op::Magnitude
				| Op::Exp
				| Op::ExpM1
				| Op::Exp2
				| Op::Ln
				| Op::Log2
				| Op::Log10
				| Op::Cos
				| Op::Sin
				| Op::Tan
				| Op::Cosh
				| Op::Sinh
				| Op::Tanh => {
					// SAFETY: UB if the stack is empty at this point.
					let v = unsafe { stack.pop().unwrap_unchecked() };

					match op {
						Op::Neg => -v,
						Op::Abs => v.abs(),
						Op::Recip => v.recip(),
						Op::Sqrt => v.sqrt(),
						Op::Cbrt => v.cbrt(),
						Op::Round => v.round(),
						Op::UnaryMin => v.unary_min(),
						Op::UnaryMax => v.unary_max(),
						Op::Magnitude => v.magnitude(),
						Op::Exp => v.exp(),
						Op::ExpM1 => v.exp_m1(),
						Op::Exp2 => v.exp2(),
						Op::Ln => v.ln(),
						Op::Log2 => v.log2(),
						Op::Log10 => v.log10(),
						Op::Cos => v.cos(),
						Op::Sin => v.sin(),
						Op::Tan => v.tan(),
						Op::Cosh => v.cosh(),
						Op::Sinh => v.sinh(),
						Op::Tanh => v.tanh(),
						_ => unsafe { core::hint::unreachable_unchecked() },
					}
				}

				// Physical Constants
				Op::Eps0 => T::vacuum_electric_permittivity(),
				Op::Mu0 => T::vacuum_mag_permeability(),
				Op::VacuumImpedance => T::characteristic_impedance_of_vacuum(),
				Op::SpeedOfLight => T::speed_of_light_in_vacuum(),
			};

			// Push the result of this operation onto the stack.
			//
			// SAFETY: UB if, at any point, the preallocated capacity of the
			// stack is smaller than the number of intermediate elements
			// required to be stored during evaluation of this expression.
			unsafe { stack.push_within_capacity(output).unwrap_unchecked() }
		}

		// Return the remaining stack value.
		//
		// SAFETY: UB if the stack is empty after evaluation has finished.
		unsafe { stack.pop().unwrap_unchecked() }
	}
}

/// Error encountered while evaluating an expression with a stack.
#[derive(Debug, Clone, thiserror::Error)]
pub enum EvalWithStackError<T, const N: usize>
where
	T: core::fmt::Debug + Clone,
{
	/// The required stack capacity exceeds [`usize::MAX`].
	#[error(
		"unable to evaluate expression, since the required capacity of \
		 `stack` would exceed `usize::MAX`"
	)]
	ReqStackCapacityExceedsUMax,

	/// The required stack capacity exceeds [`isize::MAX`].
	#[error(
		"unable to evaluate expression, since the required capacity of \
		 `stack` would exceed `isize::MAX`"
	)]
	ReqStackCapacityExceedsIMax,

	/// The stack was unable to allocate enough memory to contain all
	/// intermediate values.
	#[error(
		"unable to evaluate expression, since `stack`'s memory allocator \
		 failed to reserve sufficient space"
	)]
	StackMallocFailed(#[from] allocator_api2::collections::TryReserveError),

	/// Too many arguments were passed.
	#[error("unable to evaluate expression, since too many `args` were passed")]
	TooManyArgs {
		/// The arguments passed to [`Expr::eval_with_stack`].
		args: [T; N],
	},

	/// Not enough arguments were passed.
	#[error("unable to evaluate expression, since too few `args` were passed")]
	TooFewArgs {
		/// The arguments passed to [`Expr::eval_with_stack`].
		args: [T; N],
	},
}
