// SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>
//
// SPDX-License-Identifier: Apache-2.0

//! Trees are built by hand here, so these tests don't depend on your parser.
//! The `finish_line` tests at the bottom use all three stages.

use chuma::ast::BinaryOp::{self, *};
use chuma::ast::Expr;
use chuma::error::Pos;
use chuma::interp::eval;
use chuma::run;

const NUMBER: Pos = Pos { line: 1, col: 1 };
const OPERATOR: Pos = Pos { line: 1, col: 9 };

fn int(value: i64) -> Expr {
    Expr::Int { value, pos: NUMBER }
}

fn neg(operand: Expr) -> Expr {
    Expr::Negate { operand: Box::new(operand), pos: OPERATOR }
}

fn bin(op: BinaryOp, left: Expr, right: Expr) -> Expr {
    Expr::Binary { op, left: Box::new(left), right: Box::new(right), pos: OPERATOR }
}

fn assert_fails(tree: Expr, words: &str) {
    let error = eval(&tree).unwrap_err();
    assert_eq!(error.pos, OPERATOR);
    assert!(error.message.contains(words), "message was: {}", error.message);
}

#[test]
fn todo_11_numbers_and_negation() {
    assert_eq!(eval(&int(42)), Ok(42));
    assert_eq!(eval(&neg(int(5))), Ok(-5));
    assert_eq!(eval(&neg(neg(int(5)))), Ok(5));
}

#[test]
fn todo_11_negation_can_overflow() {
    assert_fails(neg(int(i64::MIN)), "overflow");
}

#[test]
fn todo_12_arithmetic() {
    assert_eq!(eval(&bin(Add, int(7), int(2))), Ok(9));
    assert_eq!(eval(&bin(Sub, int(7), int(2))), Ok(5));
    assert_eq!(eval(&bin(Mul, int(7), int(2))), Ok(14));
    assert_eq!(eval(&bin(Div, int(7), int(2))), Ok(3));
    assert_eq!(eval(&bin(Rem, int(7), int(2))), Ok(1));
}

#[test]
fn todo_12_division_rounds_toward_zero() {
    assert_eq!(eval(&bin(Div, int(-7), int(2))), Ok(-3));
    assert_eq!(eval(&bin(Rem, int(-7), int(2))), Ok(-1));
}

#[test]
fn todo_12_nested_trees() {
    assert_eq!(eval(&bin(Add, int(1), bin(Mul, int(2), int(3)))), Ok(7));
}

#[test]
fn todo_12_overflow_is_an_error() {
    assert_fails(bin(Add, int(i64::MAX), int(1)), "overflow");
    assert_fails(bin(Sub, int(i64::MIN), int(1)), "overflow");
    assert_fails(bin(Mul, int(i64::MAX), int(2)), "overflow");
    assert_fails(bin(Div, int(i64::MIN), int(-1)), "overflow");
}

#[test]
fn todo_13_division_by_zero_is_an_error() {
    assert_fails(bin(Div, int(1), int(0)), "division by zero");
    assert_fails(bin(Rem, int(1), int(0)), "division by zero");
}

#[test]
fn finish_line_answers() {
    assert_eq!(run("(1 + 2) * -3"), Ok(-9));
    assert_eq!(run("10 - 4 - 3 // groups left"), Ok(3));
    assert_eq!(run("2 + 3 * 4 % 5"), Ok(4));
}

#[test]
fn finish_line_errors_point_at_the_problem() {
    assert_eq!(run("1 +\n  2 / 0").unwrap_err().pos, Pos { line: 2, col: 5 });
    assert_eq!(run("1 $ 2").unwrap_err().pos, Pos { line: 1, col: 3 });
    assert_eq!(run("(1 + 2").unwrap_err().pos, Pos { line: 1, col: 7 });
}
