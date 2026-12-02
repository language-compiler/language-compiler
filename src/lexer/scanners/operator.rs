use crate::core::error::CompilerError;
use crate::core::result::CompilerResult;

use crate::lexer::cursor::Cursor;
use crate::lexer::token::Token;
use crate::lexer::token_kind::TokenKind;

use crate::source::span::Span;

pub struct OperatorScanner;

impl OperatorScanner {
    pub fn can_scan(ch: char) -> bool {
        matches!(
            ch,
            '+' | '-' | '*' | '/' | '%' | '=' | '!' | '<' | '>' | '&' | '|' | '.'
        )
    }

    pub fn scan(cursor: &mut Cursor) -> CompilerResult<Token> {
        let start = cursor.location();

        let ch = cursor.advance().unwrap();

        let (kind, lexeme) = match ch {
            '+' => {
                if cursor.peek() == Some('=') {
                    cursor.advance();
                    (TokenKind::PlusEqual, "+=".to_string())
                } else {
                    (TokenKind::Plus, "+".to_string())
                }
            }

            '-' => {
                if cursor.peek() == Some('>') {
                    cursor.advance();
                    (TokenKind::Arrow, "->".to_string())
                } else if cursor.peek() == Some('=') {
                    cursor.advance();
                    (TokenKind::MinusEqual, "-=".to_string())
                } else {
                    (TokenKind::Minus, "-".to_string())
                }
            }

            '*' => {
                if cursor.peek() == Some('=') {
                    cursor.advance();
                    (TokenKind::StarEqual, "*=".to_string())
                } else {
                    (TokenKind::Star, "*".to_string())
                }
            }

            '/' => {
                if cursor.peek() == Some('=') {
                    cursor.advance();
                    (TokenKind::SlashEqual, "/=".to_string())
                } else {
                    (TokenKind::Slash, "/".to_string())
                }
            }

            '%' => (TokenKind::Percent, "%".to_string()),

            '=' => {
                if cursor.peek() == Some('=') {
                    cursor.advance();
                    (TokenKind::EqualEqual, "==".to_string())
                } else if cursor.peek() == Some('>') {
                    cursor.advance();
                    (TokenKind::FatArrow, "=>".to_string())
                } else {
                    (TokenKind::Equal, "=".to_string())
                }
            }

            '!' => {
                if cursor.peek() == Some('=') {
                    cursor.advance();
                    (TokenKind::BangEqual, "!=".to_string())
                } else {
                    (TokenKind::Bang, "!".to_string())
                }
            }

            '<' => {
                if cursor.peek() == Some('=') {
                    cursor.advance();
                    (TokenKind::LessEqual, "<=".to_string())
                } else {
                    (TokenKind::Less, "<".to_string())
                }
            }

            '>' => {
                if cursor.peek() == Some('=') {
                    cursor.advance();
                    (TokenKind::GreaterEqual, ">=".to_string())
                } else {
                    (TokenKind::Greater, ">".to_string())
                }
            }

            '&' => {
                if cursor.peek() == Some('&') {
                    cursor.advance();
                    (TokenKind::And, "&&".to_string())
                } else {
                    return Err(CompilerError::lexer("unexpected '&'"));
                }
            }

            '|' => {
                if cursor.peek() == Some('|') {
                    cursor.advance();
                    (TokenKind::Or, "||".to_string())
                } else {
                    return Err(CompilerError::lexer("unexpected '|'"));
                }
            }

            '.' => {
                if cursor.peek() == Some('.') {
                    cursor.advance();

                    if cursor.peek() == Some('.') {
                        cursor.advance();
                        (TokenKind::DotDotDot, "...".to_string())
                    } else {
                        (TokenKind::DotDot, "..".to_string())
                    }
                } else {
                    (TokenKind::Dot, ".".to_string())
                }
            }

            _ => {
                return Err(CompilerError::lexer(format!("unknown operator '{}'", ch)));
            }
        };

        Ok(Token::new(
            kind,
            lexeme,
            Span::new(start, cursor.location()),
        ))
    }
}
