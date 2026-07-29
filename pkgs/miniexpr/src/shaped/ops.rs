// hopsim: ops.rs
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

//! Implement various operators on [`Shaped`] to make it nicer to work with.

use super::Shaped;
use crate::{
	Abs, Cbrt, Cos, Cosh, Dot, Exp, Exp2, ExpM1, HasPhysicalConstants, Ln,
	Log2, Log10, Magnitude, Max, Min, Pow, Recip, Round, Sin, Sinh, Sqrt, Tan,
	Tanh, UnaryMax, UnaryMin,
};

//####################
//# - impl: Zero-Operator w/num_traits::Zero
//# ###################
impl<T, const DIMS: usize> num_traits::Zero for Shaped<T, DIMS>
where
	T: Clone + PartialEq + num_traits::Zero + core::ops::Add,
{
	fn zero() -> Self {
		Shaped::Scalar(T::zero())
	}

	fn is_zero(&self) -> bool {
		let zero = T::zero();
		match self {
			Shaped::Scalar(value) => value == &zero,
			Shaped::RowVec(values)
			| Shaped::ColVec(values)
			| Shaped::DiagMat(values) => values.iter().all(|v| v == &zero),
			Shaped::SqRowMat(sq_mat) | Shaped::SqColMat(sq_mat) => {
				sq_mat.iter().all(|row| row.iter().all(|v| v == &zero))
			}
		}
	}
}

//####################
//# - impl: One-Operator w/num_traits::One
//# ###################
impl<T, const DIMS: usize> num_traits::One for Shaped<T, DIMS>
where
	T: Clone + PartialEq + num_traits::Zero + num_traits::One + core::ops::Mul,
{
	fn one() -> Self {
		Shaped::Scalar(T::one())
	}

	fn is_one(&self) -> bool {
		let one = T::one();
		match self {
			Shaped::Scalar(s) => s == &one,
			Shaped::RowVec(values)
			| Shaped::ColVec(values)
			| Shaped::DiagMat(values) => values.iter().all(|v| v == &one),
			Shaped::SqRowMat(sq_mat) | Shaped::SqColMat(sq_mat) => {
				sq_mat.iter().all(|row| row.iter().all(|v| v == &one))
			}
		}
	}
}

