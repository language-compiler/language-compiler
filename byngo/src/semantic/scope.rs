use std::cell::RefCell;
use std::rc::Rc;

use super::symbol::Symbol;
use super::symbol_table::SymbolTable;
use super::type_system::Type;

pub type ScopeRef = Rc<RefCell<Scope>>;

#[derive(Debug)]
pub struct Scope {
    symbols: SymbolTable,
    parent: Option<ScopeRef>,
}

impl Scope {
    pub fn new() -> ScopeRef {
        Rc::new(RefCell::new(Self {
            symbols: SymbolTable::new(),
            parent: None,
        }))
    }

    pub fn parent(&self) -> Option<ScopeRef> {
        self.parent.clone()
    }

    pub fn child(parent: ScopeRef) -> ScopeRef {
        Rc::new(RefCell::new(Self {
            symbols: SymbolTable::new(),
            parent: Some(parent),
        }))
    }

    pub fn define(&mut self, symbol: Symbol) -> Result<(), String> {
        self.symbols.insert(symbol)
    }

    pub fn resolve(&self, name: &str) -> Option<Symbol> {
        if let Some(symbol) = self.symbols.get(name) {
            return Some(symbol.clone());
        }

        if let Some(parent) = &self.parent {
            return parent.borrow().resolve(name);
        }

        None
    }

    /// Updates the nearest matching symbol in this scope or a parent scope.
    pub fn set_type(&mut self, name: &str, ty: Type) -> Result<(), String> {
        if let Some(symbol) = self.symbols.get_mut(name) {
            symbol.set_type(ty);
            return Ok(());
        }

        if let Some(parent) = &self.parent {
            return parent.borrow_mut().set_type(name, ty);
        }

        Err(format!("Cannot update type: undefined symbol '{}'", name))
    }
}

#[cfg(test)]
mod tests {
    use super::Scope;
    use crate::semantic::symbol::{Symbol, SymbolKind};
    use crate::semantic::type_system::Type;

    #[test]
    fn child_scope_can_update_parent_symbol_type() {
        let global = Scope::new();
        global
            .borrow_mut()
            .define(Symbol::new("total", SymbolKind::Variable))
            .unwrap();

        let child = Scope::child(global.clone());
        child.borrow_mut().set_type("total", Type::Integer).unwrap();

        assert_eq!(global.borrow().resolve("total").unwrap().ty, Type::Integer);
    }

    #[test]
    fn child_scope_updates_its_own_shadowing_symbol() {
        let global = Scope::new();
        global
            .borrow_mut()
            .define(Symbol::new("value", SymbolKind::Variable))
            .unwrap();

        let child = Scope::child(global.clone());
        child
            .borrow_mut()
            .define(Symbol::new("value", SymbolKind::Variable))
            .unwrap();

        child.borrow_mut().set_type("value", Type::String).unwrap();

        assert_eq!(child.borrow().resolve("value").unwrap().ty, Type::String);
        assert_eq!(global.borrow().resolve("value").unwrap().ty, Type::Unknown);
    }
}
