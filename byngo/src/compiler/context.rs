/// Shared compiler state.
///
/// Every compilation stage communicates through this context.
/// As Byngo evolves this will own:
///
/// - source files
/// - normalized source
/// - tokens
/// - AST
/// - SIR
/// - diagnostics
/// - symbol tables
/// - configuration
#[derive(Default)]
pub struct CompilerContext {
    pub source: Option<String>,
}
