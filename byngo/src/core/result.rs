use crate::core::error::CompilerError;

pub type CompilerResult<T> = Result<T, CompilerError>;
