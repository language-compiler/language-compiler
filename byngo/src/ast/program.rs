use crate::ast::Function;

#[derive(Debug, Clone)]
pub struct Program {
    pub name: String,
    pub functions: Vec<Function>,
}
