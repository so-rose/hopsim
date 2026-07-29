// hopsim: field.rs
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

//! Definitions of the electromagnetic field.

use crate::CrtAx3;

//####################
//# - enum: Electromagnetic Field
//# ###################
/// A specifically named electromagnetic field
#[subenum::subenum(EBField, EHField, PMField)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy, strum::EnumIter)]
pub enum Field {
	/// The electric field, describing direct force on charges.
	///
	/// Expressed in units of `volt * meter`.
	#[subenum(EBField, EHField)]
	E,

	/// The magnetic field, describing perpendicular force on charges.
	///
	/// Expressed in units of `tesla`.
	#[subenum(EBField)]
	B,

	/// The electric displacement field.
	///
	/// Expressed in units of `volt * meter`.
	D,

	/// The demagnetizing field.
	#[subenum(EHField)]
	H,

	/// The polarization field, expressing density of electric dipole moments.
	#[subenum(PMField)]
	P,

	/// The magnetization field, expressing density of magnetic dipole moments.
	#[subenum(PMField)]
	M,
}

/// `x` component of the electric field.
pub const EX: (EHField, CrtAx3) = (EHField::E, CrtAx3::X);
/// `y` component of the electric field.
pub const EY: (EHField, CrtAx3) = (EHField::E, CrtAx3::Y);
/// `z` component of the electric field.
pub const EZ: (EHField, CrtAx3) = (EHField::E, CrtAx3::Z);
/// `x` component of the demagnetizing field.
pub const HX: (EHField, CrtAx3) = (EHField::H, CrtAx3::X);
/// `y` component of the demagnetizing field.
pub const HY: (EHField, CrtAx3) = (EHField::H, CrtAx3::Y);
/// `z` component of the demagnetizing field.
pub const HZ: (EHField, CrtAx3) = (EHField::H, CrtAx3::Z);
