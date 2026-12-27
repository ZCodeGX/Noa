// src/naodo/borrow_checker.rs

use super::ownership::OwnershipTracker;
use std::collections::HashMap;

/// Tipo de préstamo
#[derive(Debug, Clone, PartialEq)]
pub enum BorrowType {
    Immutable, // borrow
    Mutable,   // bmut
}

/// Información de un préstamo activo
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveBorrow {
    pub borrower: String,
    pub borrow_type: BorrowType,
    pub scope: String,
}

/// Verificador de préstamos
#[derive(Debug, Clone)]
pub struct BorrowChecker {
    pub active_borrows: HashMap<String, Vec<ActiveBorrow>>,
}

impl BorrowChecker {
    pub fn new() -> Self {
        BorrowChecker {
            active_borrows: HashMap::new(),
        }
    }

    /// Crea un préstamo inmutable (borrow)
    pub fn borrow_immutable(
        &mut self,
        resource_name: &str,
        borrower: &str,
        scope: &str,
        tracker: &OwnershipTracker,
    ) -> Result<(), String> {
        // Verificar que el recurso existe y está activo
        if !tracker.is_active(resource_name) {
            return Err(format!(
                "No se puede prestar '{}': no existe o está inactivo",
                resource_name
            ));
        }

        // Verificar que no hay préstamos mutables activos
        if let Some(borrows) = self.active_borrows.get(resource_name) {
            for borrow in borrows {
                if borrow.borrow_type == BorrowType::Mutable {
                    return Err(format!(
                        "No se puede crear préstamo inmutable de '{}': ya existe un préstamo mutable activo por '{}'",
                        resource_name, borrow.borrower
                    ));
                }
            }
        }

        // Registrar el préstamo
        let borrow = ActiveBorrow {
            borrower: borrower.to_string(),
            borrow_type: BorrowType::Immutable,
            scope: scope.to_string(),
        };

        self.active_borrows
            .entry(resource_name.to_string())
            .or_insert_with(Vec::new)
            .push(borrow);

        Ok(())
    }

    /// Crea un préstamo mutable (bmut)
    pub fn borrow_mutable(
        &mut self,
        resource_name: &str,
        borrower: &str,
        scope: &str,
        tracker: &OwnershipTracker,
    ) -> Result<(), String> {
        // Verificar que el recurso existe y está activo
        if !tracker.is_active(resource_name) {
            return Err(format!(
                "No se puede prestar '{}': no existe o está inactivo",
                resource_name
            ));
        }

        // Verificar que no hay otros préstamos activos
        if let Some(borrows) = self.active_borrows.get(resource_name) {
            if !borrows.is_empty() {
                return Err(format!(
                    "No se puede crear préstamo mutable de '{}': ya existen préstamos activos",
                    resource_name
                ));
            }
        }

        // Registrar el préstamo
        let borrow = ActiveBorrow {
            borrower: borrower.to_string(),
            borrow_type: BorrowType::Mutable,
            scope: scope.to_string(),
        };

        self.active_borrows
            .entry(resource_name.to_string())
            .or_insert_with(Vec::new)
            .push(borrow);

        Ok(())
    }

    /// Libera todos los préstamos de un scope
    pub fn release_scope(&mut self, scope: &str) {
        for borrows in self.active_borrows.values_mut() {
            borrows.retain(|b| b.scope != scope);
        }
    }

    /// Libera un préstamo específico
    pub fn release_borrow(&mut self, resource_name: &str, borrower: &str) {
        if let Some(borrows) = self.active_borrows.get_mut(resource_name) {
            borrows.retain(|b| b.borrower != borrower);
        }
    }

    /// Verifica si un recurso tiene préstamos activos
    pub fn has_active_borrows(&self, resource_name: &str) -> bool {
        self.active_borrows
            .get(resource_name)
            .map(|b| !b.is_empty())
            .unwrap_or(false)
    }

    /// Obtiene el número de préstamos inmutables activos
    pub fn immutable_borrow_count(&self, resource_name: &str) -> usize {
        self.active_borrows
            .get(resource_name)
            .map(|borrows| {
                borrows
                    .iter()
                    .filter(|b| b.borrow_type == BorrowType::Immutable)
                    .count()
            })
            .unwrap_or(0)
    }

    /// Verifica si hay un préstamo mutable activo
    pub fn has_mutable_borrow(&self, resource_name: &str) -> bool {
        self.active_borrows
            .get(resource_name)
            .map(|borrows| borrows.iter().any(|b| b.borrow_type == BorrowType::Mutable))
            .unwrap_or(false)
    }
}
