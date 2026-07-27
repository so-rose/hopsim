// hopsim: expr.rs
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

//! Defines a fast and flexible expression, [`Expr`], which supports evaluation,
//! operator overloading, rewrites, and more!

#[cfg(feature = "alloc")]
mod convert;
#[cfg(feature = "alloc")]
mod eval;
#[cfg(feature = "alloc")]
pub mod ops;
#[cfg(all(feature = "alloc", feature = "serde"))]
mod serde;
#[cfg(feature = "alloc")]
mod ty;
#[cfg(feature = "alloc")]
mod var;

#[cfg(feature = "alloc")]
pub use convert::{
	TryCastExprError, TryCastFromExpr, TryCastIntoExpr, TryConvertExprError,
	TryFromExpr, TryIntoExpr,
};
#[cfg(feature = "alloc")]
pub use eval::EvalWithStackError;
#[cfg(feature = "alloc")]
pub use ty::Expr;
#[cfg(feature = "alloc")]
pub use var::VarExprStub;
