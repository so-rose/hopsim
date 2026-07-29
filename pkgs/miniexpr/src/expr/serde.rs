// hopsim: serde.rs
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

#![cfg(all(feature = "alloc", feature = "serde"))]

//! Implementation

use super::Expr;

//####################
//# - impl: serde
//# ###################
impl<T> serde::Serialize for Expr<T>
where
	T: core::fmt::Debug + Clone + PartialEq,
{
	/// Serialize this expression.
	fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
	where
		S: serde::Serializer,
	{
		// TODO: Parse string to expression.
		todo!()
	}
}

/// Visitor object for serde deserialization.
struct ExprVisitor<T>(core::marker::PhantomData<T>);

impl<'de, T> serde::de::Visitor<'de> for ExprVisitor<T>
where
	T: core::fmt::Debug + Clone + PartialEq + num_traits::FromPrimitive,
{
	type Value = Expr<T>;

	/// String indicating an expected field.
	fn expecting(
		&self,
		formatter: &mut core::fmt::Formatter,
	) -> Result<(), core::fmt::Error> {
		formatter.write_str("a valid expression string")
	}

	// TODO: Convert these expressions to use `try_value`.

	/// Parse an expression from an [`f32`].
	fn visit_f32<E>(self, v: f32) -> Result<Self::Value, E>
	where
		E: serde::de::Error,
	{
		Ok(Expr::value(T::from_f32(v).unwrap()))
	}

	/// Parse an expression from an [`f64`].
	fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
	where
		E: serde::de::Error,
	{
		Ok(Expr::value(T::from_f64(v).unwrap()))
	}

	/// Parse an expression from an [`i32`].
	fn visit_i32<E>(self, v: i32) -> Result<Self::Value, E>
	where
		E: serde::de::Error,
	{
		Ok(Expr::value(T::from_i32(v).unwrap()))
	}

	/// Parse an expression from an [`i64`].
	fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
	where
		E: serde::de::Error,
	{
		Ok(Expr::value(T::from_i64(v).unwrap()))
	}

	/// Parse an expression from an [`u32`].
	fn visit_u32<E>(self, v: u32) -> Result<Self::Value, E>
	where
		E: serde::de::Error,
	{
		Ok(Expr::value(T::from_u32(v).unwrap()))
	}

	/// Parse an expression from an [`u64`].
	fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
	where
		E: serde::de::Error,
	{
		Ok(Expr::value(T::from_u64(v).unwrap()))
	}

	/// Parse an expression from a `&str`.
	fn visit_borrowed_str<E>(self, _v: &'de str) -> Result<Self::Value, E>
	where
		E: serde::de::Error,
	{
		// TODO: Write a simple expression parser with `winnow`.
		todo!()
	}
}

impl<'de, T> serde::Deserialize<'de> for Expr<T>
where
	T: core::fmt::Debug + Clone + PartialEq + num_traits::FromPrimitive,
{
	/// Deserialize this expression.
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where
		D: serde::Deserializer<'de>,
	{
		deserializer.deserialize_str(ExprVisitor(core::marker::PhantomData))
	}
}