//####################
//# - impl(s): Binary Operations w/Shaped (Scalar-Like)
//# ###################
/// Implement a binary-operation trait on [`Shaped`] by manually implementing
/// all possible combinations.
macro_rules! impl_binary_op_with_shaped {
	($trait:path, $ttrait:path, $method:ident) => {
		impl<T, const DIMS: usize> $trait for Shaped<T, DIMS>
		where
			T: Clone + num_traits::Zero + $ttrait,
		{
			type Output = Self;

			fn $method(self, rhs: Shaped<T, DIMS>) -> Self::Output {
				match (self, rhs) {
					//####################
					//# - Scalar | *
					//# ###################
					(Shaped::Scalar(l), Shaped::Scalar(r)) => {
						Shaped::Scalar(l.$method(r))
					}
					(Shaped::Scalar(l), Shaped::RowVec(r)) => {
						Shaped::RowVec(r.map(|r_i| l.clone().$method(r_i)))
					}
					(Shaped::Scalar(l), Shaped::ColVec(r)) => {
						Shaped::ColVec(r.map(|r_i| l.clone().$method(r_i)))
					}
					(Shaped::Scalar(l), Shaped::DiagMat(r)) => {
						let mut r_iter = r.into_iter();
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								if i == j {
									l.clone().$method(r_iter.next().unwrap())
								} else {
									l.clone().$method(T::zero())
								}
							})
						}))
					}
					(Shaped::Scalar(l), Shaped::SqRowMat(r)) => {
						Shaped::SqRowMat(
							r.map(|row| {
								row.map(|r_ij| l.clone().$method(r_ij))
							}),
						)
					}
					(Shaped::Scalar(l), Shaped::SqColMat(r)) => {
						Shaped::SqRowMat(
							r.map(|col| {
								col.map(|r_ij| l.clone().$method(r_ij))
							}),
						)
					}

					//####################
					//# - RowVec | *
					//# ###################
					(Shaped::RowVec(l), Shaped::Scalar(r)) => {
						Shaped::RowVec(l.map(|l_i| l_i.$method(r.clone())))
					}
					(Shaped::RowVec(l), Shaped::RowVec(r)) => {
						Shaped::RowVec(core::array::from_fn(|i| {
							l[i].clone().$method(r[i].clone())
						}))
					}
					(Shaped::RowVec(l), Shaped::ColVec(r)) => {
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								l[j].clone().$method(r[i].clone())
							})
						}))
					}
					(Shaped::RowVec(l), Shaped::DiagMat(r)) => {
						let mut r_iter = r.into_iter();
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								if i == j {
									l[j].clone().$method(r_iter.next().unwrap())
								} else {
									l[j].clone().$method(T::zero())
								}
							})
						}))
					}
					(Shaped::RowVec(l), Shaped::SqRowMat(r)) => {
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								l[j].clone().$method(r[i][j].clone())
							})
						}))
					}
					(Shaped::RowVec(l), Shaped::SqColMat(r)) => {
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								l[i].clone().$method(r[i][j].clone())
							})
						}))
					}
					//####################
					//# - ColVec | *
					//# ###################
					(Shaped::ColVec(l), Shaped::Scalar(r)) => {
						Shaped::ColVec(l.map(|l_i| l_i.$method(r.clone())))
					}
					(Shaped::ColVec(l), Shaped::RowVec(r)) => {
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								l[i].clone().$method(r[j].clone())
							})
						}))
					}
					(Shaped::ColVec(l), Shaped::ColVec(r)) => {
						Shaped::ColVec(core::array::from_fn(|i| {
							l[i].clone().$method(r[i].clone())
						}))
					}
					(Shaped::ColVec(l), Shaped::DiagMat(r)) => {
						let mut r_iter = r.into_iter();
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								if i == j {
									l[i].clone().$method(r_iter.next().unwrap())
								} else {
									l[i].clone().$method(T::zero())
								}
							})
						}))
					}
					(Shaped::ColVec(l), Shaped::SqRowMat(r)) => {
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								l[i].clone().$method(r[i][j].clone())
							})
						}))
					}
					(Shaped::ColVec(l), Shaped::SqColMat(r)) => {
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								l[j].clone().$method(r[i][j].clone())
							})
						}))
					}
					//####################
					//# - DiagMat | *
					//# ###################
					(Shaped::DiagMat(l), Shaped::Scalar(r)) => {
						let mut l_iter = l.into_iter();
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								if i == j {
									l_iter.next().unwrap().$method(r.clone())
								} else {
									T::zero().$method(r.clone())
								}
							})
						}))
					}
					(Shaped::DiagMat(l), Shaped::RowVec(r)) => {
						let mut l_iter = l.into_iter();
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								if i == j {
									l_iter.next().unwrap().$method(r[j].clone())
								} else {
									T::zero().$method(r[i].clone())
								}
							})
						}))
					}
					(Shaped::DiagMat(l), Shaped::ColVec(r)) => {
						let mut l_iter = l.into_iter();
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								if i == j {
									l_iter.next().unwrap().$method(r[i].clone())
								} else {
									T::zero().$method(r[i].clone())
								}
							})
						}))
					}
					(Shaped::DiagMat(l), Shaped::DiagMat(r)) => {
						let mut r_iter = r.into_iter();
						Shaped::DiagMat(
							l.map(|l_i| l_i.$method(r_iter.next().unwrap())),
						)
					}
					(Shaped::DiagMat(l), Shaped::SqRowMat(r)) => {
						let mut l_iter = l.into_iter();
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								if i == j {
									l_iter
										.next()
										.unwrap()
										.$method(r[i][j].clone())
								} else {
									T::zero().$method(r[i][j].clone())
								}
							})
						}))
					}
					(Shaped::DiagMat(l), Shaped::SqColMat(r)) => {
						let mut l_iter = l.into_iter();
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								if i == j {
									l_iter
										.next()
										.unwrap()
										.clone()
										.$method(r[i][j].clone())
								} else {
									T::zero().$method(r[i][j].clone())
								}
							})
						}))
					}
					//####################
					//# - SqRowMat | *
					//# ###################
					(Shaped::SqRowMat(_l), Shaped::Scalar(_r)) => {
						todo!()
					}
					(Shaped::SqRowMat(_l), Shaped::RowVec(_r)) => {
						todo!()
					}
					(Shaped::SqRowMat(_l), Shaped::ColVec(_r)) => {
						todo!()
					}
					(Shaped::SqRowMat(_l), Shaped::DiagMat(_r)) => {
						todo!()
					}
					(Shaped::SqRowMat(_l), Shaped::SqRowMat(_r)) => {
						todo!()
					}
					(Shaped::SqRowMat(_l), Shaped::SqColMat(_r)) => {
						todo!()
					}
					//####################
					//# - SqColMat | *
					//# ###################
					(Shaped::SqColMat(_l), Shaped::Scalar(_r)) => {
						todo!()
					}
					(Shaped::SqColMat(_l), Shaped::RowVec(_r)) => {
						todo!()
					}
					(Shaped::SqColMat(_l), Shaped::ColVec(_r)) => {
						todo!()
					}
					(Shaped::SqColMat(_l), Shaped::DiagMat(_r)) => {
						todo!()
					}
					(Shaped::SqColMat(_l), Shaped::SqRowMat(_r)) => {
						todo!()
					}
					(Shaped::SqColMat(_l), Shaped::SqColMat(_r)) => {
						todo!()
					}
				}
			}
		}
	};
}

