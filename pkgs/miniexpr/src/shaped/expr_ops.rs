// hopsim: expr_ops.rs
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

// hopsim: expr_evaluation.rs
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

//! Implements traits for binary operations between [`Expr<Shaped<T>>`] and `T`.
//!
//! This particular case isn't covered by operations between [`Expr<K>`] and
//! `K`, since in this case, [`Shaped<T>`] is `K`. As a result, typing shaped
//! expressions involving literals/constants of `T` would be significantly more
//! burdensome if we did not special-case all the relevant operations here.
//!
//! # Examples
//! ```
//! use miniexpr::{Abs, Expr, Shaped};
//!
//! let arg: Expr<Shaped<f64, 3>> = Expr::arg();
//! let expr = (arg - Shaped::ColVec([10., 20., -5.])).abs() / 5.;
//!
//! let result = expr.eval([Shaped::Scalar(5.)]).unwrap_colvec();
//! approx::assert_relative_eq!(result[0], 1.);
//! approx::assert_relative_eq!(result[1], 3.);
//! approx::assert_relative_eq!(result[2], 2.);
//! ```

use super::Shaped;
use crate::{Expr, Max, Min, Pow};
use allocator_api2::alloc::Allocator;

//####################
//# - impl: Binary Ops (LHS=Expr<Shaped<T>>, RHS = T)
//# ###################
/// Implement a binary operation between [`Expr<Shaped<T>>`] and `T`.
macro_rules! impl_binary_op_with_scalar_value {
	($trait:path, $ttrait:path, $method:ident) => {
		impl<T, const DIMS: usize, A> $trait for Expr<Shaped<T, DIMS>, A>
		where
			T: Clone + num_traits::Zero + $ttrait,
			A: Allocator,
		{
			type Output = Self;

			/// Apply a binary operation between this shaped expression, and the
			/// innermost type.
			fn $method(self, rhs: T) -> Self::Output {
				self.$method(Shaped::Scalar(rhs))
			}
		}
	};
}

impl_binary_op_with_scalar_value!(
	core::ops::Add<T>,
	core::ops::Add<Output = T>,
	add
);
impl_binary_op_with_scalar_value!(
	core::ops::Sub<T>,
	core::ops::Sub<Output = T>,
	sub
);
impl_binary_op_with_scalar_value!(
	core::ops::Mul<T>,
	core::ops::Mul<Output = T>,
	mul
);
impl_binary_op_with_scalar_value!(
	core::ops::Div<T>,
	core::ops::Div<Output = T>,
	div
);
impl_binary_op_with_scalar_value!(
	core::ops::Rem<T>,
	core::ops::Rem<Output = T>,
	rem
);
impl_binary_op_with_scalar_value!(Pow<T>, Pow<Output = T>, pow);
impl_binary_op_with_scalar_value!(Min<T>, Min<Output = T>, min);
impl_binary_op_with_scalar_value!(Max<T>, Max<Output = T>, max);
