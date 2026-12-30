// SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>
//
// SPDX-License-Identifier: Apache-2.0

//! source text -> lexer -> tokens -> parser -> syntax tree -> interpreter

pub mod ast;
pub mod checker;
pub mod codegen;
pub mod error;
pub mod interp;
pub mod lexer;
pub mod packages;
pub mod parser;
pub mod token;

use error::ChumaError;

/// Runs all three stages on one expression.
pub fn run(source: &str) -> Result<i64, ChumaError> {
    let tokens = lexer::lex(source)?;
    let tree = parser::parse(tokens)?;
    interp::eval(&tree)
}
