// hopsim: traits.rs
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

//! Traits used to precisely constrain the implementation of operations in
//! [`crate::op::ExprOp`].

#[cfg(feature = "ordered-float")]
use ordered_float as ofl;

//####################
//# - trait(s): Binary Operators
//# ###################
/// Element-wise exponentiation of two values.
pub trait Pow<Rhs = Self> {
	/// Type of the result, aka. of [`Self::pow`].
	type Output;
	/// Raise `self` to the power of `rhs` by-element.
	fn pow(self, rhs: Rhs) -> Self::Output;
}
impl<T> Pow for T
where
	T: num_traits::Pow<T> + From<<T as num_traits::Pow<T>>::Output>,
{
	type Output = Self;
	fn pow(self, rhs: Self) -> Self::Output {
		self.pow(rhs).into()
	}
}

/// Element-wise "smallest" of two values.
pub trait Min<Rhs = Self> {
	/// Type of the result, aka. of [`Self::min`].
	type Output;
	/// Compute the "smallest" element-wise value, taken from `self` and `rhs`.
	fn min(self, rhs: Rhs) -> Self::Output;
}
impl<T> Min for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn min(self, rhs: Self) -> Self::Output {
		self.min(rhs)
	}
}

/// Element-wise "largest" of two values.
pub trait Max<Rhs = Self> {
	/// Type of the result, aka. of [`Self::max`].
	type Output;
	/// Compute the "largest" element-wise value, taken from `self` and `rhs`.
	fn max(self, rhs: Rhs) -> Self::Output;
}
impl<T> Max for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn max(self, rhs: Self) -> Self::Output {
		self.max(rhs)
	}
}

/// Dot product of two values.
pub trait Dot<Rhs = Self> {
	/// Type of the result, aka. of [`Self::dot`].
	type Output;
	/// Compute the dot-product of `self` and `rhs`.
	fn dot(self, rhs: Rhs) -> Self::Output;
}
impl<T> Dot for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn dot(self, rhs: Self) -> Self::Output {
		self * rhs
	}
}

//####################
//# - trait(s): Unary Operators
//# ###################
/// Element-wise absolute value.
pub trait Abs {
	/// Type of the result, aka. of [`Self::abs`].
	type Output;
	/// Compute the absolute value of `self`.
	fn abs(self) -> Self::Output;
}
impl<T> Abs for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn abs(self) -> Self::Output {
		self.abs()
	}
}

/// Element-wise reciprocal, aka. multiplicative inverse.
pub trait Recip {
	/// Type of the result, aka. of [`Self::recip`].
	type Output;
	/// Compute the reciprocal of `self`.
	fn recip(self) -> Self::Output;
}
impl<T> Recip for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn recip(self) -> Self::Output {
		self.recip()
	}
}

/// Element-wise square-root.
pub trait Sqrt {
	/// Type of the result, aka. of [`Self::sqrt`].
	type Output;
	/// Compute the square root of `self`.
	fn sqrt(self) -> Self::Output;
}
impl<T> Sqrt for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn sqrt(self) -> Self::Output {
		self.sqrt()
	}
}

/// Element-wise cube-root.
pub trait Cbrt {
	/// Type of the result, aka. of [`Self::cbrt`].
	type Output;
	/// Compute the cube-root of `self`.
	fn cbrt(self) -> Self::Output;
}
impl<T> Cbrt for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn cbrt(self) -> Self::Output {
		self.cbrt()
	}
}

/// Element-wise rounding to the nearest integer.
pub trait Round {
	/// Type of the result, aka. of [`Self::round`].
	type Output;
	/// Compute `self` rounded to the nearest integer.
	///
	/// By convention, half-way cases should round away from `0.0`,
	/// **unless** the implementor explicitly documents otherwise.
	fn round(self) -> Self::Output;
}
impl<T> Round for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn round(self) -> Self::Output {
		self.round()
	}
}

/// Element-wise "smallest" of this value.
pub trait UnaryMin<Rhs = Self> {
	/// Type of the result, aka. of [`Self::unary_min`].
	type Output;
	/// Compute the "smallest" element of `self`, given that `self` can be
	/// interpreted as consisting of one or more elements.
	///
	/// By convention, scalars should always return themselves.
	fn unary_min(self) -> Self::Output;
}
impl<T> UnaryMin for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn unary_min(self) -> Self::Output {
		self
	}
}

/// Element-wise "largest" of this value.
pub trait UnaryMax<Rhs = Self> {
	/// Type of the result, aka. of [`Self::unary_max`].
	type Output;
	/// Compute the "largest" element of `self`, given that `self` can be
	/// interpreted as consisting of one or more elements.
	///
	/// By convention, scalars should always return themselves.
	fn unary_max(self) -> Self::Output;
}
impl<T> UnaryMax for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn unary_max(self) -> Self::Output {
		self
	}
}

