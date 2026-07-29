// hopsim: sign.rs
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

//! Defines [`Sign`].

//####################
//# - enum: Sign
//# ###################
/// Sign of a number, which can be considered its one-dimensional orientation.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
pub enum Sign {
	/// Positive sign.
	Plus,
	/// Negative sign.
	Minus,
}
