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

use miniexpr::{Expr, prelude::*};

fn mk_box_expr(box_center: f32, box_width: f32) -> Expr<f32> {
	let mut q = ((Expr::arg() - box_center).abs() - box_width / 2.0).store();

	q.cp().max(0.0).magnitude() + q.mv().unary_max().min(0.0)
}

#[test]
fn test_box_expr_eval() {
	let expr = mk_box_expr(0.0, 2.0);

	println!("{:?}", expr.eval([1.0]))
}
