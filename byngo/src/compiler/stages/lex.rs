use crate::compiler::context::CompilerContext;
use crate::compiler::stage::CompilerStage;
use crate::core::result::CompilerResult;

pub struct LexStage;

impl CompilerStage for LexStage {
    fn name(&self) -> &'static str {
        "Lexical Analysis"
    }

    fn run(&mut self, _context: &mut CompilerContext) -> CompilerResult<()> {
        println!("Running lexer...");
        Ok(())
    }
}
