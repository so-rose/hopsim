// hopsim: ax.rs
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

//! Axis types that help define electromagnetic stimulation problems.

//####################
//# - enum: Cartesian 3D Axis
//# ###################
/// Cartesian axis directions, in the conventional, orthogonal sense.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(
	Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, strum::EnumIter,
)]
pub enum CrtAx3 {
	/// First direction from the origin.
	X,

	/// Second direction from the origin.
	///
	/// May be chosen as any vector orthogonal to [`Self::X`].
	Y,

	/// Third direction from the origin.
	///
	/// Conventionally chosen as the cross-product of [`Self::X`] and
	/// [`Self::Y`].
	Z,
}

impl CrtAx3 {
	/// Interpret this as an index, presuming `(x,y,z)` order.
	pub fn idx(&self) -> usize {
		match self {
			Self::X => 0,
			Self::Y => 1,
			Self::Z => 2,
		}
	}

	/// Convert (x, y, z) coordinates to (r, theta, phi) coordinates.
	///
	/// # References
	/// - Griffiths p. 38 and back cover.
	/// - https://en.wikipedia.org/wiki/Spherical_coordinate_system#Coordinate_system_conversions
	pub fn to_spherical(xyz: [f64; 3]) -> [f64; 3] {
		// TODO: Make this type generic in the same way that
		// `SphAx::to_cartesian` is.
		let (x, y, z) = (xyz[0], xyz[1], xyz[2]);
		[
			(x.powf(2.) * y.powf(2.) * z.powf(2.)).sqrt(),
			f64::atan2(x.powf(2.) + y.powf(2.).sqrt(), z).atan(),
			f64::atan2(y, x),
		]
	}
}

impl core::fmt::Display for CrtAx3 {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		match self {
			Self::X => f.write_str("x"),
			Self::Y => f.write_str("y"),
			Self::Z => f.write_str("z"),
		}
	}
}

//####################
//# - enum: Spherical Axis
//# ###################
/// Axes used to express spherical coordinates, following the convention
/// established by `ISO 80000-2:2019` (commonly called the "physics
/// convention").
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(
	Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, strum::EnumIter,
)]
pub enum SphAx {
	/// Radius, namely the slant distance to the origin.
	R,

	/// Inclination, namely the (polar) angle with respect to the positive polar
	/// axis.
	Theta,

	/// Azimuth, namely the (azimuthal) angle of rotation from the initial
	/// meridian plane.
	Phi,
}
impl SphAx {
	/// Convert a 3D point in `ISO 80000-2:2019` spherical coordinates to
	/// Cartesian coordinates.
	pub fn to_cartesian<T>(p: [T; 3]) -> [T; 3]
	where
		T: Clone
			+ core::ops::Mul<Output = T>
			+ miniexpr::Sin<Output = T>
			+ miniexpr::Cos<Output = T>,
	{
		let [r, theta, phi] = p;
		[
			r.clone() * theta.clone().sin() * phi.clone().cos(),
			r.clone() * theta.clone().sin() * phi.sin(),
			r * theta.cos(),
		]
	}
}

impl core::fmt::Display for SphAx {
	fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
		match self {
			Self::R => f.write_str("r"),
			Self::Theta => f.write_str("theta"),
			Self::Phi => f.write_str("phi"),
		}
	}
}