impl_binary_op_with_shaped!(core::ops::Add, core::ops::Add<Output = T>, add);
impl_binary_op_with_shaped!(core::ops::Sub, core::ops::Sub<Output = T>, sub);
impl_binary_op_with_shaped!(core::ops::Mul, core::ops::Mul<Output = T>, mul);
impl_binary_op_with_shaped!(core::ops::Div, core::ops::Div<Output = T>, div);
impl_binary_op_with_shaped!(core::ops::Rem, core::ops::Rem<Output = T>, rem);
impl_binary_op_with_shaped!(Pow, Pow<Output = T>, pow);
impl_binary_op_with_shaped!(Min, Min<Output = T>, min);
impl_binary_op_with_shaped!(Max, Max<Output = T>, max);

//####################
//# - impl(s): Binary Operations w/Shaped (Shape-Aware)
//# ###################
// TODO: Implement Dot properly. this is not properly.
impl<T, const DIMS: usize> Dot for Shaped<T, DIMS>
where
	T: Clone
		+ num_traits::Zero
		+ core::ops::Add<Output = T>
		+ core::ops::Mul<Output = T>,
{
	type Output = Self;

	fn dot(self, rhs: Shaped<T, DIMS>) -> Self::Output {
		match (self, rhs) {
			//####################
			//# - Scalar | *
			//# ###################
			(Shaped::Scalar(l), Shaped::Scalar(r)) => Shaped::Scalar(l * r),
			(Shaped::Scalar(l), Shaped::RowVec(r)) => {
				Shaped::RowVec(r.map(|r_i| l.clone() * r_i))
			}
			(Shaped::Scalar(l), Shaped::ColVec(r)) => {
				Shaped::ColVec(r.map(|r_i| l.clone() * r_i))
			}
			(Shaped::Scalar(l), Shaped::DiagMat(r)) => {
				Shaped::DiagMat(r.map(|r_ij| l.clone() * r_ij))
			}
			(Shaped::Scalar(l), Shaped::SqRowMat(r)) => {
				Shaped::SqRowMat(r.map(|row| row.map(|r_ij| l.clone() * r_ij)))
			}
			(Shaped::Scalar(l), Shaped::SqColMat(r)) => {
				Shaped::SqRowMat(r.map(|row| row.map(|r_ij| l.clone() * r_ij)))
			}

			//####################
			//# - RowVec | *
			//# ###################
			(Shaped::RowVec(l), Shaped::Scalar(r)) => {
				Shaped::RowVec(l.map(|l_i| l_i * r.clone()))
			}
			(Shaped::RowVec(l), Shaped::RowVec(r) | Shaped::ColVec(r)) => {
				Shaped::Scalar(
					l.into_iter()
						.zip(r)
						.map(|(l_i, r_i)| l_i * r_i)
						.reduce(|acc, value| acc + value)
						.unwrap(),
				)
			}
			(Shaped::RowVec(_l), Shaped::DiagMat(_r)) => {
				todo!()
			}
			(Shaped::RowVec(_l), Shaped::SqRowMat(_r)) => {
				todo!()
			}
			(Shaped::RowVec(_l), Shaped::SqColMat(_r)) => {
				todo!()
			}
			//####################
			//# - ColVec | *
			//# ###################
			(Shaped::ColVec(l), Shaped::Scalar(r)) => {
				Shaped::ColVec(l.map(|l_i| l_i * r.clone()))
			}
			(Shaped::ColVec(l), Shaped::RowVec(r)) => {
				Shaped::SqRowMat(core::array::from_fn(|i| {
					core::array::from_fn(|j| l[i].clone() * r[j].clone())
				}))
			}
			(Shaped::ColVec(l), Shaped::ColVec(r)) => Shaped::Scalar(
				l.into_iter()
					.zip(r)
					.map(|(l_i, r_i)| l_i * r_i)
					.reduce(|acc, value| acc + value)
					.unwrap(),
			),
			(Shaped::ColVec(_l), Shaped::DiagMat(_r)) => {
				todo!()
			}
			(Shaped::ColVec(_l), Shaped::SqRowMat(_r)) => {
				todo!()
			}
			(Shaped::ColVec(_l), Shaped::SqColMat(_r)) => {
				todo!()
			}
			//####################
			//# - DiagMat | *
			//# ###################
			(Shaped::DiagMat(l), Shaped::Scalar(r)) => {
				Shaped::DiagMat(l.map(|l_ij| l_ij * r.clone()))
			}
			(Shaped::DiagMat(_l), Shaped::RowVec(_r)) => {
				todo!()
			}
			(Shaped::DiagMat(l), Shaped::ColVec(r)) => {
				Shaped::ColVec(core::array::from_fn(|i| {
					l[i].clone() * r[i].clone()
				}))
			}
			(Shaped::DiagMat(l), Shaped::DiagMat(r)) => {
				Shaped::DiagMat(core::array::from_fn(|i| {
					l[i].clone() * r[i].clone()
				}))
			}
			(Shaped::DiagMat(_l), Shaped::SqRowMat(_r)) => {
				todo!()
			}
			(Shaped::DiagMat(_l), Shaped::SqColMat(_r)) => {
				todo!()
			}
			//####################
			//# - SqRowMat | *
			//# ###################
			(Shaped::SqRowMat(_l), Shaped::Scalar(_r)) => {
				todo!()
			}
			(Shaped::SqRowMat(_l), Shaped::RowVec(_r)) => {
				todo!()
			}
			(Shaped::SqRowMat(_l), Shaped::ColVec(_r)) => {
				todo!()
			}
			(Shaped::SqRowMat(_l), Shaped::DiagMat(_r)) => {
				todo!()
			}
			(Shaped::SqRowMat(_l), Shaped::SqRowMat(_r)) => {
				todo!()
			}
			(Shaped::SqRowMat(_l), Shaped::SqColMat(_r)) => {
				todo!()
			}
			//####################
			//# - SqColMat | *
			//# ###################
			(Shaped::SqColMat(_l), Shaped::Scalar(_r)) => {
				todo!()
			}
			(Shaped::SqColMat(_l), Shaped::RowVec(_r)) => {
				todo!()
			}
			(Shaped::SqColMat(_l), Shaped::ColVec(_r)) => {
				todo!()
			}
			(Shaped::SqColMat(_l), Shaped::DiagMat(_r)) => {
				todo!()
			}
			(Shaped::SqColMat(_l), Shaped::SqRowMat(_r)) => {
				todo!()
			}
			(Shaped::SqColMat(_l), Shaped::SqColMat(_r)) => {
				todo!()
			}
		}
	}
}

