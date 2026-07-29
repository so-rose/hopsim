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

//! Foundation for defining electromagnetic simulation models, and their
//! solutions.

#![no_std]
#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

mod field;
mod math;

pub use field::{EBField, EHField, EX, EY, EZ, Field, HX, HY, HZ, PMField};
pub use math::{CrtAx3, Sign, SphAx};
