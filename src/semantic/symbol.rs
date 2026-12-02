use std::fmt;

use super::type_system::Type;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymbolKind {
    Variable,
    Function,
    Parameter,
    Type,
    Constant,
    Module,
    Builtin,
}

#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub ty: Type,
}

impl Symbol {
    /// Creates a symbol whose type has not yet been inferred.
    pub fn new(name: impl Into<String>, kind: SymbolKind) -> Self {
        Self::with_type(name, kind, Type::Unknown)
    }

    /// Creates a symbol with an explicitly supplied type.
    pub fn with_type(name: impl Into<String>, kind: SymbolKind, ty: Type) -> Self {
        Self {
            name: name.into(),
            kind,
            ty,
        }
    }

    /// Updates the symbol's inferred or declared type.
    pub fn set_type(&mut self, ty: Type) {
        self.ty = ty;
    }
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({:?}, {})", self.name, self.kind, self.ty)
    }
}

#[cfg(test)]
mod tests {
    use super::{Symbol, SymbolKind};
    use crate::semantic::type_system::Type;

    #[test]
    fn new_symbols_start_with_unknown_type() {
        let symbol = Symbol::new("count", SymbolKind::Variable);
        assert_eq!(symbol.ty, Type::Unknown);
    }

    #[test]
    fn typed_symbols_keep_their_type() {
        let symbol = Symbol::with_type("count", SymbolKind::Variable, Type::Integer);
        assert_eq!(symbol.ty, Type::Integer);
    }

    #[test]
    fn symbol_type_can_be_updated() {
        let mut symbol = Symbol::new("value", SymbolKind::Variable);
        symbol.set_type(Type::String);
        assert_eq!(symbol.ty, Type::String);
    }
}
