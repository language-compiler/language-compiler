use crate::core::error::CompilerError;
use crate::core::result::CompilerResult;

use crate::lexer::token::Token;
use crate::lexer::token_kind::TokenKind;
use crate::parser::cursor::ParserCursor;
pub struct Parser {
    cursor: ParserCursor,
}
use crate::ast::{
    BinaryOperator, Block, Expression, Function, Literal, ParsedSource, Program, Statement,
    UnaryOperator,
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

    pub fn parse(&mut self) -> CompilerResult<ParsedSource> {
        self.parse_program()
    }

    fn parse_program(&mut self) -> CompilerResult<ParsedSource> {
        let (name, module_name) = if self.matches(TokenKind::Program) {
            let name = self.expect(TokenKind::Identifier)?.lexeme;
            (name, None)
        } else if self.matches(TokenKind::Module) {
            let name = self.parse_qualified_name()?;
            (name.clone(), Some(name))
        } else {
            return Err(CompilerError::parser(
                "Source must begin with a 'program' or 'module' declaration",
            ));
        };

        let mut imports = Vec::new();

        while self.matches(TokenKind::Import) {
            imports.push(self.parse_qualified_name()?);
        }

        let mut functions = Vec::new();

        while !self.matches(TokenKind::EOF) {
            if self
                .peek()
                .is_some_and(|token| token.kind == TokenKind::Import)
            {
                return Err(CompilerError::parser(
                    "Imports must appear immediately after the program or module declaration",
                ));
            }

            functions.push(self.parse_function()?);
        }

        Ok(ParsedSource {
            program: Program { name, functions },
            module_name,
            imports,
        })
    }

    fn parse_qualified_name(&mut self) -> CompilerResult<String> {
        let mut name = self.expect(TokenKind::Identifier)?.lexeme;

        while self.matches(TokenKind::Dot) {
            let part = self.expect(TokenKind::Identifier)?.lexeme;
            name.push('.');
            name.push_str(&part);
        }

        Ok(name)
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

        loop {
            if self.matches(TokenKind::Dot) {
                let member = self.expect(TokenKind::Identifier)?.lexeme;

                match &mut expr {
                    Expression::Identifier(name) => {
                        name.push('.');
                        name.push_str(&member);
                    }
                    _ => {
                        return Err(CompilerError::parser(
                            "Qualified access must start with an identifier",
                        ));
                    }
                }
            } else if self.matches(TokenKind::LeftParen) {
                expr = self.finish_call(expr)?;
            } else {
                break;
            }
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

            TokenKind::Integer => {
                let normalized = token.lexeme.replace('_', "");

                let parsed = if let Some(digits) = normalized
                    .strip_prefix("0x")
                    .or_else(|| normalized.strip_prefix("0X"))
                {
                    i64::from_str_radix(digits, 16)
                } else if let Some(digits) = normalized
                    .strip_prefix("0b")
                    .or_else(|| normalized.strip_prefix("0B"))
                {
                    i64::from_str_radix(digits, 2)
                } else if let Some(digits) = normalized
                    .strip_prefix("0o")
                    .or_else(|| normalized.strip_prefix("0O"))
                {
                    i64::from_str_radix(digits, 8)
                } else {
                    normalized.parse::<i64>()
                };

                let value = parsed.map_err(|_| {
                    CompilerError::parser(format!(
                        "Invalid or out-of-range integer literal '{}'",
                        token.lexeme
                    ))
                })?;

                Ok(Expression::Literal(Literal::Integer(value)))
            }

            TokenKind::Float => {
                let normalized = token.lexeme.replace('_', "");
                let value = normalized.parse::<f64>().map_err(|_| {
                    CompilerError::parser(format!(
                        "Invalid floating-point literal '{}'",
                        token.lexeme
                    ))
                })?;

                if !value.is_finite() {
                    return Err(CompilerError::parser(format!(
                        "Floating-point literal '{}' is out of range",
                        token.lexeme
                    )));
                }

                Ok(Expression::Literal(Literal::Float(value)))
            }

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
            let operator_precedence = self.current_precedence();
            let operator = self.advance().unwrap().kind.clone();

            let right = self.parse_binary_expression(operator_precedence)?;

            left = Expression::Binary {
                left: Box::new(left),

                operator: match operator {
                    TokenKind::Plus => BinaryOperator::Add,

                    TokenKind::Minus => BinaryOperator::Subtract,

                    TokenKind::Star => BinaryOperator::Multiply,

                    TokenKind::Slash => BinaryOperator::Divide,
                    TokenKind::Percent => BinaryOperator::Modulo,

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

#[cfg(test)]
mod float_literal_tests {
    use super::Parser;
    use crate::ast::{Expression, Literal, Statement, UnaryOperator};
    use crate::core::result::CompilerResult;
    use crate::lexer::lexer::Lexer;

    fn parse_value(source_expression: &str) -> CompilerResult<Expression> {
        let source = format!(
            "program Test function main() {{ let value = {} }}",
            source_expression
        );

        let mut lexer = Lexer::new(&source);
        let tokens = lexer.tokenize()?;
        let mut parser = Parser::new(tokens);
        let program = parser.parse()?;

        match &program.functions[0].body.statements[0] {
            Statement::Let { value, .. } => Ok(value.clone()),
            other => panic!("Expected let statement, found {:?}", other),
        }
    }

    #[test]
    fn parses_decimal_float_literal() {
        let expression = parse_value("3.14").unwrap();

        assert!(matches!(
            expression,
            Expression::Literal(Literal::Float(value)) if (value - 3.14).abs() < f64::EPSILON
        ));
    }

    #[test]
    fn parses_scientific_notation_float_literal() {
        let expression = parse_value("1.25e2").unwrap();

        assert!(matches!(
            expression,
            Expression::Literal(Literal::Float(value)) if (value - 125.0).abs() < f64::EPSILON
        ));
    }

    #[test]
    fn parses_underscore_separated_float_literal() {
        let expression = parse_value("1_2.3_4").unwrap();

        assert!(matches!(
            expression,
            Expression::Literal(Literal::Float(value)) if (value - 12.34).abs() < 1e-12
        ));
    }

    #[test]
    fn parses_negative_float_as_unary_negation() {
        let expression = parse_value("-3.14").unwrap();

        assert!(matches!(
            expression,
            Expression::Unary {
                operator: UnaryOperator::Negate,
                operand
            } if matches!(*operand, Expression::Literal(Literal::Float(value))
                if (value - 3.14).abs() < f64::EPSILON)
        ));
    }

    #[test]
    fn rejects_float_literal_out_of_finite_range() {
        assert!(parse_value("1e9999").is_err());
    }

    #[test]
    fn rejects_scientific_notation_without_exponent_digits() {
        assert!(parse_value("1e").is_err());
    }

    #[test]
    fn parses_hexadecimal_integer_literal() {
        let expression = parse_value("0xFF").unwrap();
        assert!(matches!(
            expression,
            Expression::Literal(Literal::Integer(255))
        ));
    }

    #[test]
    fn parses_binary_integer_literal() {
        let expression = parse_value("0b1010").unwrap();
        assert!(matches!(
            expression,
            Expression::Literal(Literal::Integer(10))
        ));
    }

    #[test]
    fn parses_octal_integer_literal() {
        let expression = parse_value("0o17").unwrap();
        assert!(matches!(
            expression,
            Expression::Literal(Literal::Integer(15))
        ));
    }

    #[test]
    fn parses_underscore_separated_radix_integer() {
        let expression = parse_value("0xF_F").unwrap();
        assert!(matches!(
            expression,
            Expression::Literal(Literal::Integer(255))
        ));
    }

    #[test]
    fn rejects_radix_integer_without_digits() {
        assert!(parse_value("0x").is_err());
    }

    #[test]
    fn parses_qualified_function_call() {
        let expression = parse_value("math.add(10, 20)").unwrap();

        match expression {
            Expression::Call { callee, arguments } => {
                assert!(matches!(
                    *callee,
                    Expression::Identifier(ref name) if name == "math.add"
                ));
                assert_eq!(arguments.len(), 2);
            }
            other => panic!("Expected function call, found {:?}", other),
        }
    }

    #[test]
    fn parses_nested_qualified_function_call() {
        let expression = parse_value("geometry.vector.normalize(10)").unwrap();

        match expression {
            Expression::Call { callee, arguments } => {
                assert!(matches!(
                    *callee,
                    Expression::Identifier(ref name)
                        if name == "geometry.vector.normalize"
                ));
                assert_eq!(arguments.len(), 1);
            }
            other => panic!("Expected function call, found {:?}", other),
        }
    }

    #[test]
    fn preserves_unqualified_function_call() {
        let expression = parse_value("add(10, 20)").unwrap();

        match expression {
            Expression::Call { callee, arguments } => {
                assert!(matches!(
                    *callee,
                    Expression::Identifier(ref name) if name == "add"
                ));
                assert_eq!(arguments.len(), 2);
            }
            other => panic!("Expected function call, found {:?}", other),
        }
    }
}

#[cfg(test)]
mod function_parameter_validation_tests {
    use super::Parser;
    use crate::lexer::lexer::Lexer;

    #[test]
    fn rejects_duplicate_parameter_names() {
        let source = "program Test function main(value, value) {}";
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().unwrap();
        let mut parser = Parser::new(tokens);

        assert!(parser.parse().is_err());
    }
}
