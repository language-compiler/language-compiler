#[derive(Debug, Clone, Default)]
pub struct CliOptions {
    pub dump_tokens: bool,
    pub dump_ast: bool,
    pub dump_sir: bool,
    pub dump_llvm: bool,
    pub dump_asm: bool,
}
