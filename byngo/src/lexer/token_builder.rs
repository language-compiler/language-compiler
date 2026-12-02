use crate::lexer::token::Token;
use crate::lexer::token_kind::TokenKind;
use crate::source::location::Location;
use crate::source::span::Span;

pub struct TokenBuilder;

impl TokenBuilder {
    pub fn new() -> Self {
        Self
    }

    pub fn build(
        &self,
        kind: TokenKind,
        lexeme: impl Into<String>,
        start: Location,
        end: Location,
    ) -> Token {
        Token::new(kind, lexeme.into(), Span::new(start, end))
    }
}
