use crate::ast::*;
use crate::core::error::CompilerError;
use crate::core::result::CompilerResult;
use std::collections::HashMap;

use super::prelude::install_prelude;
use super::{
    resolver::Resolver,
    scope::{Scope, ScopeRef},
    symbol::SymbolKind,
    type_system::Type,
};

#[derive(Debug)]
pub struct SemanticAnalyzer {
    global: ScopeRef,
    resolver: Resolver,
    function_arities: HashMap<String, usize>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        let global = Scope::new();
        let mut resolver = Resolver::new(global.clone());

        install_prelude(&mut resolver).expect("Failed to install prelude");

        Self {
            global,
            resolver,
            function_arities: HashMap::new(),
        }
    }

    pub fn analyze(&mut self, program: &Program) -> CompilerResult<()> {
        self.function_arities.clear();

        for function in &program.functions {
            self.resolver
                .define_function(function.name.clone())
                .map_err(CompilerError::semantic)?;

            self.function_arities
                .insert(function.name.clone(), function.parameters.len());
        }

        self.visit_program(program)?;
        Ok(())
    }

    fn visit_program(&mut self, program: &Program) -> CompilerResult<()> {
        for function in &program.functions {
            self.visit_function(function)?;
        }
        Ok(())
    }

    fn visit_function(&mut self, function: &Function) -> CompilerResult<()> {
        self.resolver.enter_scope();

        let result = (|| {
            for parameter in &function.parameters {
                self.resolver
                    .define_parameter(parameter.clone())
                    .map_err(CompilerError::semantic)?;
            }

            self.visit_block(&function.body)
        })();

        self.resolver.leave_scope();
        result
    }

    // Visits a block in the current scope. The function body uses this
    // directly so parameters and function-level declarations share a scope.
    fn visit_block(&mut self, block: &Block) -> CompilerResult<()> {
        for statement in &block.statements {
            self.visit_statement(statement)?;
        }
        Ok(())
    }

    // Nested control-flow blocks receive their own lexical scope.
    // Always restore the parent scope, including when analysis fails.
    fn visit_nested_block(&mut self, block: &Block) -> CompilerResult<()> {
        self.resolver.enter_scope();
        let result = self.visit_block(block);
        self.resolver.leave_scope();
        result
    }

    /// Visits an expression and returns its inferred type.
    fn visit_expression(&mut self, expression: &Expression) -> CompilerResult<Type> {
        match expression {
            Expression::Literal(literal) => Ok(match literal {
                Literal::Integer(_) => Type::Integer,
                Literal::Float(_) => Type::Float,
                Literal::String(_) => Type::String,
                Literal::Boolean(_) => Type::Boolean,
            }),

            Expression::Identifier(name) => {
                let symbol = self.resolver.resolve(name).ok_or_else(|| {
                    CompilerError::semantic(format!("Undefined symbol '{}'", name))
                })?;

                Ok(symbol.ty)
            }

            Expression::Binary {
                left,
                operator,
                right,
            } => {
                let left_type = self.visit_expression(left)?;
                let right_type = self.visit_expression(right)?;

                // Unknown operands defer checking until function inference.
                if left_type.is_unknown() || right_type.is_unknown() {
                    return Ok(Type::Unknown);
                }

                let result = match operator {
                    BinaryOperator::Add => match (&left_type, &right_type) {
                        (Type::Integer, Type::Integer) => Type::Integer,
                        (Type::Float, Type::Float) => Type::Float,
                        (Type::String, Type::String) => Type::String,
                        _ => {
                            return Err(CompilerError::semantic(format!(
                                "Operator '+' cannot be applied to {} and {}",
                                left_type, right_type
                            )));
                        }
                    },

                    BinaryOperator::Subtract
                    | BinaryOperator::Multiply
                    | BinaryOperator::Divide
                    | BinaryOperator::Modulo => match (&left_type, &right_type) {
                        (Type::Integer, Type::Integer) => Type::Integer,
                        (Type::Float, Type::Float) => Type::Float,
                        _ => {
                            return Err(CompilerError::semantic(format!(
                                "Arithmetic operator requires matching Integer or Float operands, received {} and {}",
                                left_type, right_type
                            )));
                        }
                    },

                    BinaryOperator::Less
                    | BinaryOperator::LessEqual
                    | BinaryOperator::Greater
                    | BinaryOperator::GreaterEqual => {
                        let matching_numeric_types = matches!(
                            (&left_type, &right_type),
                            (Type::Integer, Type::Integer) | (Type::Float, Type::Float)
                        );

                        if !matching_numeric_types {
                            return Err(CompilerError::semantic(format!(
                                "Comparison operator requires matching Integer or Float operands, received {} and {}",
                                left_type, right_type
                            )));
                        }
                        Type::Boolean
                    }

                    BinaryOperator::Equal | BinaryOperator::NotEqual => {
                        if left_type != right_type {
                            return Err(CompilerError::semantic(format!(
                                "Equality operator cannot compare {} with {}",
                                left_type, right_type
                            )));
                        }
                        Type::Boolean
                    }

                    BinaryOperator::And | BinaryOperator::Or => {
                        if left_type != Type::Boolean || right_type != Type::Boolean {
                            return Err(CompilerError::semantic(format!(
                                "Logical operator requires Boolean operands, received {} and {}",
                                left_type, right_type
                            )));
                        }
                        Type::Boolean
                    }
                };

                Ok(result)
            }

            Expression::Unary { operator, operand } => {
                let operand_type = self.visit_expression(operand)?;

                if operand_type.is_unknown() {
                    return Ok(Type::Unknown);
                }

                match operator {
                    UnaryOperator::Negate => match operand_type {
                        Type::Integer => Ok(Type::Integer),
                        Type::Float => Ok(Type::Float),
                        other => Err(CompilerError::semantic(format!(
                            "Unary '-' requires an Integer or Float operand, received {}",
                            other
                        ))),
                    },

                    UnaryOperator::Not => {
                        if operand_type != Type::Boolean {
                            return Err(CompilerError::semantic(format!(
                                "Logical '!' requires a Boolean operand, received {}",
                                operand_type
                            )));
                        }
                        Ok(Type::Boolean)
                    }
                }
            }

            Expression::Call { callee, arguments } => {
                let name = match &**callee {
                    Expression::Identifier(name) => name,
                    _ => {
                        return Err(CompilerError::semantic(
                            "Only direct identifier function calls are supported",
                        ));
                    }
                };

                let symbol = self.resolver.resolve(name).ok_or_else(|| {
                    CompilerError::semantic(format!("Call to undefined function '{}'", name))
                })?;

                let is_builtin = matches!(&symbol.kind, SymbolKind::Builtin);

                match symbol.kind {
                    SymbolKind::Function => {
                        let expected = self.function_arities.get(name).copied().unwrap_or(0);

                        if arguments.len() != expected {
                            return Err(CompilerError::semantic(format!(
                                "Function '{}' expects {} argument(s), but received {}",
                                name,
                                expected,
                                arguments.len()
                            )));
                        }
                    }
                    SymbolKind::Builtin => {}
                    _ => {
                        return Err(CompilerError::semantic(format!(
                            "'{}' is not callable",
                            name
                        )));
                    }
                }

                if is_builtin && name == "input" {
                    if !arguments.is_empty() {
                        return Err(CompilerError::semantic(format!(
                            "Builtin 'input' expects no arguments, but received {}",
                            arguments.len()
                        )));
                    }

                    return Ok(Type::String);
                }

                if is_builtin && name == "panic" {
                    if arguments.len() != 1 {
                        return Err(CompilerError::semantic(format!(
                            "Builtin 'panic' expects exactly one argument, but received {}",
                            arguments.len()
                        )));
                    }

                    let argument_type = self.visit_expression(&arguments[0])?;
                    if !argument_type.is_unknown() && argument_type != Type::String {
                        return Err(CompilerError::semantic(format!(
                            "Builtin 'panic' expects String, but received {}",
                            argument_type
                        )));
                    }

                    return Ok(Type::Unknown);
                }

                if is_builtin && name == "typeof" {
                    if arguments.len() != 1 {
                        return Err(CompilerError::semantic(format!(
                            "Builtin 'typeof' expects exactly one argument, but received {}",
                            arguments.len()
                        )));
                    }

                    self.visit_expression(&arguments[0])?;
                    return Ok(Type::String);
                }

                if is_builtin && name == "len" {
                    if arguments.len() != 1 {
                        return Err(CompilerError::semantic(format!(
                            "Builtin 'len' expects exactly one argument, but received {}",
                            arguments.len()
                        )));
                    }

                    let argument_type = self.visit_expression(&arguments[0])?;

                    if argument_type.is_unknown() {
                        return Ok(Type::Unknown);
                    }

                    if argument_type != Type::String {
                        return Err(CompilerError::semantic(format!(
                            "Builtin 'len' expects String, but received {}",
                            argument_type
                        )));
                    }

                    return Ok(Type::Integer);
                }

                if is_builtin && (name == "to_float" || name == "to_integer") {
                    if arguments.len() != 1 {
                        return Err(CompilerError::semantic(format!(
                            "Builtin '{}' expects exactly one argument, but received {}",
                            name,
                            arguments.len()
                        )));
                    }

                    let argument_type = self.visit_expression(&arguments[0])?;

                    let (expected, result) = if name == "to_float" {
                        (Type::Integer, Type::Float)
                    } else {
                        (Type::Float, Type::Integer)
                    };

                    if argument_type.is_unknown() {
                        return Ok(Type::Unknown);
                    }

                    if argument_type != expected {
                        return Err(CompilerError::semantic(format!(
                            "Builtin '{}' expects {}, but received {}",
                            name, expected, argument_type
                        )));
                    }

                    return Ok(result);
                }

                for argument in arguments {
                    self.visit_expression(argument)?;
                }

                // Other function and builtin return signatures remain generic.
                Ok(Type::Unknown)
            }
        }
    }

    fn visit_statement(&mut self, statement: &Statement) -> CompilerResult<()> {
        match statement {
            Statement::Let { name, value } => {
                self.resolver
                    .define_variable(name.clone())
                    .map_err(CompilerError::semantic)?;

                let inferred_type = self.visit_expression(value)?;

                if !inferred_type.is_unknown() {
                    self.resolver
                        .set_type(name, inferred_type)
                        .map_err(CompilerError::semantic)?;
                }
            }

            Statement::Assign { name, value } => {
                self.resolver
                    .resolve_variable(name)
                    .map_err(CompilerError::semantic)?;

                let existing = self.resolver.resolve(name).ok_or_else(|| {
                    CompilerError::semantic(format!("Undefined variable '{}'", name))
                })?;

                let actual_type = self.visit_expression(value)?;

                if let Some(unified_type) = Type::unify(&existing.ty, &actual_type) {
                    if existing.ty.is_unknown() && !unified_type.is_unknown() {
                        self.resolver
                            .set_type(name, unified_type)
                            .map_err(CompilerError::semantic)?;
                    }
                } else {
                    return Err(CompilerError::semantic(format!(
                        "Type mismatch assigning '{}' ({}): cannot assign {}",
                        name, existing.ty, actual_type
                    )));
                }
            }

            Statement::Return(expression) => {
                self.visit_expression(expression)?;
            }

            Statement::Expression(expression) => {
                self.visit_expression(expression)?;
            }

            Statement::If {
                condition,
                then_block,
                else_block,
            } => {
                let condition_type = self.visit_expression(condition)?;

                if !condition_type.is_unknown() && condition_type != Type::Boolean {
                    return Err(CompilerError::semantic(format!(
                        "If condition must be Boolean, received {}",
                        condition_type
                    )));
                }

                self.visit_nested_block(then_block)?;

                if let Some(block) = else_block {
                    self.visit_nested_block(block)?;
                }
            }

            Statement::While { condition, body } => {
                let condition_type = self.visit_expression(condition)?;

                if !condition_type.is_unknown() && condition_type != Type::Boolean {
                    return Err(CompilerError::semantic(format!(
                        "While condition must be Boolean, received {}",
                        condition_type
                    )));
                }

                self.visit_nested_block(body)?;
            }

            Statement::Loop { body } => {
                self.visit_nested_block(body)?;
            }

            Statement::Break | Statement::Continue => {}
        }

        Ok(())
    }
}