//####################
//# - impl(s): Binary Operations w/Value
//# ###################
/// Implement a binary-operation trait on [`Shaped`], when the right-hand side
/// is a scalar inner-type.
macro_rules! impl_binary_op_with_value {
	($trait:path, $ttrait:path, $method:ident) => {
		impl<T, const DIMS: usize> $trait for Shaped<T, DIMS>
		where
			T: Clone + num_traits::Zero + $ttrait,
		{
			type Output = Self;

			fn $method(self, rhs: T) -> Self::Output {
				self.$method(Shaped::Scalar(rhs))
			}
		}
	};
}
impl_binary_op_with_value!(core::ops::Add<T>, core::ops::Add<Output = T>, add);
impl_binary_op_with_value!(core::ops::Sub<T>, core::ops::Sub<Output = T>, sub);
impl_binary_op_with_value!(core::ops::Mul<T>, core::ops::Mul<Output = T>, mul);
impl_binary_op_with_value!(core::ops::Div<T>, core::ops::Div<Output = T>, div);
impl_binary_op_with_value!(core::ops::Rem<T>, core::ops::Rem<Output = T>, rem);
impl_binary_op_with_value!(Pow<T>, Pow<Output = T>, pow);
impl_binary_op_with_value!(Min<T>, Min<Output = T>, min);
impl_binary_op_with_value!(Max<T>, Max<Output = T>, max);

