use std::fs;

use crate::core::{error::CompilerError, result::CompilerResult};

pub struct SourceReader;

impl SourceReader {
    pub fn read(path: &str) -> CompilerResult<String> {
        fs::read_to_string(path)
            .map_err(|e| CompilerError::new(format!("Failed to read '{}': {}", path, e)))
    }
}
