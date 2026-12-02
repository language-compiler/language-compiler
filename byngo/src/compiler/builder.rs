/// A Builder constructs immutable compiler artifacts.
///
/// Examples:
///
/// TokenBuilder
/// ASTBuilder
/// HIRBuilder
/// MIRBuilder
/// IRBuilder
/// DiagnosticBuilder
pub trait Builder<Input, Output> {
    fn build(&self, input: Input) -> Output;
}
