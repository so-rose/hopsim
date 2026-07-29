// hopsim: convert.rs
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

//! Defines conversions to and from [`crate::Shaped`].

use super::Shaped;

impl<T, const DIMS: usize> From<[T; DIMS]> for Shaped<T, DIMS> {
	/// Interpret a square 1D array as a [`Shaped::ColVec`].
	fn from(value: [T; DIMS]) -> Self {
		Self::ColVec(value)
	}
}

impl<T, const DIMS: usize> From<[[T; DIMS]; DIMS]> for Shaped<T, DIMS> {
	/// Interpret a square 2D array as a [`Shaped::SqRowMat`].
	fn from(value: [[T; DIMS]; DIMS]) -> Self {
		Self::SqRowMat(value)
	}
}

// TODO: Write the rest of this module similarly to `crate::expr::convert`.