#[cfg(test)]
mod operator_tests {
    use super::SemanticAnalyzer;
    use crate::ast::{BinaryOperator, Expression, Literal, UnaryOperator};
    use crate::semantic::type_system::Type;

    fn integer(value: i64) -> Expression {
        Expression::Literal(Literal::Integer(value))
    }

    fn float(value: f64) -> Expression {
        Expression::Literal(Literal::Float(value))
    }

    fn boolean(value: bool) -> Expression {
        Expression::Literal(Literal::Boolean(value))
    }

    fn string(value: &str) -> Expression {
        Expression::Literal(Literal::String(value.to_string()))
    }

    fn binary(left: Expression, operator: BinaryOperator, right: Expression) -> Expression {
        Expression::Binary {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        }
    }

    fn unary(operator: UnaryOperator, operand: Expression) -> Expression {
        Expression::Unary {
            operator,
            operand: Box::new(operand),
        }
    }

    #[test]
    fn integer_addition_returns_integer() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(integer(5), BinaryOperator::Add, integer(3));

        assert_eq!(
            analyzer.visit_expression(&expression).unwrap(),
            Type::Integer
        );
    }

    #[test]
    fn string_addition_returns_string() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(string("hello"), BinaryOperator::Add, string("world"));

        assert_eq!(
            analyzer.visit_expression(&expression).unwrap(),
            Type::String
        );
    }

    #[test]
    fn mixed_addition_is_rejected() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(integer(5), BinaryOperator::Add, boolean(true));

        assert!(analyzer.visit_expression(&expression).is_err());
    }

    #[test]
    fn integer_comparison_returns_boolean() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(integer(5), BinaryOperator::Less, integer(10));

        assert_eq!(
            analyzer.visit_expression(&expression).unwrap(),
            Type::Boolean
        );
    }

    #[test]
    fn logical_and_returns_boolean() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(boolean(true), BinaryOperator::And, boolean(false));

        assert_eq!(
            analyzer.visit_expression(&expression).unwrap(),
            Type::Boolean
        );
    }

    #[test]
    fn logical_and_rejects_integer_operands() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(integer(1), BinaryOperator::And, integer(0));

        assert!(analyzer.visit_expression(&expression).is_err());
    }

    #[test]
    fn float_addition_returns_float() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(float(1.5), BinaryOperator::Add, float(2.5));

        assert_eq!(analyzer.visit_expression(&expression).unwrap(), Type::Float);
    }

    #[test]
    fn float_subtraction_returns_float() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(float(5.5), BinaryOperator::Subtract, float(2.0));

        assert_eq!(analyzer.visit_expression(&expression).unwrap(), Type::Float);
    }

    #[test]
    fn float_multiplication_returns_float() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(float(2.0), BinaryOperator::Multiply, float(3.0));

        assert_eq!(analyzer.visit_expression(&expression).unwrap(), Type::Float);
    }

    #[test]
    fn float_division_returns_float() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(float(6.0), BinaryOperator::Divide, float(2.0));

        assert_eq!(analyzer.visit_expression(&expression).unwrap(), Type::Float);
    }

    #[test]
    fn float_comparison_returns_boolean() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(float(1.5), BinaryOperator::Less, float(2.5));

        assert_eq!(
            analyzer.visit_expression(&expression).unwrap(),
            Type::Boolean
        );
    }

    #[test]
    fn float_equality_returns_boolean() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(float(1.5), BinaryOperator::Equal, float(1.5));

        assert_eq!(
            analyzer.visit_expression(&expression).unwrap(),
            Type::Boolean
        );
    }

    #[test]
    fn mixed_float_and_integer_addition_is_rejected() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(float(1.5), BinaryOperator::Add, integer(2));

        assert!(analyzer.visit_expression(&expression).is_err());
    }

    #[test]
    fn mixed_float_and_integer_comparison_is_rejected() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(float(1.5), BinaryOperator::Less, integer(2));

        assert!(analyzer.visit_expression(&expression).is_err());
    }

    #[test]
    fn float_unary_negation_returns_float() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = unary(UnaryOperator::Negate, float(3.14));

        assert_eq!(analyzer.visit_expression(&expression).unwrap(), Type::Float);
    }

    #[test]
    fn unary_negation_returns_integer() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = unary(UnaryOperator::Negate, integer(10));

        assert_eq!(
            analyzer.visit_expression(&expression).unwrap(),
            Type::Integer
        );
    }

    #[test]
    fn unary_not_returns_boolean() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = unary(UnaryOperator::Not, boolean(true));

        assert_eq!(
            analyzer.visit_expression(&expression).unwrap(),
            Type::Boolean
        );
    }

    #[test]
    fn unary_not_rejects_integer() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = unary(UnaryOperator::Not, integer(1));

        assert!(analyzer.visit_expression(&expression).is_err());
    }

    #[test]
    fn equality_rejects_different_types() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = binary(integer(1), BinaryOperator::Equal, boolean(true));

        assert!(analyzer.visit_expression(&expression).is_err());
    }

    fn call(name: &str, arguments: Vec<Expression>) -> Expression {
        Expression::Call {
            callee: Box::new(Expression::Identifier(name.to_string())),
            arguments,
        }
    }

    #[test]
    fn typeof_accepts_supported_argument_types_and_returns_string() {
        let cases = [integer(42), float(3.14), boolean(true), string("hello")];

        for argument in cases {
            let mut analyzer = SemanticAnalyzer::new();
            assert_eq!(
                analyzer
                    .visit_expression(&call("typeof", vec![argument]))
                    .unwrap(),
                Type::String
            );
        }
    }

    #[test]
    fn typeof_accepts_unknown_argument_type_and_returns_string() {
        let mut analyzer = SemanticAnalyzer::new();
        analyzer.resolver.define_variable("pending").unwrap();

        let expression = call(
            "typeof",
            vec![Expression::Identifier("pending".to_string())],
        );

        assert_eq!(
            analyzer.visit_expression(&expression).unwrap(),
            Type::String
        );
    }

    #[test]
    fn typeof_rejects_undefined_identifier_argument() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = call(
            "typeof",
            vec![Expression::Identifier("missing".to_string())],
        );

        assert!(analyzer.visit_expression(&expression).is_err());
    }

    #[test]
    fn typeof_requires_exactly_one_argument() {
        let mut no_args = SemanticAnalyzer::new();
        assert!(no_args.visit_expression(&call("typeof", vec![])).is_err());

        let mut two_args = SemanticAnalyzer::new();
        assert!(
            two_args
                .visit_expression(&call("typeof", vec![integer(1), string("two")]))
                .is_err()
        );
    }

    #[test]
    fn typeof_builtin_name_cannot_be_redeclared() {
        use crate::ast::{Block, Function, Program};

        let mut analyzer = SemanticAnalyzer::new();
        let program = Program {
            name: "TypeOfBuiltinCollisionTest".to_string(),
            functions: vec![Function {
                name: "typeof".to_string(),
                parameters: vec![],
                body: Block { statements: vec![] },
            }],
        };

        assert!(analyzer.analyze(&program).is_err());
    }

    #[test]
    fn to_float_accepts_integer_and_returns_float() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = call("to_float", vec![integer(42)]);

        assert_eq!(analyzer.visit_expression(&expression).unwrap(), Type::Float);
    }

    #[test]
    fn to_integer_accepts_float_and_returns_integer() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = call("to_integer", vec![float(3.9)]);

        assert_eq!(
            analyzer.visit_expression(&expression).unwrap(),
            Type::Integer
        );
    }

    #[test]
    fn to_float_rejects_float_argument() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = call("to_float", vec![float(3.5)]);

        assert!(analyzer.visit_expression(&expression).is_err());
    }

    #[test]
    fn to_integer_rejects_integer_argument() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = call("to_integer", vec![integer(3)]);

        assert!(analyzer.visit_expression(&expression).is_err());
    }

    #[test]
    fn len_accepts_string_and_returns_integer() {
        let mut analyzer = SemanticAnalyzer::new();
        let expression = call("len", vec![string("hello")]);

        assert_eq!(
            analyzer.visit_expression(&expression).unwrap(),
            Type::Integer
        );
    }

    #[test]
    fn len_rejects_non_string_argument() {
        let mut analyzer = SemanticAnalyzer::new();

        for argument in [integer(5), float(2.5), boolean(true)] {
            assert!(
                analyzer
                    .visit_expression(&call("len", vec![argument]))
                    .is_err()
            );
        }
    }

    #[test]
    fn len_requires_exactly_one_argument() {
        let mut no_args = SemanticAnalyzer::new();
        assert!(no_args.visit_expression(&call("len", vec![])).is_err());

        let mut two_args = SemanticAnalyzer::new();
        assert!(
            two_args
                .visit_expression(&call("len", vec![string("a"), string("b")]))
                .is_err()
        );
    }

    #[test]
    fn len_builtin_name_cannot_be_redeclared() {
        use crate::ast::{Block, Function, Program};

        let mut analyzer = SemanticAnalyzer::new();
        let program = Program {
            name: "LenBuiltinCollisionTest".to_string(),
            functions: vec![Function {
                name: "len".to_string(),
                parameters: vec![],
                body: Block { statements: vec![] },
            }],
        };

        assert!(analyzer.analyze(&program).is_err());
    }

    #[test]
    fn numeric_conversions_require_exactly_one_argument() {
        for name in ["to_float", "to_integer"] {
            let mut no_args = SemanticAnalyzer::new();
            assert!(
                no_args.visit_expression(&call(name, vec![])).is_err(),
                "{name} should reject zero arguments"
            );

            let mut two_args = SemanticAnalyzer::new();
            assert!(
                two_args
                    .visit_expression(&call(name, vec![integer(1), integer(2)]))
                    .is_err(),
                "{name} should reject two arguments"
            );
        }
    }

    #[test]
    fn numeric_conversion_builtin_names_cannot_be_redeclared() {
        use crate::ast::{Block, Function, Program};

        for name in ["to_float", "to_integer"] {
            let mut analyzer = SemanticAnalyzer::new();
            let program = Program {
                name: "BuiltinCollisionTest".to_string(),
                functions: vec![Function {
                    name: name.to_string(),
                    parameters: vec![],
                    body: Block { statements: vec![] },
                }],
            };

            assert!(
                analyzer.analyze(&program).is_err(),
                "user function '{name}' must not redeclare a conversion builtin"
            );
        }
    }
}

