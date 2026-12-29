// SPDX-FileCopyrightText: 2026 Kelyn <kelyn.njeri@gmail.com>
//
// SPDX-License-Identifier: Apache-2.0

use chuma::error::Pos;
use chuma::lexer::{Lexer, lex};
use chuma::token::TokenKind::{self, *};

fn at(line: usize, col: usize) -> Pos {
    Pos { line, col }
}

fn kinds(source: &str) -> Vec<TokenKind> {
    lex(source).unwrap().into_iter().map(|t| t.kind).collect()
}

#[test]
fn todo_01_peek_does_not_consume() {
    let lexer = Lexer::new("ab");
    assert_eq!(lexer.peek(), Some('a'));
    assert_eq!(lexer.peek(), Some('a'));
    assert_eq!(lexer.pos(), at(1, 1));
}

#[test]
fn todo_01_advance_tracks_position() {
    let mut lexer = Lexer::new("a\nb");
    assert_eq!(lexer.advance(), Some('a'));
    assert_eq!(lexer.pos(), at(1, 2));
    assert_eq!(lexer.advance(), Some('\n'));
    assert_eq!(lexer.pos(), at(2, 1));
    assert_eq!(lexer.advance(), Some('b'));
    assert_eq!(lexer.advance(), None);
    assert_eq!(lexer.advance(), None);
    assert_eq!(lexer.pos(), at(2, 2));
    assert_eq!(lexer.peek(), None);
}

#[test]
fn todo_02_skips_spaces_and_comments() {
    let mut lexer = Lexer::new("  \t// one\r\n // two\n  7");
    lexer.skip_trivia();
    assert_eq!(lexer.peek(), Some('7'));
    assert_eq!(lexer.pos(), at(3, 3));
}

#[test]
fn todo_02_leaves_division_alone() {
    let mut lexer = Lexer::new(" / 2");
    lexer.skip_trivia();
    assert_eq!(lexer.peek(), Some('/'));
}

#[test]
fn todo_02_comment_can_end_the_file() {
    let mut lexer = Lexer::new("// the end");
    lexer.skip_trivia();
    assert_eq!(lexer.peek(), None);
}

#[test]
fn todo_03_reads_a_number_and_stops() {
    let mut lexer = Lexer::new("123+4");
    let token = lexer.number().unwrap();
    assert_eq!(token.kind, Int(123));
    assert_eq!(token.pos, at(1, 1));
    assert_eq!(lexer.peek(), Some('+'));
}

#[test]
fn todo_03_largest_number_fits() {
    let token = Lexer::new("9223372036854775807").number().unwrap();
    assert_eq!(token.kind, Int(i64::MAX));
}

#[test]
fn todo_03_too_large_is_an_error_not_a_crash() {
    let error = Lexer::new("9223372036854775808").number().unwrap_err();
    assert_eq!(error.pos, at(1, 1));
}

#[test]
fn todo_04_reads_every_symbol() {
    assert_eq!(
        kinds("+ - * / % ( )"),
        [Plus, Minus, Star, Slash, Percent, LParen, RParen, Eof]
    );
}

#[test]
fn todo_04_spaces_are_optional() {
    assert_eq!(kinds("1+(23*4)"), [Int(1), Plus, LParen, Int(23), Star, Int(4), RParen, Eof]);
}

#[test]
fn todo_04_empty_source_is_just_eof() {
    assert_eq!(kinds(""), [Eof]);
    assert_eq!(kinds("  // nothing"), [Eof]);
}

#[test]
fn todo_04_tokens_know_where_they_are() {
    let positions: Vec<Pos> = lex("1 +\n  22").unwrap().into_iter().map(|t| t.pos).collect();
    assert_eq!(positions, [at(1, 1), at(1, 3), at(2, 3), at(2, 5)]);
}

#[test]
fn todo_04_unknown_character_is_an_error() {
    let error = lex("1 é 2").unwrap_err();
    assert_eq!(error.pos, at(1, 3));
    assert!(error.message.contains('é'), "message was: {}", error.message);
}
