use crate::ast::{BinaryOperator, Literal, UnaryOperator};

#[derive(Debug, Clone)]
pub enum Expression {
    Literal(Literal),

    Identifier(String),

    Binary {
        left: Box<Expression>,
        operator: BinaryOperator,
        right: Box<Expression>,
    },

    Unary {
        operator: UnaryOperator,
        operand: Box<Expression>,
    },

    Call {
        callee: Box<Expression>,
        arguments: Vec<Expression>,
    },
}
