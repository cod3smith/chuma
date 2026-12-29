// SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>
//
// SPDX-License-Identifier: Apache-2.0

//! Tokens are built by hand here, so these tests don't depend on your lexer.

use chuma::ast::BinaryOp;
use chuma::error::{Pos, ChumaError};
use chuma::parser::{Parser, infix_op, parse};
use chuma::token::Token;
use chuma::token::TokenKind::{self, *};

/// Puts each token in its own column: the first at 1, the second at 2, ...
fn tokens(kinds: &[TokenKind]) -> Vec<Token> {
    kinds
        .iter()
        .copied()
        .chain([Eof])
        .enumerate()
        .map(|(i, kind)| Token { kind, pos: Pos { line: 1, col: i + 1 } })
        .collect()
}

fn expr(kinds: &[TokenKind]) -> Result<String, ChumaError> {
    Parser::new(tokens(kinds)).parse_expr(0).map(|e| e.to_string())
}

#[test]
fn todo_05_parses_a_number() {
    let tree = Parser::new(tokens(&[Int(7)])).parse_primary().unwrap();
    assert_eq!(tree.to_string(), "7");
}

#[test]
fn todo_05_rejects_other_tokens() {
    let error = Parser::new(tokens(&[Star])).parse_primary().unwrap_err();
    assert_eq!(error.pos.col, 1);
    assert!(Parser::new(tokens(&[])).parse_primary().is_err());
}

#[test]
fn todo_06_parses_negation() {
    let unary = |kinds: &[TokenKind]| Parser::new(tokens(kinds)).parse_unary().unwrap().to_string();
    assert_eq!(unary(&[Int(5)]), "5");
    assert_eq!(unary(&[Minus, Int(5)]), "(- 5)");
    assert_eq!(unary(&[Minus, Minus, Int(5)]), "(- (- 5))");
}

#[test]
fn todo_07_knows_operator_precedence() {
    let (add, add_power) = infix_op(Plus).unwrap();
    let (sub, sub_power) = infix_op(Minus).unwrap();
    let (mul, mul_power) = infix_op(Star).unwrap();
    let (div, div_power) = infix_op(Slash).unwrap();
    let (rem, rem_power) = infix_op(Percent).unwrap();
    assert_eq!(
        [add, sub, mul, div, rem],
        [BinaryOp::Add, BinaryOp::Sub, BinaryOp::Mul, BinaryOp::Div, BinaryOp::Rem]
    );
    assert_eq!(add_power, sub_power);
    assert_eq!(mul_power, div_power);
    assert_eq!(mul_power, rem_power);
    assert!(mul_power > add_power);
    assert_eq!(infix_op(Int(1)), None);
    assert_eq!(infix_op(RParen), None);
    assert_eq!(infix_op(Eof), None);
}

#[test]
fn todo_08_multiplication_binds_tighter() {
    assert_eq!(expr(&[Int(1), Plus, Int(2), Star, Int(3)]).unwrap(), "(+ 1 (* 2 3))");
    assert_eq!(expr(&[Int(1), Star, Int(2), Plus, Int(3)]).unwrap(), "(+ (* 1 2) 3)");
}

#[test]
fn todo_08_same_power_groups_left() {
    assert_eq!(expr(&[Int(10), Minus, Int(4), Minus, Int(3)]).unwrap(), "(- (- 10 4) 3)");
    assert_eq!(expr(&[Int(8), Slash, Int(4), Star, Int(2)]).unwrap(), "(* (/ 8 4) 2)");
}

#[test]
fn todo_08_negation_binds_tightest() {
    assert_eq!(expr(&[Minus, Int(2), Star, Int(3)]).unwrap(), "(* (- 2) 3)");
    assert_eq!(expr(&[Int(2), Minus, Minus, Int(3)]).unwrap(), "(- 2 (- 3))");
}

#[test]
fn todo_08_missing_operand_is_an_error() {
    assert_eq!(expr(&[Int(1), Plus]).unwrap_err().pos.col, 3);
}

#[test]
fn todo_09_parentheses_override_precedence() {
    assert_eq!(
        expr(&[LParen, Int(1), Plus, Int(2), RParen, Star, Int(3)]).unwrap(),
        "(* (+ 1 2) 3)"
    );
    assert_eq!(expr(&[LParen, LParen, Int(4), RParen, RParen]).unwrap(), "4");
}

#[test]
fn todo_09_broken_parentheses_are_errors() {
    assert_eq!(expr(&[LParen, Int(1)]).unwrap_err().pos.col, 3);
    assert_eq!(expr(&[LParen, RParen]).unwrap_err().pos.col, 2);
}

#[test]
fn todo_10_parses_a_whole_expression() {
    assert_eq!(parse(tokens(&[Int(1), Plus, Int(2)])).unwrap().to_string(), "(+ 1 2)");
}

#[test]
fn todo_10_rejects_leftovers() {
    assert_eq!(parse(tokens(&[Int(1), Int(2)])).unwrap_err().pos.col, 2);
    assert_eq!(parse(tokens(&[Int(1), RParen])).unwrap_err().pos.col, 2);
    assert!(parse(tokens(&[])).is_err());
}
