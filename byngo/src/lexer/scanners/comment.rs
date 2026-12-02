use crate::core::error::CompilerError;
use crate::core::result::CompilerResult;

use crate::lexer::cursor::Cursor;
use crate::lexer::token::Token;
use crate::lexer::token_kind::TokenKind;

use crate::source::span::Span;

pub struct CommentScanner;

impl CommentScanner {
    /// Scan a single-line comment beginning with "//".
    pub fn scan(cursor: &mut Cursor) -> CompilerResult<Token> {
        let start = cursor.location();

        // Consume the two slashes.
        cursor.advance();
        cursor.advance();

        let mut text = String::new();

        while let Some(ch) = cursor.peek() {
            if ch == '\n' {
                break;
            }

            text.push(cursor.advance().unwrap());
        }

        let end = cursor.location();

        Ok(Token::new(TokenKind::Comment, text, Span::new(start, end)))
    }

    /// Scan a block comment beginning with "/*".
    pub fn scan_block(cursor: &mut Cursor) -> CompilerResult<Token> {
        let start = cursor.location();

        cursor.advance();
        cursor.advance();

        let mut text = String::new();

        loop {
            match cursor.peek() {
                None => {
                    return Err(CompilerError::lexer("Unterminated block comment"));
                }

                Some('*') if cursor.peek_next() == Some('/') => {
                    cursor.advance();
                    cursor.advance();
                    break;
                }

                Some(_) => {
                    text.push(cursor.advance().unwrap());
                }
            }
        }

        let end = cursor.location();

        Ok(Token::new(TokenKind::Comment, text, Span::new(start, end)))
    }
}
