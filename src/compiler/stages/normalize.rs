use crate::compiler::context::CompilerContext;
use crate::compiler::stage::CompilerStage;
use crate::core::result::CompilerResult;

pub struct NormalizeStage;

impl CompilerStage for NormalizeStage {
    fn name(&self) -> &'static str {
        "Normalization"
    }

    fn run(&mut self, _context: &mut CompilerContext) -> CompilerResult<()> {
        println!("Normalizing source...");
        Ok(())
    }
}