#[cfg(test)]
mod condition_type_tests {
    use super::SemanticAnalyzer;
    use crate::ast::{Block, Expression, Literal, Statement};

    fn integer(value: i64) -> Expression {
        Expression::Literal(Literal::Integer(value))
    }

    fn boolean(value: bool) -> Expression {
        Expression::Literal(Literal::Boolean(value))
    }

    fn empty_block() -> Block {
        Block { statements: vec![] }
    }

    #[test]
    fn if_accepts_boolean_condition() {
        let mut analyzer = SemanticAnalyzer::new();
        let statement = Statement::If {
            condition: boolean(true),
            then_block: empty_block(),
            else_block: None,
        };

        assert!(analyzer.visit_statement(&statement).is_ok());
    }

    #[test]
    fn if_rejects_integer_condition() {
        let mut analyzer = SemanticAnalyzer::new();
        let statement = Statement::If {
            condition: integer(42),
            then_block: empty_block(),
            else_block: None,
        };

        assert!(analyzer.visit_statement(&statement).is_err());
    }

    #[test]
    fn while_accepts_boolean_condition() {
        let mut analyzer = SemanticAnalyzer::new();
        let statement = Statement::While {
            condition: boolean(false),
            body: empty_block(),
        };

        assert!(analyzer.visit_statement(&statement).is_ok());
    }