//####################
//# - impl(s): Binary Operations w/1D Array
//# ###################
/// Implement a binary-operation trait on [`Shaped`], when the right-hand side
/// is a an array of the same inner-type, by interpreting `RHS` as a column
/// vector.
macro_rules! impl_binary_op_with_value {
	($trait:path, $ttrait:path, $method:ident) => {
		impl<T, const DIMS: usize> $trait for Shaped<T, DIMS>
		where
			T: Clone + num_traits::Zero + $ttrait,
		{
			type Output = Self;

			fn $method(self, rhs: [T; DIMS]) -> Self::Output {
				self.$method(Shaped::ColVec(rhs))
			}
		}
	};
}
impl_binary_op_with_value!(
	core::ops::Add<[T; DIMS]>,
	core::ops::Add<Output = T>,
	add
);
impl_binary_op_with_value!(
	core::ops::Sub<[T; DIMS]>,
	core::ops::Sub<Output = T>,
	sub
);
impl_binary_op_with_value!(
	core::ops::Mul<[T; DIMS]>,
	core::ops::Mul<Output = T>,
	mul
);
impl_binary_op_with_value!(
	core::ops::Div<[T; DIMS]>,
	core::ops::Div<Output = T>,
	div
);
impl_binary_op_with_value!(
	core::ops::Rem<[T; DIMS]>,
	core::ops::Rem<Output = T>,
	rem
);
impl_binary_op_with_value!(Pow<[T; DIMS]>, Pow<Output = T>, pow);
impl_binary_op_with_value!(Min<[T; DIMS]>, Min<Output = T>, min);
impl_binary_op_with_value!(Max<[T; DIMS]>, Max<Output = T>, max);

