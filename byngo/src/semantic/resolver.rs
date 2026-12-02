use super::scope::{Scope, ScopeRef};
use super::symbol::{Symbol, SymbolKind};
use super::type_system::Type;

#[derive(Debug)]
pub struct Resolver {
    scope: ScopeRef,
}

impl Resolver {
    pub fn new(scope: ScopeRef) -> Self {
        Self { scope }
    }

    pub fn define_variable(&mut self, name: impl Into<String>) -> Result<(), String> {
        self.define_variable_with_type(name, Type::Unknown)
    }

    pub fn define_variable_with_type(
        &mut self,
        name: impl Into<String>,
        ty: Type,
    ) -> Result<(), String> {
        let symbol = Symbol::with_type(name, SymbolKind::Variable, ty);
        self.scope.borrow_mut().define(symbol)
    }

    pub fn define_parameter(&mut self, name: impl Into<String>) -> Result<(), String> {
        self.define_parameter_with_type(name, Type::Unknown)
    }

    pub fn define_parameter_with_type(
        &mut self,
        name: impl Into<String>,
        ty: Type,
    ) -> Result<(), String> {
        let symbol = Symbol::with_type(name, SymbolKind::Parameter, ty);
        self.scope.borrow_mut().define(symbol)
    }

    pub fn enter_scope(&mut self) {
        let child = Scope::child(self.scope.clone());
        self.scope = child;
    }

    pub fn current_scope(&self) -> ScopeRef {
        self.scope.clone()
    }

    pub fn leave_scope(&mut self) {
        let parent = {
            let scope = self.scope.borrow();
            scope.parent()
        };

        if let Some(parent) = parent {
            self.scope = parent;
        }
    }

    pub fn define_function(&mut self, name: impl Into<String>) -> Result<(), String> {
        self.define_function_with_type(name, Type::Unknown)
    }

    pub fn define_function_with_type(
        &mut self,
        name: impl Into<String>,
        ty: Type,
    ) -> Result<(), String> {
        let symbol = Symbol::with_type(name, SymbolKind::Function, ty);
        self.scope.borrow_mut().define(symbol)
    }

    pub fn resolve(&self, name: &str) -> Option<Symbol> {
        self.scope.borrow().resolve(name)
    }

    pub fn resolve_variable(&self, name: &str) -> Result<(), String> {
        match self.resolve(name) {
            Some(symbol)
                if symbol.kind == SymbolKind::Variable || symbol.kind == SymbolKind::Parameter =>
            {
                Ok(())
            }
            Some(_) => Err(format!("'{}' is not a variable", name)),
            None => Err(format!("Undefined variable '{}'", name)),
        }
    }

    pub fn define_builtin(&mut self, name: impl Into<String>) -> Result<(), String> {
        self.define_builtin_with_type(name, Type::Unknown)
    }

    pub fn define_builtin_with_type(
        &mut self,
        name: impl Into<String>,
        ty: Type,
    ) -> Result<(), String> {
        let symbol = Symbol::with_type(name, SymbolKind::Builtin, ty);
        self.scope.borrow_mut().define(symbol)
    }

    /// Updates the nearest matching symbol, including symbols in parent scopes.
    pub fn set_type(&mut self, name: &str, ty: Type) -> Result<(), String> {
        self.scope.borrow_mut().set_type(name, ty)
    }
}

#[cfg(test)]
mod tests {
    use super::Resolver;
    use crate::semantic::scope::Scope;
    use crate::semantic::type_system::Type;

    #[test]
    fn typed_variable_definition_works() {
        let mut resolver = Resolver::new(Scope::new());
        resolver
            .define_variable_with_type("age", Type::Integer)
            .unwrap();

        assert_eq!(resolver.resolve("age").unwrap().ty, Type::Integer);
    }

    #[test]
    fn existing_definition_method_defaults_to_unknown() {
        let mut resolver = Resolver::new(Scope::new());
        resolver.define_variable("age").unwrap();

        assert_eq!(resolver.resolve("age").unwrap().ty, Type::Unknown);
    }

    #[test]
    fn resolver_updates_symbol_type() {
        let mut resolver = Resolver::new(Scope::new());
        resolver.define_variable("message").unwrap();
        resolver.set_type("message", Type::String).unwrap();

        assert_eq!(resolver.resolve("message").unwrap().ty, Type::String);
    }

    #[test]
    fn resolver_updates_symbols_in_parent_scopes() {
        let mut resolver = Resolver::new(Scope::new());
        resolver.define_variable("outer").unwrap();
        resolver.enter_scope();

        resolver.set_type("outer", Type::Boolean).unwrap();

        assert_eq!(resolver.resolve("outer").unwrap().ty, Type::Boolean);
    }

    #[test]
    fn updating_unknown_symbol_returns_error() {
        let mut resolver = Resolver::new(Scope::new());
        assert!(resolver.set_type("missing", Type::Integer).is_err());
    }
}
