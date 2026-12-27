// src/naodo/ownership.rs

use std::collections::HashMap;

/// Estado de un recurso en el sistema de memoria
#[derive(Debug, Clone, PartialEq)]
pub enum ResourceState {
    Owned(String), // Dueño actual (nombre de variable)
    Borrowed {
        owner: String,
        immutable_count: usize,
        mutable: bool,
    },
    Moved,   // Transferido a otro dueño
    Dropped, // Liberado
}

/// Información de un recurso
#[derive(Debug, Clone)]
pub struct Resource {
    pub name: String,
    pub state: ResourceState,
    pub location: String, // Dónde fue creado (función/scope)
}

/// Rastreador de propiedad
#[derive(Debug, Clone)]
pub struct OwnershipTracker {
    pub resources: HashMap<String, Resource>,
    pub scope_stack: Vec<String>,
}

impl OwnershipTracker {
    pub fn new() -> Self {
        OwnershipTracker {
            resources: HashMap::new(),
            scope_stack: Vec::new(),
        }
    }

    pub fn enter_scope(&mut self, scope_name: &str) {
        self.scope_stack.push(scope_name.to_string());
    }

    pub fn exit_scope(&mut self) {
        self.scope_stack.pop();
    }

    pub fn remove_scope_resources(&mut self, scope: &str) {
        self.resources.retain(|_, r| r.location != scope);
    }

    pub fn current_scope(&self) -> &str {
        self.scope_stack
            .last()
            .map(|s| s.as_str())
            .unwrap_or("global")
    }

    /// Registra un nuevo recurso con propietario
    pub fn create_resource(&mut self, var_name: &str, resource_name: &str) -> Result<(), String> {
        if self.resources.contains_key(resource_name) {
            return Err(format!("Recurso '{}' ya existe", resource_name));
        }

        self.resources.insert(
            resource_name.to_string(),
            Resource {
                name: resource_name.to_string(),
                state: ResourceState::Owned(var_name.to_string()),
                location: self.current_scope().to_string(),
            },
        );

        Ok(())
    }

    /// Mueve la propiedad de un recurso
    pub fn move_resource(&mut self, resource_name: &str, new_owner: &str) -> Result<(), String> {
        if resource_name == new_owner {
            return Ok(());
        }
        let location = match self.resources.get_mut(resource_name) {
            Some(resource) => match &resource.state {
                ResourceState::Owned(_) => {
                    let location = resource.location.clone();
                    resource.state = ResourceState::Moved;
                    location
                }
                ResourceState::Borrowed { .. } => {
                    return Err(format!(
                        "No se puede mover '{}' mientras está prestado",
                        resource_name
                    ));
                }
                ResourceState::Moved => {
                    return Err(format!(
                        "No se puede mover '{}': ya fue transferido",
                        resource_name
                    ));
                }
                ResourceState::Dropped => {
                    return Err(format!(
                        "No se puede mover '{}': ya fue liberado",
                        resource_name
                    ));
                }
            },
            None => return Err(format!("Recurso '{}' no existe", resource_name)),
        };

        self.resources.insert(
            new_owner.to_string(),
            Resource {
                name: new_owner.to_string(),
                state: ResourceState::Owned(new_owner.to_string()),
                location,
            },
        );
        Ok(())
    }

    /// Libera un recurso
    pub fn drop_resource(&mut self, resource_name: &str) -> Result<(), String> {
        match self.resources.get_mut(resource_name) {
            Some(resource) => match &resource.state {
                ResourceState::Owned(_) => {
                    resource.state = ResourceState::Dropped;
                    Ok(())
                }
                ResourceState::Borrowed { .. } => Err(format!(
                    "No se puede liberar '{}' mientras está prestado",
                    resource_name
                )),
                _ => Err(format!(
                    "Recurso '{}' no puede ser liberado en su estado actual",
                    resource_name
                )),
            },
            None => Err(format!("Recurso '{}' no existe", resource_name)),
        }
    }

    /// Verifica si un recurso existe y está activo
    pub fn is_active(&self, resource_name: &str) -> bool {
        match self.resources.get(resource_name) {
            Some(resource) => {
                matches!(
                    resource.state,
                    ResourceState::Owned(_) | ResourceState::Borrowed { .. }
                )
            }
            None => false,
        }
    }

    /// Obtiene el dueño actual de un recurso
    pub fn get_owner(&self, resource_name: &str) -> Option<&str> {
        match self.resources.get(resource_name) {
            Some(resource) => match &resource.state {
                ResourceState::Owned(owner) => Some(owner),
                ResourceState::Borrowed { owner, .. } => Some(owner),
                _ => None,
            },
            None => None,
        }
    }
}