    #[test]
    fn while_rejects_integer_condition() {
        let mut analyzer = SemanticAnalyzer::new();
        let statement = Statement::While {
            condition: integer(10),
            body: empty_block(),
        };

        assert!(analyzer.visit_statement(&statement).is_err());
    }
}

#[cfg(test)]
mod block_scope_tests {
    use super::SemanticAnalyzer;
    use crate::ast::{Block, Expression, Literal, Statement};
    use crate::semantic::type_system::Type;

    fn integer(value: i64) -> Expression {
        Expression::Literal(Literal::Integer(value))
    }

    fn boolean(value: bool) -> Expression {
        Expression::Literal(Literal::Boolean(value))
    }

    fn block(statements: Vec<Statement>) -> Block {
        Block { statements }
    }

    #[test]
    fn if_block_variable_does_not_leak() {
        let mut analyzer = SemanticAnalyzer::new();

        let statement = Statement::If {
            condition: boolean(true),
            then_block: block(vec![Statement::Let {
                name: "inside_if".into(),
                value: integer(10),
            }]),
            else_block: None,
        };

        analyzer.visit_statement(&statement).unwrap();

        assert!(analyzer.resolver.resolve("inside_if").is_none());
    }

    #[test]
    fn else_block_variable_does_not_leak() {
        let mut analyzer = SemanticAnalyzer::new();

        let statement = Statement::If {
            condition: boolean(false),
            then_block: block(vec![]),
            else_block: Some(block(vec![Statement::Let {
                name: "inside_else".into(),
                value: integer(20),
            }])),
        };

        analyzer.visit_statement(&statement).unwrap();

        assert!(analyzer.resolver.resolve("inside_else").is_none());
    }

