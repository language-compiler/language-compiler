use crate::core::error::CompilerError;
use crate::core::result::CompilerResult;

use crate::lexer::token::Token;
use crate::lexer::token_kind::TokenKind;
use crate::parser::cursor::ParserCursor;
pub struct Parser {
    cursor: ParserCursor,
}
use crate::ast::{
    BinaryOperator, Block, Expression, Function, Literal, Program, Statement, UnaryOperator,
};

use crate::parser::precedence::Precedence;

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            cursor: ParserCursor::new(tokens),
        }
    }

    fn parse_statement(&mut self) -> CompilerResult<Statement> {
        match self.peek() {
            Some(token) => match token.kind {
                TokenKind::Let => self.parse_let_statement(),

                TokenKind::Return => self.parse_return_statement(),
                TokenKind::If => self.parse_if_statement(),

                TokenKind::While => self.parse_while_statement(),

                TokenKind::Break => {
                    self.advance();
                    Ok(Statement::Break)
                }

                TokenKind::Loop => self.parse_loop_statement(),

                TokenKind::Continue => {
                    self.advance();
                    Ok(Statement::Continue)
                }
                _ => {
                    if let Some(token) = self.peek() {
                        if token.kind == TokenKind::Identifier {
                            if let Some(next) = self.cursor.peek_next() {
                                if next.kind == TokenKind::Equal {
                                    return self.parse_assign_statement();
                                }
                            }
                        }
                    }

                    self.parse_expression_statement()
                }
            },

            None => Err(CompilerError::parser("Unexpected end of file")),
        }
    }

    fn parse_return_statement(&mut self) -> CompilerResult<Statement> {
        self.expect(TokenKind::Return)?;

        let value = self.parse_expression()?;

        Ok(Statement::Return(value))
    }

    fn parse_break_statement(&mut self) -> CompilerResult<Statement> {
        self.expect(TokenKind::Break)?;

        Ok(Statement::Break)
    }

    fn parse_continue_statement(&mut self) -> CompilerResult<Statement> {
        self.expect(TokenKind::Continue)?;

        Ok(Statement::Continue)
    }

    fn parse_loop_statement(&mut self) -> CompilerResult<Statement> {
        self.expect(TokenKind::Loop)?;

        let body = self.parse_block()?;

        Ok(Statement::Loop { body })
    }

    fn parse_while_statement(&mut self) -> CompilerResult<Statement> {
        self.expect(TokenKind::While)?;

        let condition = self.parse_expression()?;

        let body = self.parse_block()?;

        Ok(Statement::While { condition, body })
    }

    fn parse_assign_statement(&mut self) -> CompilerResult<Statement> {
        let name = self.expect(TokenKind::Identifier)?.lexeme;

        self.expect(TokenKind::Equal)?;

        let value = self.parse_expression()?;

        Ok(Statement::Assign { name, value })
    }

    fn parse_if_statement(&mut self) -> CompilerResult<Statement> {
        self.expect(TokenKind::If)?;

        let condition = self.parse_expression()?;

        let then_block = self.parse_block()?;

        let else_block = if self.matches(TokenKind::Else) {
            Some(self.parse_block()?)
        } else {
            None
        };

        Ok(Statement::If {
            condition,

            then_block,

            else_block,
        })
    }

    pub fn parse(&mut self) -> CompilerResult<Program> {
        self.parse_program()
    }

    fn parse_program(&mut self) -> CompilerResult<Program> {
        self.expect(TokenKind::Program)?;

        let name = self.expect(TokenKind::Identifier)?.lexeme;

        let mut functions = Vec::new();

        while !self.matches(TokenKind::EOF) {
            functions.push(self.parse_function()?);
        }

        Ok(Program { name, functions })
    }

    fn parse_function(&mut self) -> CompilerResult<Function> {
        self.expect(TokenKind::Function)?;

        let name = self.expect(TokenKind::Identifier)?.lexeme;
        self.expect(TokenKind::LeftParen)?;

        let mut parameters = Vec::new();

        if !self.matches(TokenKind::RightParen) {
            loop {
                let parameter = self.expect(TokenKind::Identifier)?.lexeme;

                if parameters.contains(&parameter) {
                    return Err(CompilerError::parser(format!(
                        "Duplicate parameter '{}'",
                        parameter
                    )));
                }

                parameters.push(parameter);

                if self.matches(TokenKind::RightParen) {
                    break;
                }

                self.expect(TokenKind::Comma)?;
            }
        }

        let body = self.parse_block()?;

        Ok(Function {
            name,
            parameters,
            body,
        })
    }

    fn peek(&self) -> Option<&Token> {
        self.cursor.peek()
    }

    fn advance(&mut self) -> Option<&Token> {
        self.cursor.advance()
    }

    fn expect(&mut self, kind: TokenKind) -> CompilerResult<Token> {
        let token = self
            .advance()
            .ok_or_else(|| CompilerError::parser("Unexpected end of file"))?
            .clone();

        if token.kind != kind {
            return Err(CompilerError::parser(format!(
                "Expected {:?}, found {:?}",
                kind, token.kind
            )));
        }

        Ok(token)
    }

    fn matches(&mut self, kind: TokenKind) -> bool {
        if let Some(token) = self.peek() {
            if token.kind == kind {
                self.advance();
                return true;
            }
        }

        false
    }

    fn parse_block(&mut self) -> CompilerResult<Block> {
        self.expect(TokenKind::LeftBrace)?;

        let mut statements = Vec::new();

        while !self.matches(TokenKind::RightBrace) {
            if self.matches(TokenKind::EOF) {
                return Err(CompilerError::parser("Unexpected end of block"));
            }

            // Placeholder until we implement statements
            statements.push(self.parse_statement()?);
        }

        Ok(Block { statements })
    }

    fn parse_expression(&mut self) -> CompilerResult<Expression> {
        self.parse_binary_expression(Precedence::Lowest)
    }

    fn parse_expression_statement(&mut self) -> CompilerResult<Statement> {
        let expr = self.parse_expression()?;

        Ok(Statement::Expression(expr))
    }

    fn parse_unary(&mut self) -> CompilerResult<Expression> {
        if self.matches(TokenKind::Minus) {
            let operand = self.parse_unary()?;

            return Ok(Expression::Unary {
                operator: UnaryOperator::Negate,
                operand: Box::new(operand),
            });
        }

        if self.matches(TokenKind::Bang) {
            let operand = self.parse_unary()?;

            return Ok(Expression::Unary {
                operator: UnaryOperator::Not,
                operand: Box::new(operand),
            });
        }

        self.parse_call_expression()
    }

    fn parse_call_expression(&mut self) -> CompilerResult<Expression> {
        let mut expr = self.parse_primary()?;

        while self.matches(TokenKind::LeftParen) {
            expr = self.finish_call(expr)?;
        }

        Ok(expr)
    }

    fn parse_let_statement(&mut self) -> CompilerResult<Statement> {
        self.expect(TokenKind::Let)?;

        let name = self.expect(TokenKind::Identifier)?.lexeme;

        self.expect(TokenKind::Equal)?;

        let value = self.parse_expression()?;

        Ok(Statement::Let { name, value })
    }

    fn parse_primary(&mut self) -> CompilerResult<Expression> {
        let token = self
            .advance()
            .ok_or_else(|| CompilerError::parser("Unexpected end of expression"))?
            .clone();

        match token.kind {
            TokenKind::Identifier => Ok(Expression::Identifier(token.lexeme)),

            TokenKind::Integer => Ok(Expression::Literal(Literal::Integer(
                token.lexeme.parse().unwrap(),
            ))),

            TokenKind::String => Ok(Expression::Literal(Literal::String(token.lexeme))),

            TokenKind::LeftParen => {
                let expression = self.parse_expression()?;

                self.expect(TokenKind::RightParen)?;

                Ok(expression)
            }

            TokenKind::True => Ok(Expression::Literal(Literal::Boolean(true))),

            TokenKind::False => Ok(Expression::Literal(Literal::Boolean(false))),
            _ => Err(CompilerError::parser(format!(
                "Unexpected token {:?}",
                token.kind
            ))),
        }
    }
    fn finish_call(&mut self, callee: Expression) -> CompilerResult<Expression> {
        let mut arguments = Vec::new();

        if !self.matches(TokenKind::RightParen) {
            loop {
                arguments.push(self.parse_expression()?);

                if self.matches(TokenKind::RightParen) {
                    break;
                }

                self.expect(TokenKind::Comma)?;
            }
        }

        Ok(Expression::Call {
            callee: Box::new(callee),
            arguments,
        })
    }

    fn current_precedence(&self) -> Precedence {
        match self.peek() {
            Some(token) => match token.kind {
                TokenKind::Or => Precedence::LogicalOr,

                TokenKind::And => Precedence::LogicalAnd,

                TokenKind::EqualEqual | TokenKind::BangEqual => Precedence::Equality,

                TokenKind::Less
                | TokenKind::LessEqual
                | TokenKind::Greater
                | TokenKind::GreaterEqual => Precedence::Comparison,

                TokenKind::Plus | TokenKind::Minus => Precedence::Addition,

                TokenKind::Star | TokenKind::Slash | TokenKind::Percent => {
                    Precedence::Multiplication
                }

                _ => Precedence::Lowest,
            },
            None => Precedence::Lowest,
        }
    }
    fn parse_binary_expression(&mut self, precedence: Precedence) -> CompilerResult<Expression> {
        let mut left = self.parse_unary()?;

        while self.current_precedence() > precedence {
            let operator = self.advance().unwrap().kind.clone();

            let right = self.parse_binary_expression(self.current_precedence())?;

            left = Expression::Binary {
                left: Box::new(left),

                operator: match operator {
                    TokenKind::Plus => BinaryOperator::Add,

                    TokenKind::Minus => BinaryOperator::Subtract,

                    TokenKind::Star => BinaryOperator::Multiply,

                    TokenKind::Slash => BinaryOperator::Divide,

                    TokenKind::EqualEqual => BinaryOperator::Equal,
                    TokenKind::BangEqual => BinaryOperator::NotEqual,

                    TokenKind::Less => BinaryOperator::Less,

                    TokenKind::LessEqual => BinaryOperator::LessEqual,

                    TokenKind::Greater => BinaryOperator::Greater,

                    TokenKind::GreaterEqual => BinaryOperator::GreaterEqual,

                    TokenKind::And => BinaryOperator::And,

                    TokenKind::Or => BinaryOperator::Or,

                    _ => unreachable!(),
                },

                right: Box::new(right),
            };
        }

        Ok(left)
    }
}
