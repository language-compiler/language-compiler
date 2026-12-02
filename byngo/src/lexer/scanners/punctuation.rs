use crate::core::error::CompilerError;
use crate::core::result::CompilerResult;
use crate::lexer::cursor::Cursor;
use crate::lexer::token::Token;
use crate::lexer::token_kind::TokenKind;
use crate::source::span::Span;

pub struct PunctuationScanner;

impl PunctuationScanner {
    pub fn can_scan(ch: char) -> bool {
        matches!(ch, ',' | ':' | ';' | '.')
    }

    pub fn scan(cursor: &mut Cursor) -> CompilerResult<Token> {
        let start = cursor.location();
        let ch = cursor.advance().unwrap();

        let kind = match ch {
            ',' => TokenKind::Comma,
            ':' => TokenKind::Colon,
            ';' => TokenKind::Semicolon,
            '.' => {
                if cursor.peek() == Some('.') {
                    cursor.advance();

                    if cursor.peek() == Some('.') {
                        cursor.advance();
                        TokenKind::DotDotDot
                    } else {
                        TokenKind::DotDot
                    }
                } else {
                    TokenKind::Dot
                }
            }
            _ => {
                return Err(CompilerError::lexer(format!(
                    "unknown punctuation '{}'",
                    ch
                )));
            }
        };

        let end = cursor.location();
        let lexeme = match kind {
            TokenKind::Dot => ".".to_string(),
            TokenKind::DotDot => "..".to_string(),
            TokenKind::DotDotDot => "...".to_string(),
            _ => ch.to_string(),
        };

        Ok(Token::new(kind, lexeme, Span::new(start, end)))
    }
}
