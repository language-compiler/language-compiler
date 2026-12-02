use crate::compiler::context::CompilerContext;
use crate::compiler::stage::CompilerStage;
use crate::core::result::CompilerResult;

pub struct SemanticStage;

impl CompilerStage for SemanticStage {
    fn name(&self) -> &'static str {
        "Semantic Analysis"
    }

    fn run(&mut self, _context: &mut CompilerContext) -> CompilerResult<()> {
        println!("Performing semantic analysis...");
        Ok(())
    }
}
