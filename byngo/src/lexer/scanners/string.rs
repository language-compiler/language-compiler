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
            match ch {
                '"' => break,
                '\\' => {
                    cursor.advance();

                    let escaped = cursor.advance().ok_or_else(|| {
                        CompilerError::lexer("Unterminated escape sequence in string literal")
                    })?;

                    let decoded = match escaped {
                        'n' => '\n',
                        't' => '\t',
                        '"' => '"',
                        '\\' => '\\',
                        other => {
                            return Err(CompilerError::lexer(format!(
                                "Unknown escape sequence '\\{}'",
                                other
                            )));
                        }
                    };

                    value.push(decoded);
                }
                _ => {
                    value.push(cursor.advance().unwrap());
                }
            }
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

#[cfg(test)]
mod tests {
    use super::StringScanner;
    use crate::lexer::cursor::Cursor;
    use crate::source::location::Location;

    #[test]
    fn decodes_all_documented_escape_sequences() {
        let source = r#""line\nnext\ttab\"quote\\slash""#;
        let mut cursor = Cursor::new(source);

        let token = StringScanner::scan(&mut cursor).unwrap();

        assert_eq!(token.lexeme, "line\nnext\ttab\"quote\\slash");
        assert!(cursor.is_eof());
    }

    #[test]
    fn preserves_source_span_when_decoding_escapes() {
        let source = r#""a\nb""#;
        let mut cursor = Cursor::new(source);

        let token = StringScanner::scan(&mut cursor).unwrap();

        assert_eq!(token.lexeme, "a\nb");
        assert_eq!(token.span.start, Location::new(1, 1));
        assert_eq!(token.span.end, Location::new(1, source.chars().count() + 1));
    }

    #[test]
    fn rejects_unknown_escape_sequence() {
        let mut cursor = Cursor::new(r#""bad\q""#);

        let error = StringScanner::scan(&mut cursor).unwrap_err();

        assert!(error.to_string().contains("Unknown escape sequence"));
    }

    #[test]
    fn rejects_backslash_at_end_of_input() {
        let mut cursor = Cursor::new("\"unfinished\\");

        let error = StringScanner::scan(&mut cursor).unwrap_err();

        assert!(error.to_string().contains("Unterminated escape sequence"));
    }

    #[test]
    fn rejects_unterminated_string() {
        let mut cursor = Cursor::new("\"unfinished");

        let error = StringScanner::scan(&mut cursor).unwrap_err();

        assert!(error.to_string().contains("Unterminated string literal"));
    }
}
