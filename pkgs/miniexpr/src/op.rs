// hopsim: op.rs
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

//! Defines operations that describe the steps needed to evaluate an expression.

//####################
//# - enum: Real Operation
//####################
/// A named operation that describes one step in an expression evaluation.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[subenum::subenum(Constant)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Op {
	//####################
	//# - "Program" Operations
	//####################
	/// Advance to the next expression constant, and push it to the stack.
	Constant,
	/// Advance to the next argument value, and push it to the stack.
	Arg,
	/// Pop the latest stack value into in "variable 1".
	StVar1,
	/// Pop the latest stack value into in "variable 2".
	StVar2,
	/// Copy the value in "variable 1", push it to the stack.
	LdVar1,
	/// Copy the value in "variable 2", push it to the stack.
	LdVar2,

	//####################
	//# - Binary Operations
	//####################
	/// Pop `r` and `l` from the stack, compute `l + r`, then push to the stack.
	Add,
	/// Pop `r` and `l` from the stack, compute `l - r`, then push to the stack.
	Sub,
	/// Pop `r` and `l` from the stack, compute `l * r`, then push to the stack.
	Mul,
	/// Pop `r` and `l` from the stack, compute `l / r`, then push to the stack.
	Div,
	/// Pop `r` and `l` from the stack, compute `l % r`, then push to the stack.
	Rem,
	/// Pop `r` and `l` from the stack, compute `l ^ r`, then push to the stack.
	Pow,
	/// Pop `r` and `l` from the stack, compute `min(l, r)`, then push to the stack.
	Min,
	/// Pop `r` and `l` from the stack, compute `max(l, r)`, then push to the stack.
	Max,
	/// Pop `r` and `l` from the stack, compute the dot product of `l` and `r`, then push to the stack.
	Dot,

	//####################
	//# - Unary Operations
	//####################
	/// Pop `x` from the stack, compute `-x`, then push the result.
	Neg,
	/// Pop `x` from the stack, compute `|x|`, then push the result.
	Abs,
	/// Pop `x` from the stack, compute `1/x`, then push the result.
	Recip,
	/// Pop `x` from the stack, compute `sqrt(x)`, then push the result.
	Sqrt,
	/// Pop `x` from the stack, compute the cube-root of `x`, then push the result.
	Cbrt,
	/// Pop `x` from the stack, round `x` to the nearest integer, then push the result.
	///
	/// By convention, half-way cases should round away from `0.0`, **however**, this
	/// is not guaranteed - exact rounding semantics may on the type of `x`.
	Round,
	/// Pop `x` from the stack, find its "smallest" element, then push the result.
	UnaryMin,
	/// Pop `x` from the stack, find its "largest" element, then push the result.
	UnaryMax,
	/// Pop `x` from the stack, find its "magnitude", then push the result.
	///
	/// When possible, this should compute the Euclidean norm of `x`, such that any
	/// scalar value simply returns itself. In cases (eg. matrices) where `x` does
	/// not have a Euclidean norm, any norm may be used, so long as it is done
	/// consistently for that type.
	Magnitude,

	//####################
	//# - Unary Exponentiation
	//####################
	/// Pop `x` from the stack, compute `e^x`, then push the result.
	Exp,
	/// Pop `x` from the stack, compute `e^x - 1`, then push the result.
	ExpM1,
	/// Pop `x` from the stack, compute `2^x`, then push the result.
	Exp2,
	/// Pop `x` from the stack, compute `ln(x)`, then push the result.
	Ln,
	/// Pop `x` from the stack, compute `log_2(x)`, then push the result.
	Log2,
	/// Pop `x` from the stack, compute `log_10(x)`, then push the result.
	Log10,

	// Unary Trigonometry
	/// Pop `x` from the stack, compute `cos(x)`, then push the result.
	Cos,
	/// Pop `x` from the stack, compute `sin(x)`, then push the result.
	Sin,
	/// Pop `x` from the stack, compute `tan(x)`, then push the result.
	Tan,
	/// Pop `x` from the stack, compute `cosh(x)`, then push the result.
	Cosh,
	/// Pop `x` from the stack, compute `sinh(x)`, then push the result.
	Sinh,
	/// Pop `x` from the stack, compute `tanh(x)`, then push the result.
	Tanh,

	//####################
	//# - Constants
	//####################
	/// Push the absolute permittivity of free space, in SI units, to the stack.
	#[subenum(Constant)]
	Eps0,
	/// Push the absolute permeability of free space, in SI units, to the stack.
	#[subenum(Constant)]
	Mu0,
	/// Push the characteristic vacuum impedance, in SI units, to the stack.
	#[subenum(Constant)]
	VacuumImpedance,
	/// Push the speed of light in vacuum, in SI units, to the stack.
	#[subenum(Constant)]
	SpeedOfLight,
}

//####################
//# - struct: (New) Argument
//####################
/// Represents a yet-undefined argument in an expression.
///
/// Should be used primarily in mathematical operations with [`crate::Expr`].
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Arg;

//####################
//# - struct: Variable Slot
//####################
/// Represents a variable _already stored_ in a predefined slot.
///
/// Should be used primarily in mathematical operations with [`crate::Expr`].
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumIter)]
#[repr(u8)]
pub enum Var {
	/// First variable slot of an expression evaluation
	Var1,
	/// Second variable slot of an expression evaluation.
	Var2,
}

impl Var {
	/// The [`Op`] operation used to load this variable from its slot and onto the stack.
	#[inline]
	pub fn op_load(&self) -> Op {
		match self {
			Var::Var1 => Op::LdVar1,
			Var::Var2 => Op::LdVar2,
		}
	}

	/// The [`Op`] operation used to store the latest stack value into this variable's slot.
	#[inline]
	pub fn op_store(&self) -> Op {
		match self {
			Var::Var1 => Op::StVar1,
			Var::Var2 => Op::StVar2,
		}
	}
}
