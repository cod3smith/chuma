// SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>
//
// SPDX-License-Identifier: Apache-2.0

//! Part B: tokens to a syntax tree.

use crate::ast::{BinaryOp, Expr};
use crate::error::ChumaError;
use crate::token::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    index: usize,
}

/// TODO 10: parse one expression, then make sure nothing is left over.
///
/// Create a `Parser`, call `parse_expr(0)`, and return an error at the next
/// token unless it is `Eof`. Without this check, `1 2` would quietly mean `1`.
pub fn parse(tokens: Vec<Token>) -> Result<Expr, ChumaError> {
    todo!("TODO 10: parse {} tokens", tokens.len())
}

/// TODO 7: the precedence table. Return the operator and its power, or `None`
/// if this token isn't a binary operator.
///
/// `+` and `-` share one power. `*`, `/` and `%` share a higher one.
pub fn infix_op(kind: TokenKind) -> Option<(BinaryOp, u8)> {
    todo!("TODO 7: infix_op for {kind:?}")
}

impl Parser {
    /// `tokens` must end with `Eof`, which `lex` guarantees.
    pub fn new(tokens: Vec<Token>) -> Self {
        assert!(
            matches!(tokens.last(), Some(Token { kind: TokenKind::Eof, .. })),
            "tokens must end with Eof"
        );
        Self { tokens, index: 0 }
    }

    /// Provided: the next token, without consuming it.
    pub fn peek(&self) -> Token {
        self.tokens[self.index]
    }

    /// Provided: consumes and returns the next token. Stays put on `Eof`.
    pub fn advance(&mut self) -> Token {
        let token = self.peek();
        if token.kind != TokenKind::Eof {
            self.index += 1;
        }
        token
    }

    /// TODO 5: parse a whole number. Anything else is an "expected an
    /// expression" error at that token.
    ///
    /// TODO 9 (after TODO 8): also accept `(`, an expression, then `)`. The
    /// parentheses don't appear in the tree, since its shape already records
    /// the grouping. A missing `)` is an error at the token found instead.
    pub fn parse_primary(&mut self) -> Result<Expr, ChumaError> {
        todo!("TODO 5: parse_primary")
    }

    /// TODO 6: if the next token is `-`, consume it and return a `Negate`
    /// around another unary expression. Otherwise, parse a primary.
    ///
    /// Calling `parse_unary` again for the operand is what makes `--5` work.
    pub fn parse_unary(&mut self) -> Result<Expr, ChumaError> {
        todo!("TODO 6: parse_unary")
    }

    /// TODO 8: parse an expression, taking only operators whose power is at
    /// least `min_power`. The lesson has the algorithm in pseudocode.
    ///
    /// Operands come from `parse_unary`. Each `Binary` gets the position of its
    /// operator.
    pub fn parse_expr(&mut self, min_power: u8) -> Result<Expr, ChumaError> {
        todo!("TODO 8: parse_expr with min_power {min_power}")
    }
}