    #[test]
    fn while_block_variable_does_not_leak() {
        let mut analyzer = SemanticAnalyzer::new();

        let statement = Statement::While {
            condition: boolean(false),
            body: block(vec![Statement::Let {
                name: "inside_while".into(),
                value: integer(30),
            }]),
        };

        analyzer.visit_statement(&statement).unwrap();

        assert!(analyzer.resolver.resolve("inside_while").is_none());
    }

    #[test]
    fn loop_block_variable_does_not_leak() {
        let mut analyzer = SemanticAnalyzer::new();

        let statement = Statement::Loop {
            body: block(vec![Statement::Let {
                name: "inside_loop".into(),
                value: integer(40),
            }]),
        };

        analyzer.visit_statement(&statement).unwrap();

        assert!(analyzer.resolver.resolve("inside_loop").is_none());
    }

    #[test]
    fn nested_block_can_read_and_update_outer_variable() {
        let mut analyzer = SemanticAnalyzer::new();
        analyzer.resolver.define_variable("outer").unwrap();

        let nested = block(vec![
            Statement::Expression(Expression::Identifier("outer".into())),
            Statement::Assign {
                name: "outer".into(),
                value: integer(50),
            },
        ]);

        analyzer.visit_nested_block(&nested).unwrap();

        let outer = analyzer.resolver.resolve("outer").unwrap();
        assert_eq!(outer.ty, Type::Integer);
    }

