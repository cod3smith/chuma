// SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>
//
// SPDX-License-Identifier: Apache-2.0

//! Provided: the syntax tree.

use crate::error::Pos;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

/// `pos` is where the number is, or where the operator is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Int { value: i64, pos: Pos },
    Negate { operand: Box<Expr>, pos: Pos },
    Binary { op: BinaryOp, left: Box<Expr>, right: Box<Expr>, pos: Pos },
}

impl fmt::Display for BinaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Rem => "%",
        })
    }
}

/// Prints the tree's shape: `1 + 2 * 3` becomes `(+ 1 (* 2 3))`.
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Int { value, .. } => write!(f, "{value}"),
            Expr::Negate { operand, .. } => write!(f, "(- {operand})"),
            Expr::Binary { op, left, right, .. } => write!(f, "({op} {left} {right})"),
        }
    }
}
