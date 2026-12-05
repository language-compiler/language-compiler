use crate::ast::Function;
use std::ops::Deref;

#[derive(Debug, Clone)]
pub struct Program {
    pub name: String,
    pub functions: Vec<Function>,
}

#[derive(Debug, Clone)]
pub struct ParsedSource {
    pub program: Program,
    pub module_name: Option<String>,
    pub imports: Vec<String>,
}

impl Deref for ParsedSource {
    type Target = Program;

    fn deref(&self) -> &Self::Target {
        &self.program
    }
}