/// Element-wise "largest" of this value.
pub trait Magnitude<Rhs = Self> {
	/// Type of the result, aka. of [`Self::magnitude`].
	type Output;
	/// Compute the "magnitude" of `self`.
	///
	/// By convention:
	/// - Scalar-like types should always return themselves.
	/// - Vector-like types should compute a Euclidean norm.
	/// - Other normed types should select one consistent scheme for norm
	///   computations.
	fn magnitude(self) -> Self::Output;
}
impl<T> Magnitude for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn magnitude(self) -> Self::Output {
		self
	}
}

//####################
//# - trait(s): Unary Exponentiation
//# ###################
/// Element-wise exponentiation by $e$.
pub trait Exp {
	/// Type of the result, aka. of [`Self::exp`].
	type Output;
	/// Compute `e` raised to the power of `self`.
	fn exp(self) -> Self::Output;
}
impl<T> Exp for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn exp(self) -> Self::Output {
		self.exp()
	}
}

/// Element-wise exponentiation by $e$, minus one.
pub trait ExpM1 {
	/// Type of the result, aka. of [`Self::exp_m1`].
	type Output;
	/// Compute `e^x - 1`, where `x` is `self`.
	fn exp_m1(self) -> Self::Output;
}
impl<T> ExpM1 for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn exp_m1(self) -> Self::Output {
		self.exp_m1()
	}
}

/// Element-wise exponentiation by $2$, minus one.
pub trait Exp2 {
	/// Type of the result, aka. of [`Self::exp2`].
	type Output;
	/// Compute `2` raised to the power of `self`.
	fn exp2(self) -> Self::Output;
}
impl<T> Exp2 for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn exp2(self) -> Self::Output {
		self.exp2()
	}
}

/// Element-wise natural logarithm.
pub trait Ln {
	/// Type of the result, aka. of [`Self::ln`].
	type Output;
	/// Compute the natural logarithm of `self`.
	fn ln(self) -> Self::Output;
}
impl<T> Ln for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn ln(self) -> Self::Output {
		self.ln()
	}
}

/// Element-wise base-2 logarithm.
pub trait Log2 {
	/// Type of the result, aka. of [`Self::log2`].
	type Output;
	/// Compute the base-2 logarithm of `self`.
	fn log2(self) -> Self::Output;
}
impl<T> Log2 for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn log2(self) -> Self::Output {
		self.log2()
	}
}

/// Element-wise base-10 logarithm.
pub trait Log10 {
	/// Type of the result, aka. of [`Self::log10`].
	type Output;
	/// Compute the base-10 logarithm of `self`.
	fn log10(self) -> Self::Output;
}
impl<T> Log10 for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn log10(self) -> Self::Output {
		self.log10()
	}
}

//####################
//# - trait: Unary Trigonometry
//# ###################
/// Element-wise trigonometric cosine operation.
pub trait Cos {
	/// Type of the result, aka. of [`Self::cos`].
	type Output;
	/// Compute the ordinary cosine of `self`.
	fn cos(self) -> Self::Output;
}
impl<T> Cos for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn cos(self) -> Self::Output {
		self.cos()
	}
}

/// Element-wise trigonometric sine operation.
pub trait Sin {
	/// Type of the result, aka. of [`Self::sin`].
	type Output;
	/// Compute the ordinary sine of `self`.
	fn sin(self) -> Self::Output;
}
impl<T> Sin for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn sin(self) -> Self::Output {
		self.sin()
	}
}

/// Element-wise trigonometric tangent operation.
pub trait Tan {
	/// Type of the result, aka. of [`Self::tan`].
	type Output;
	/// Compute the ordinary tangent of `self`.
	fn tan(self) -> Self::Output;
}
impl<T> Tan for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn tan(self) -> Self::Output {
		self.tan()
	}
}

/// Element-wise hyperbolic cosine operation.
pub trait Cosh {
	/// Type of the result, aka. of [`Self::cosh`].
	type Output;
	/// Compute the hyperbolic cosine of `self`.
	fn cosh(self) -> Self::Output;
}
impl<T> Cosh for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn cosh(self) -> Self::Output {
		self.cosh()
	}
}

/// Element-wise hyperbolic sine operation.
pub trait Sinh {
	/// Type of the result, aka. of [`Self::sinh`].
	type Output;
	/// Compute the hyperbolic sine of `self`.
	fn sinh(self) -> Self::Output;
}
impl<T> Sinh for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn sinh(self) -> Self::Output {
		self.sinh()
	}
}

