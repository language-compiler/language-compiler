use std::fmt;

#[derive(Debug)]
pub struct CompilerError {
    message: String,
}

impl CompilerError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for CompilerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Compiler Error: {}", self.message)
    }
}

impl std::error::Error for CompilerError {}

impl CompilerError {
    pub fn lexer(message: impl Into<String>) -> Self {
        Self::new(format!("Lexer: {}", message.into()))
    }

    pub fn parser(message: impl Into<String>) -> Self {
        Self::new(format!("Parser: {}", message.into()))
    }

    pub fn semantic(message: impl Into<String>) -> Self {
        Self::new(format!("Semantic: {}", message.into()))
    }

    pub fn runtime(message: impl Into<String>) -> Self {
        Self::new(format!("Runtime: {}", message.into()))
    }

    pub fn io(message: impl Into<String>) -> Self {
        Self::new(format!("I/O: {}", message.into()))
    }
}
