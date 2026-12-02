use crate::core::error::CompilerError;
use crate::core::result::CompilerResult;

use crate::lexer::cursor::Cursor;
use crate::lexer::token::Token;
use crate::lexer::token_kind::TokenKind;

use crate::source::span::Span;

pub struct NumberScanner;

impl NumberScanner {
    pub fn scan(cursor: &mut Cursor) -> CompilerResult<Token> {
        let start = cursor.location();

        let mut text = String::new();

        let mut kind = TokenKind::Integer;

        // ---------- radix prefixes ----------

        if cursor.peek() == Some('0') {
            text.push(cursor.advance().unwrap());

            match cursor.peek() {
                Some('x') | Some('X') => {
                    text.push(cursor.advance().unwrap());

                    while let Some(ch) = cursor.peek() {
                        if ch.is_ascii_hexdigit() || ch == '_' {
                            text.push(cursor.advance().unwrap());
                        } else {
                            break;
                        }
                    }

                    return Ok(Token::new(
                        TokenKind::Integer,
                        text,
                        Span::new(start, cursor.location()),
                    ));
                }

                Some('b') | Some('B') => {
                    text.push(cursor.advance().unwrap());

                    while let Some(ch) = cursor.peek() {
                        if matches!(ch, '0' | '1' | '_') {
                            text.push(cursor.advance().unwrap());
                        } else {
                            break;
                        }
                    }

                    return Ok(Token::new(
                        TokenKind::Integer,
                        text,
                        Span::new(start, cursor.location()),
                    ));
                }

                Some('o') | Some('O') => {
                    text.push(cursor.advance().unwrap());

                    while let Some(ch) = cursor.peek() {
                        if ('0'..='7').contains(&ch) || ch == '_' {
                            text.push(cursor.advance().unwrap());
                        } else {
                            break;
                        }
                    }

                    return Ok(Token::new(
                        TokenKind::Integer,
                        text,
                        Span::new(start, cursor.location()),
                    ));
                }

                _ => {}
            }
        }

        // ---------- decimal ----------

        while let Some(ch) = cursor.peek() {
            if ch.is_ascii_digit() || ch == '_' {
                text.push(cursor.advance().unwrap());
            } else {
                break;
            }
        }

        // ---------- float ----------

        if cursor.peek() == Some('.') {
            if cursor
                .peek_next()
                .map(|c| c.is_ascii_digit())
                .unwrap_or(false)
            {
                kind = TokenKind::Float;

                text.push(cursor.advance().unwrap());

                while let Some(ch) = cursor.peek() {
                    if ch.is_ascii_digit() || ch == '_' {
                        text.push(cursor.advance().unwrap());
                    } else {
                        break;
                    }
                }
            }
        }

        // ---------- exponent ----------

        if matches!(cursor.peek(), Some('e') | Some('E')) {
            kind = TokenKind::Float;

            text.push(cursor.advance().unwrap());

            if matches!(cursor.peek(), Some('+') | Some('-')) {
                text.push(cursor.advance().unwrap());
            }

            let mut digits = 0;

            while let Some(ch) = cursor.peek() {
                if ch.is_ascii_digit() {
                    digits += 1;
                    text.push(cursor.advance().unwrap());
                } else {
                    break;
                }
            }

            if digits == 0 {
                return Err(CompilerError::lexer("invalid scientific notation"));
            }
        }

        Ok(Token::new(kind, text, Span::new(start, cursor.location())))
    }
}