/// Element-wise hyperbolic tangent operation.
pub trait Tanh {
	/// Type of the result, aka. of [`Self::tanh`].
	type Output;
	/// Compute the hyperbolic tangent of `self`.
	fn tanh(self) -> Self::Output;
}
impl<T> Tanh for T
where
	T: num_traits::real::Real,
{
	type Output = Self;
	fn tanh(self) -> Self::Output {
		self.tanh()
	}
}

//####################
//# - trait: Physical Constants
//# ###################
/// Representations of common physical constants.
///
/// # Units
/// Unless the implementor **explicitly** declares otherwise in pertinent
/// documentation, the output of all methods should be presumed to be given
/// in the SI unit system.
///
/// Any implementation returning non-SI values that are not documented as such
/// should be considered erroneous implementations of this trait.
pub trait HasPhysicalConstants {
	/// Representation of the electric permittivity of free space.
	fn vacuum_electric_permittivity() -> Self;
	/// Representation of the magnetic permeability of free space.
	fn vacuum_mag_permeability() -> Self;
	/// Representation of the characteristic impedance of vacuum.
	fn characteristic_impedance_of_vacuum() -> Self;
	/// Representation of the speed of light in vacuum.
	fn speed_of_light_in_vacuum() -> Self;
}

impl HasPhysicalConstants for f64 {
	fn vacuum_electric_permittivity() -> Self {
		physical_constants::VACUUM_ELECTRIC_PERMITTIVITY
	}
	fn vacuum_mag_permeability() -> Self {
		physical_constants::VACUUM_MAG_PERMEABILITY
	}
	fn characteristic_impedance_of_vacuum() -> Self {
		physical_constants::CHARACTERISTIC_IMPEDANCE_OF_VACUUM
	}
	fn speed_of_light_in_vacuum() -> Self {
		physical_constants::SPEED_OF_LIGHT_IN_VACUUM
	}
}

impl HasPhysicalConstants for f32 {
	fn vacuum_electric_permittivity() -> Self {
		// Perform infallible lossy conversion from `f64`.
		//
		// NOTE: `f64` -> `f32` conversions with `as` are explicitly lossy,
		// but make good decisions, and for this specific operation,
		// shouldn't ever need to panic.
		//
		// See: https://doc.rust-lang.org/reference/expressions/operator-expr.html#r-expr.as.numeric.float-narrowing
		//
		// NOTE: The entire reason that we're not blanket-`impl` with something
		// is that we could not find any widely used trait representing an
		// object that has an **infallible** lossy conversion from `f64`. The
		// closest was `num_traits::FromPrimitive, but that requires an
		// `.unwrap()` and is therefore not infallible.
		f64::vacuum_electric_permittivity() as f32
	}
	fn vacuum_mag_permeability() -> Self {
		// NOTE: See above.
		f64::vacuum_mag_permeability() as f32
	}
	fn characteristic_impedance_of_vacuum() -> Self {
		// NOTE: See above.
		f64::characteristic_impedance_of_vacuum() as f32
	}
	fn speed_of_light_in_vacuum() -> Self {
		// NOTE: See above.
		f64::speed_of_light_in_vacuum() as f32
	}
}

#[cfg(feature = "ordered-float")]
impl HasPhysicalConstants for ofl::OrderedFloat<f64> {
	fn vacuum_electric_permittivity() -> Self {
		ofl::OrderedFloat(f64::vacuum_electric_permittivity())
	}

	fn vacuum_mag_permeability() -> Self {
		ofl::OrderedFloat(f64::vacuum_mag_permeability())
	}

	fn characteristic_impedance_of_vacuum() -> Self {
		ofl::OrderedFloat(f64::characteristic_impedance_of_vacuum())
	}

	fn speed_of_light_in_vacuum() -> Self {
		ofl::OrderedFloat(f64::speed_of_light_in_vacuum())
	}
}

#[cfg(feature = "ordered-float")]
impl HasPhysicalConstants for ofl::OrderedFloat<f32> {
	fn vacuum_electric_permittivity() -> Self {
		ofl::OrderedFloat(f32::vacuum_electric_permittivity())
	}

	fn vacuum_mag_permeability() -> Self {
		ofl::OrderedFloat(f32::vacuum_mag_permeability())
	}

	fn characteristic_impedance_of_vacuum() -> Self {
		ofl::OrderedFloat(f32::characteristic_impedance_of_vacuum())
	}

	fn speed_of_light_in_vacuum() -> Self {
		ofl::OrderedFloat(f32::speed_of_light_in_vacuum())
	}
}