    #[test]
    fn nested_shadowing_does_not_change_outer_variable() {
        let mut analyzer = SemanticAnalyzer::new();
        analyzer
            .resolver
            .define_variable_with_type("value", Type::Integer)
            .unwrap();

        let nested = block(vec![Statement::Let {
            name: "value".into(),
            value: Expression::Literal(Literal::String("nested".into())),
        }]);

        analyzer.visit_nested_block(&nested).unwrap();

        let outer = analyzer.resolver.resolve("value").unwrap();
        assert_eq!(outer.ty, Type::Integer);
    }

    #[test]
    fn nested_scope_is_restored_after_semantic_error() {
        let mut analyzer = SemanticAnalyzer::new();

        let nested = block(vec![Statement::Expression(Expression::Identifier(
            "missing".into(),
        ))]);

        assert!(analyzer.visit_nested_block(&nested).is_err());

        assert!(analyzer.resolver.resolve("missing").is_none());

        analyzer.resolver.define_variable("after_error").unwrap();
        assert!(analyzer.resolver.resolve("after_error").is_some());
    }
}

#[cfg(test)]
mod function_name_validation_tests {
    use super::SemanticAnalyzer;
    use crate::ast::{Block, Expression, Function, Literal, Program, Statement};

    fn function(name: &str, parameters: Vec<&str>, statements: Vec<Statement>) -> Function {
        Function {
            name: name.to_string(),
            parameters: parameters.into_iter().map(str::to_string).collect(),
            body: Block { statements },
        }
    }

