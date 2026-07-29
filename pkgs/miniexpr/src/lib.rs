// hopsim: lib.rs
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

//! Flexible and fast representation of a mathematical expression.

#![no_std]
#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod expr;
mod op;
pub mod shaped;
mod traits;

pub use expr::{
	Expr, TryCastExprError, TryCastFromExpr, TryCastIntoExpr,
	TryConvertExprError, TryFromExpr, TryIntoExpr,
};
pub use op::{
	Arg, BinaryOp, Constant, Op, ProgramOp, UnaryOp, Var, VarLoadOp, VarOp,
	VarStoreOp,
};
pub use shaped::{Shaped, Shaped2, Shaped3, Shaped4};
pub use traits::{
	Abs, Cbrt, Cos, Cosh, Dot, Exp, Exp2, ExpM1, HasPhysicalConstants, Ln,
	Log2, Log10, Magnitude, Max, Min, Pow, Recip, Round, Sin, Sinh, Sqrt, Tan,
	Tanh, UnaryMax, UnaryMin,
};

/// Convenience type for "expression of shaped of T".
pub type ShapedExpr<T, const DIMS: usize> = Expr<Shaped<T, DIMS>>;
/// Alias for [`ShapedExpr`] w/`DIMS=2`.
pub type ShapedExpr2<T> = Expr<Shaped2<T>>;
/// Alias for [`ShapedExpr`] w/`DIMS=3`.
pub type ShapedExpr3<T> = Expr<Shaped3<T>>;
/// Alias for [`ShapedExpr`] w/`DIMS=4`.
pub type ShapedExpr4<T> = Expr<Shaped4<T>>;
/// Traits needed to make working with miniexpr expressions nicer.
pub mod prelude {
	pub use super::{
		Abs, Cbrt, Cos, Cosh, Dot, Exp, Exp2, ExpM1, HasPhysicalConstants, Ln,
		Log2, Log10, Magnitude, Max, Min, Pow, Recip, Round, Sin, Sinh, Sqrt,
		Tan, Tanh, UnaryMax, UnaryMin,
	};
}
