use crate::core::error::CompilerError;
use crate::core::result::CompilerResult;

use crate::lexer::cursor::Cursor;
use crate::lexer::token::Token;
use crate::lexer::token_kind::TokenKind;

use crate::source::span::Span;

pub struct StringScanner;

impl StringScanner {
    pub fn can_scan(ch: char) -> bool {
        ch == '"'
    }

    pub fn scan(cursor: &mut Cursor) -> CompilerResult<Token> {
        let start = cursor.location();

        cursor.advance();

        let mut value = String::new();

        while let Some(ch) = cursor.peek() {
            if ch == '"' {
                break;
            }

            value.push(cursor.advance().unwrap());
        }

        if cursor.peek().is_none() {
            return Err(CompilerError::lexer("Unterminated string literal"));
        }

        cursor.advance();

        Ok(Token::new(
            TokenKind::String,
            value,
            Span::new(start, cursor.location()),
        ))
    }
}
