// SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>
//
// SPDX-License-Identifier: Apache-2.0

//! Part C: syntax tree to answer.

use crate::ast::Expr;
use crate::error::ChumaError;

/// Evaluates a tree.
///
/// TODO 11: `Int` and `Negate`.
///
/// TODO 12: `Binary`. Evaluate left, then right, then combine. If the result
/// doesn't fit in an `i64`, return an error at the operator that contains the
/// word "overflow".
/// Hint: `checked_add`, `checked_sub` and friends return `None` on overflow.
///
/// TODO 13: `/` and `%` by zero return an error at the operator that contains
/// the words "division by zero". Careful: `checked_div` returns `None` for
/// both zero and overflow, so check for zero first.
pub fn eval(expr: &Expr) -> Result<i64, ChumaError> {
    todo!("TODO 11: eval {expr}")
}