    fn program(functions: Vec<Function>) -> Program {
        Program {
            name: "FunctionValidationTest".to_string(),
            functions,
        }
    }

    fn let_statement(name: &str) -> Statement {
        Statement::Let {
            name: name.to_string(),
            value: Expression::Literal(Literal::Integer(1)),
        }
    }

    #[test]
    fn rejects_duplicate_function_names() {
        let program = program(vec![
            function("calculate", vec![], vec![]),
            function("calculate", vec![], vec![]),
        ]);

        let mut analyzer = SemanticAnalyzer::new();
        assert!(analyzer.analyze(&program).is_err());
    }

    #[test]
    fn rejects_local_name_matching_parameter() {
        let program = program(vec![function(
            "main",
            vec!["value"],
            vec![let_statement("value")],
        )]);

        let mut analyzer = SemanticAnalyzer::new();
        assert!(analyzer.analyze(&program).is_err());
    }

    #[test]
    fn rejects_duplicate_function_body_locals() {
        let program = program(vec![function(
            "main",
            vec![],
            vec![let_statement("value"), let_statement("value")],
        )]);

        let mut analyzer = SemanticAnalyzer::new();
        assert!(analyzer.analyze(&program).is_err());
    }
}

#[cfg(test)]
mod input_panic_builtin_tests {
    use super::SemanticAnalyzer;
    use crate::ast::{Expression, Literal};
    use crate::semantic::type_system::Type;

