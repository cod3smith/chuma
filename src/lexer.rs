// SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>
//
// SPDX-License-Identifier: Apache-2.0

//! Part A: text to tokens.

use crate::error::{Pos, ChumaError};
use crate::token::{Token, TokenKind};

pub struct Lexer {
    chars: Vec<char>,
    /// Index into `chars` of the next unread character.
    index: usize,
    /// Position of the next unread character.
    pos: Pos,
}

/// Provided: turns the whole source into tokens, ending with `Eof`.
pub fn lex(source: &str) -> Result<Vec<Token>, ChumaError> {
    let mut lexer = Lexer::new(source);
    let mut tokens = Vec::new();
    loop {
        let token = lexer.next_token()?;
        tokens.push(token);
        if token.kind == TokenKind::Eof {
            return Ok(tokens);
        }
    }
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            chars: source.chars().collect(),
            index: 0,
            pos: Pos { line: 1, col: 1 },
        }
    }

    pub fn pos(&self) -> Pos {
        self.pos
    }

    /// TODO 1a: return the next character without consuming it, or `None` at
    /// the end.
    ///
    /// Hint: `Vec::get` returns an `Option`, so it can't panic at the end.
    pub fn peek(&self) -> Option<char> {
        todo!("TODO 1a: peek")
    }

    /// TODO 1b: consume and return the next character, or `None` at the end.
    ///
    /// Keep `pos` correct: after `'\n'` the line goes up by one and the column
    /// returns to 1. After anything else the column goes up by one. At the end
    /// of the text, nothing moves.
    pub fn advance(&mut self) -> Option<char> {
        todo!("TODO 1b: advance")
    }

    /// TODO 2: consume whitespace and `//` comments until something that
    /// matters, or the end.
    ///
    /// A single `/` is division, so leave it alone. You'll need to see two
    /// characters ahead: consider a small `peek_second` helper.
    pub fn skip_trivia(&mut self) {
        todo!("TODO 2: skip_trivia")
    }

    /// TODO 3: read a whole number. Only called when `peek` is a digit 0-9.
    ///
    /// The token's position is its first digit, so save `pos` before you
    /// advance. If the number doesn't fit in an `i64`, return an error at that
    /// position.
    ///
    /// Hint: collect digits into a `String`, then `parse::<i64>()`.
    pub fn number(&mut self) -> Result<Token, ChumaError> {
        todo!("TODO 3: number")
    }

    /// TODO 4: skip trivia, then return the next token.
    ///
    /// Handle the end of the text (`Eof`), digits (use `number`), and
    /// `+ - * / % ( )`. Any other character is an error at its position, and
    /// the message should include the character.
    pub fn next_token(&mut self) -> Result<Token, ChumaError> {
        todo!("TODO 4: next_token")
    }
}
