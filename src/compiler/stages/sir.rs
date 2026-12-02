use crate::compiler::context::CompilerContext;
use crate::compiler::stage::CompilerStage;
use crate::core::result::CompilerResult;

pub struct SirStage;

impl CompilerStage for SirStage {
    fn name(&self) -> &'static str {
        "SIR Lowering"
    }

    fn run(&mut self, _context: &mut CompilerContext) -> CompilerResult<()> {
        println!("Lowering to SIR...");
        Ok(())
    }
}
