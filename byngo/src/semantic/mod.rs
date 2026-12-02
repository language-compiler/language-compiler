pub mod analyzer;
pub mod builtins;
pub mod diagnostics;
pub mod prelude;
pub mod resolver;
pub mod scope;
pub mod symbol;
pub mod symbol_table;
pub mod type_system;

pub use analyzer::SemanticAnalyzer;
