use crate::compiler::context::CompilerContext;
use crate::compiler::stage::CompilerStage;
use crate::core::result::CompilerResult;

pub struct ParseStage;

impl CompilerStage for ParseStage {
    fn name(&self) -> &'static str {
        "Parsing"
    }

    fn run(&mut self, _context: &mut CompilerContext) -> CompilerResult<()> {
        println!("Parsing...");
        Ok(())
    }
}