    fn call(name: &str, arguments: Vec<Expression>) -> Expression {
        Expression::Call {
            callee: Box::new(Expression::Identifier(name.to_string())),
            arguments,
        }
    }

    fn string(value: &str) -> Expression {
        Expression::Literal(Literal::String(value.to_string()))
    }

    fn integer(value: i64) -> Expression {
        Expression::Literal(Literal::Integer(value))
    }

    #[test]
    fn input_takes_no_arguments_and_returns_string() {
        let mut analyzer = SemanticAnalyzer::new();
        assert_eq!(
            analyzer.visit_expression(&call("input", vec![])).unwrap(),
            Type::String
        );

        let mut analyzer = SemanticAnalyzer::new();
        assert!(
            analyzer
                .visit_expression(&call("input", vec![string("unexpected")]))
                .is_err()
        );
    }

    #[test]
    fn panic_requires_exactly_one_string_argument() {
        let mut analyzer = SemanticAnalyzer::new();
        assert_eq!(
            analyzer
                .visit_expression(&call("panic", vec![string("stop")]))
                .unwrap(),
            Type::Unknown
        );

        let mut analyzer = SemanticAnalyzer::new();
        assert!(analyzer.visit_expression(&call("panic", vec![])).is_err());

        let mut analyzer = SemanticAnalyzer::new();
        assert!(
            analyzer
                .visit_expression(&call("panic", vec![string("one"), string("two")]))
                .is_err()
        );

        let mut analyzer = SemanticAnalyzer::new();
        assert!(
            analyzer
                .visit_expression(&call("panic", vec![integer(1)]))
                .is_err()
        );
    }
}
