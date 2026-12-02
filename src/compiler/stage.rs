use crate::compiler::context::CompilerContext;
use crate::core::result::CompilerResult;

/// Every compiler phase implements this trait.
///
/// A stage performs one transformation or analysis while
/// operating on the shared compiler context.
pub trait CompilerStage {
    /// Human-readable stage name.
    fn name(&self) -> &'static str;

    /// Execute the stage.
    fn run(&mut self, context: &mut CompilerContext) -> CompilerResult<()>;
}
