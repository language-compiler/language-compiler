use crate::core::error::CompilerError;
use crate::core::result::CompilerResult;
use crate::lexer::cursor::Cursor;
use crate::lexer::scanners::delimiter::DelimiterScanner;
use crate::lexer::token::Token;
use crate::lexer::token_builder::TokenBuilder;
use crate::lexer::token_kind::TokenKind;

use crate::lexer::scanners::comment::CommentScanner;
use crate::lexer::scanners::{
    identifier::IdentifierScanner, number::NumberScanner, operator::OperatorScanner,
    punctuation::PunctuationScanner, string::StringScanner,
};

use crate::source::span::Span;

pub struct Lexer {
    cursor: Cursor,
    builder: TokenBuilder,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            cursor: Cursor::new(source),
            builder: TokenBuilder::new(),
        }
    }

    pub fn tokenize(&mut self) -> CompilerResult<Vec<Token>> {
        let mut tokens = Vec::new();

        while !self.cursor.is_eof() {
            self.skip_whitespace();

            if self.cursor.is_eof() {
                break;
            }
            let ch = self.cursor.peek().unwrap();

            if ch == '/' && self.cursor.peek_next() == Some('/') {
                CommentScanner::scan(&mut self.cursor)?;
                continue;
            }

            if ch == '/' && self.cursor.peek_next() == Some('*') {
                CommentScanner::scan_block(&mut self.cursor)?;
                continue;
            }

            if StringScanner::can_scan(ch) {
                tokens.push(StringScanner::scan(&mut self.cursor)?);
                continue;
            }

            if ch.is_ascii_alphabetic() || ch == '_' {
                tokens.push(IdentifierScanner::scan(&mut self.cursor)?);
                continue;
            }

            if DelimiterScanner::can_scan(ch) {
                tokens.push(DelimiterScanner::scan(&mut self.cursor)?);
                continue;
            }

            if PunctuationScanner::can_scan(ch) {
                tokens.push(PunctuationScanner::scan(&mut self.cursor)?);
                continue;
            }

            if OperatorScanner::can_scan(ch) {
                tokens.push(OperatorScanner::scan(&mut self.cursor)?);
                continue;
            }

            if ch.is_ascii_digit() {
                tokens.push(NumberScanner::scan(&mut self.cursor)?);
                continue;
            }

            return Err(CompilerError::lexer(format!(
                "No scanner registered for '{}'",
                ch
            )));
        }

        let loc = self.cursor.location();

        tokens.push(self.builder.build(TokenKind::EOF, "", loc, loc));

        Ok(tokens)
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.cursor.peek() {
            if ch.is_whitespace() {
                self.cursor.advance();
            } else {
                break;
            }
        }
    }
}
