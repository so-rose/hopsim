// hopsim: expr_evaluation.rs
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

//! Test expression evaluation.

use miniexpr::{Expr, Shaped, ShapedExpr, prelude::*};

fn mk_1d_box_expr(box_center: f64, box_width: f64) -> Expr<f64> {
	let arg: Expr<f64> = Expr::arg();
	let mut q = ((arg - box_center).abs() - box_width / 2.0).store();

	q.cp().max(0.0).magnitude() + q.mv().unary_max().min(0.0)
}

fn mk_box_expr<const DIMS: usize>(
	box_center: Shaped<f64, DIMS>,
	box_width: Shaped<f64, DIMS>,
) -> ShapedExpr<f64, DIMS> {
	let arg: ShapedExpr<f64, DIMS> = Expr::arg();
	let mut q = ((arg - box_center).abs() - box_width / 2.0).store();

	q.cp().max(0.0).magnitude() + q.mv().unary_max().min(0.0)
}

#[test]
fn test_1d_box_expr_eval() {
	let expr = mk_1d_box_expr(0.0, 2.0);

	println!("1D Box: {:?}", expr.try_eval([1.0]))
}

#[test]
fn test_box_expr_eval() {
	let expr = mk_box_expr([0.0, 0.0, 0.0].into(), Shaped::Scalar(2.0));

	println!("3D Box: {:?}", expr.try_eval([[3.0, 0.0, 0.0].into()]))
}
