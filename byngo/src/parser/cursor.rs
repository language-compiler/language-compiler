use crate::lexer::token::Token;

pub struct ParserCursor {
    tokens: Vec<Token>,
    position: usize,
}

impl ParserCursor {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    pub fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    pub fn peek_next(&self) -> Option<&Token> {
        self.tokens.get(self.position + 1)
    }

    pub fn advance(&mut self) -> Option<&Token> {
        if self.position >= self.tokens.len() {
            return None;
        }

        self.position += 1;
        self.tokens.get(self.position - 1)
    }

    pub fn is_eof(&self) -> bool {
        self.position >= self.tokens.len()
    }

    pub fn position(&self) -> usize {
        self.position
    }
}
