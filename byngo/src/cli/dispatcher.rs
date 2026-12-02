use crate::compiler::Compiler;

pub struct CliDispatcher;

impl CliDispatcher {
    pub fn new() -> Self {
        Self
    }

    pub fn build(&self, path: &str) -> Result<(), String> {
        let compiler = Compiler::new();

        compiler.compile(path).map_err(|e| e.to_string())
    }
}
