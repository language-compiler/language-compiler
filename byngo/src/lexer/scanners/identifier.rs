use crate::core::result::CompilerResult;

use crate::lexer::cursor::Cursor;
use crate::lexer::token::Token;
use crate::lexer::token_kind::TokenKind;

use crate::source::span::Span;

pub struct IdentifierScanner;

impl IdentifierScanner {
    pub fn scan(cursor: &mut Cursor) -> CompilerResult<Token> {
        let start = cursor.location();

        let mut lexeme = String::new();

        while let Some(ch) = cursor.peek() {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                lexeme.push(cursor.advance().unwrap());
            } else {
                break;
            }
        }

        let end = cursor.location();

        Ok(Token::new(
            Self::keyword(&lexeme),
            lexeme,
            Span::new(start, end),
        ))
    }

    fn keyword(text: &str) -> TokenKind {
        match text {
            //=====================================
            // Program Structure
            //=====================================
            "program" => TokenKind::Program,
            "module" => TokenKind::Module,
            "function" => TokenKind::Function,
            "import" => TokenKind::Import,

            //=====================================
            // Variables
            //=====================================
            "let" => TokenKind::Let,
            "constant" => TokenKind::Constant,

            //=====================================
            // Visibility
            //=====================================
            "public" => TokenKind::Public,
            "private" => TokenKind::Private,

            //=====================================
            // Control Flow
            //=====================================
            "return" => TokenKind::Return,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "for" => TokenKind::For,
            "loop" => TokenKind::Loop,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "match" => TokenKind::Match,

            //=====================================
            // Types
            //=====================================
            "struct" => TokenKind::Struct,
            "enum" => TokenKind::Enum,
            "interface" => TokenKind::Interface,

            //=====================================
            // Async
            //=====================================
            "async" => TokenKind::Async,
            "await" => TokenKind::Await,

            //=====================================
            // Literals
            //=====================================
            "true" => TokenKind::True,
            "false" => TokenKind::False,

            _ => TokenKind::Identifier,
        }
    }
}