//####################
//# - impl(s): Binary Operations w/2D Array
//# ###################
/// Implement a binary-operation trait on [`Shaped`], when the right-hand side
/// is a square 2D array of the same inner type, by interpreting `RHS` as a
/// row-major matrix.
macro_rules! impl_binary_op_with_value {
	($trait:path, $ttrait:path, $method:ident) => {
		impl<T, const DIMS: usize> $trait for Shaped<T, DIMS>
		where
			T: Clone + num_traits::Zero + $ttrait,
		{
			type Output = Self;

			fn $method(self, rhs: [[T; DIMS]; DIMS]) -> Self::Output {
				self.$method(Shaped::SqRowMat(rhs))
			}
		}
	};
}
impl_binary_op_with_value!(
	core::ops::Add<[[T; DIMS]; DIMS]>,
	core::ops::Add<Output = T>,
	add
);
impl_binary_op_with_value!(
	core::ops::Sub<[[T; DIMS]; DIMS]>,
	core::ops::Sub<Output = T>,
	sub
);
impl_binary_op_with_value!(
	core::ops::Mul<[[T; DIMS]; DIMS]>,
	core::ops::Mul<Output = T>,
	mul
);
impl_binary_op_with_value!(
	core::ops::Div<[[T; DIMS]; DIMS]>,
	core::ops::Div<Output = T>,
	div
);
impl_binary_op_with_value!(
	core::ops::Rem<[[T; DIMS]; DIMS]>,
	core::ops::Rem<Output = T>,
	rem
);
impl_binary_op_with_value!(Pow<[[T; DIMS]; DIMS]>, Pow<Output = T>, pow);
impl_binary_op_with_value!(Min<[[T; DIMS]; DIMS]>, Min<Output = T>, min);
impl_binary_op_with_value!(Max<[[T; DIMS]; DIMS]>, Max<Output = T>, max);

//####################
//# - impl: Unary Operations (Scalar-Like)
//# ###################
/// Implement a unary-operation trait on [`Shaped`], by simply applying the
/// trait to all elements.
macro_rules! impl_unary_op_on_shaped {
	($trait:path, $method:ident) => {
		impl<T, const DIMS: usize> $trait for Shaped<T, DIMS>
		where
			T: core::fmt::Debug
				+ Clone
				+ num_traits::Zero
				+ $trait
				+ From<<T as $trait>::Output>,
		{
			type Output = Self;

			fn $method(self) -> Self::Output {
				match self {
					Shaped::Scalar(value) => {
						Shaped::Scalar(value.$method().into())
					}
					Shaped::RowVec(values) => Shaped::RowVec(
						values.map(|value| value.$method().into()),
					),
					Shaped::ColVec(values) => Shaped::ColVec(
						values.map(|value| value.$method().into()),
					),
					Shaped::DiagMat(diag) => {
						Shaped::SqRowMat(core::array::from_fn(|i| {
							core::array::from_fn(|j| {
								if i == j {
									diag[j].clone().$method().into()
								} else {
									T::zero().$method().into()
								}
							})
						}))
					}
					Shaped::SqRowMat(sq_mat) | Shaped::SqColMat(sq_mat) => {
						Shaped::SqRowMat(sq_mat.map(|values| {
							values.map(|value| value.$method().into())
						}))
					}
				}
			}
		}
	};
}

impl_unary_op_on_shaped!(core::ops::Neg, neg);
impl_unary_op_on_shaped!(Abs, abs);
impl_unary_op_on_shaped!(Recip, recip);
impl_unary_op_on_shaped!(Sqrt, sqrt);
impl_unary_op_on_shaped!(Cbrt, cbrt);
impl_unary_op_on_shaped!(Round, round);
impl_unary_op_on_shaped!(Exp, exp);
impl_unary_op_on_shaped!(ExpM1, exp_m1);
impl_unary_op_on_shaped!(Exp2, exp2);
impl_unary_op_on_shaped!(Ln, ln);
impl_unary_op_on_shaped!(Log2, log2);
impl_unary_op_on_shaped!(Log10, log10);
impl_unary_op_on_shaped!(Cos, cos);
impl_unary_op_on_shaped!(Sin, sin);
impl_unary_op_on_shaped!(Tan, tan);
impl_unary_op_on_shaped!(Cosh, cosh);
impl_unary_op_on_shaped!(Sinh, sinh);
impl_unary_op_on_shaped!(Tanh, tanh);

