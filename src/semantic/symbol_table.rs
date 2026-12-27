// src/semantic/symbol_table.rs

use crate::parser::ast::{MemoryModifier, Type};
use std::collections::HashMap;

/// Información de un símbolo en la tabla
#[derive(Debug, Clone)]
pub enum Symbol {
    Variable {
        var_type: Type,
        mutable: bool,
    },
    Function {
        params: Vec<(String, Type, Option<MemoryModifier>)>,
        return_type: Option<Type>,
        is_variadic: bool,
    },
    Struct {
        fields: Vec<(String, Type, bool)>, // (nombre, tipo, public)
    },
    Enum {
        variants: Vec<(String, Vec<Type>)>,
    },
}

/// Scope (ámbito) de la tabla de símbolos
#[derive(Debug, Clone)]
pub struct Scope {
    pub symbols: HashMap<String, Symbol>,
    pub parent: Option<Box<Scope>>,
}

impl Scope {
    pub fn new() -> Self {
        Scope {
            symbols: HashMap::new(),
            parent: None,
        }
    }

    pub fn new_child(parent: Scope) -> Self {
        Scope {
            symbols: HashMap::new(),
            parent: Some(Box::new(parent)),
        }
    }

    pub fn define(&mut self, name: String, symbol: Symbol) -> Result<(), String> {
        if self.symbols.contains_key(&name) {
            return Err(format!("Símbolo '{}' ya definido en este scope", name));
        }
        self.symbols.insert(name, symbol);
        Ok(())
    }

    pub fn lookup(&self, name: &str) -> Option<&Symbol> {
        if let Some(sym) = self.symbols.get(name) {
            Some(sym)
        } else if let Some(parent) = &self.parent {
            parent.lookup(name)
        } else {
            None
        }
    }
}

/// Tabla de símbolos global con manejo de scopes
#[derive(Debug)]
pub struct SymbolTable {
    pub current_scope: Scope,
}

impl SymbolTable {
    pub fn new() -> Self {
        SymbolTable {
            current_scope: Scope::new(),
        }
    }

    pub fn enter_scope(&mut self) {
        let old_scope = std::mem::replace(&mut self.current_scope, Scope::new());
        self.current_scope = Scope::new_child(old_scope);
    }

    pub fn exit_scope(&mut self) {
        if let Some(parent) = self.current_scope.parent.take() {
            self.current_scope = *parent;
        }
    }

    pub fn define(&mut self, name: String, symbol: Symbol) -> Result<(), String> {
        self.current_scope.define(name, symbol)
    }

    pub fn lookup(&self, name: &str) -> Option<&Symbol> {
        self.current_scope.lookup(name)
    }
}