//####################
//# - impl: Unary Operations (Shape-Aware)
//# ###################
impl<T, const DIMS: usize> UnaryMin for Shaped<T, DIMS>
where
	T: PartialOrd,
{
	type Output = Self;
	fn unary_min(self) -> Self::Output {
		match self {
			Shaped::Scalar(_) => self,
			Shaped::RowVec(values)
			| Shaped::ColVec(values)
			| Shaped::DiagMat(values) => Shaped::Scalar(
				values
					.into_iter()
					.reduce(|acc, value| if value < acc { value } else { acc })
					.unwrap(),
			),
			Shaped::SqRowMat(sq_mat) | Shaped::SqColMat(sq_mat) => {
				Shaped::Scalar(
					sq_mat
						.into_iter()
						.flat_map(|values| values.into_iter())
						.reduce(
							|acc, value| if value < acc { value } else { acc },
						)
						.unwrap(),
				)
			}
		}
	}
}
impl<T, const DIMS: usize> UnaryMax for Shaped<T, DIMS>
where
	T: PartialOrd,
{
	type Output = Self;
	fn unary_max(self) -> Self::Output {
		match self {
			Shaped::Scalar(_) => self.unary_max(),
			Shaped::RowVec(values)
			| Shaped::ColVec(values)
			| Shaped::DiagMat(values) => Shaped::Scalar(
				values
					.into_iter()
					.reduce(|acc, value| if value > acc { value } else { acc })
					.unwrap(),
			),
			Shaped::SqRowMat(sq_mat) | Shaped::SqColMat(sq_mat) => {
				Shaped::Scalar(
					sq_mat
						.into_iter()
						.flat_map(|values| values.into_iter())
						.reduce(
							|acc, value| if value > acc { value } else { acc },
						)
						.unwrap(),
				)
			}
		}
	}
}
impl<T, const DIMS: usize> Magnitude for Shaped<T, DIMS>
where
	T: Clone
		+ num_traits::Zero
		+ core::ops::Add<Output = T>
		+ core::ops::Mul<Output = T>
		+ Sqrt<Output = T>,
{
	type Output = Self;
	fn magnitude(self) -> Self::Output {
		match self {
			Shaped::Scalar(_) => self,
			Shaped::RowVec(values) | Shaped::ColVec(values) => Shaped::Scalar(
				values
					.into_iter()
					.fold(T::zero(), |acc, value| acc + value.clone() * value)
					.sqrt(),
			),
			Shaped::DiagMat(_) | Shaped::SqRowMat(_) | Shaped::SqColMat(_) => {
				todo!("'Magnitude' trait not yet implemented for matrices")
			}
		}
	}
}

//####################
//# - impl: Physical Constants
//# ###################
impl<T, const DIMS: usize> HasPhysicalConstants for Shaped<T, DIMS>
where
	T: HasPhysicalConstants,
{
	fn vacuum_electric_permittivity() -> Self {
		Self::Scalar(T::vacuum_electric_permittivity())
	}

	fn vacuum_mag_permeability() -> Self {
		Self::Scalar(T::vacuum_mag_permeability())
	}

	fn characteristic_impedance_of_vacuum() -> Self {
		Self::Scalar(T::characteristic_impedance_of_vacuum())
	}

	fn speed_of_light_in_vacuum() -> Self {
		Self::Scalar(T::speed_of_light_in_vacuum())
	}
}
