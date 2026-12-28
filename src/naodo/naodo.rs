// src/naodo/naodo.rs

use super::borrow_checker::BorrowChecker;
use super::ownership::{OwnershipTracker, ResourceState};
use crate::parser::ast::*;
use std::collections::{HashMap, HashSet};

/// Motor principal de verificación noaDO
#[derive(Debug)]
pub struct NaodoChecker {
    pub ownership: OwnershipTracker,
    pub borrow_checker: BorrowChecker,
    pub scope_counter: usize,
    function_params: HashMap<String, Vec<Option<MemoryModifier>>>,
    copy_variables: HashSet<String>,
    loop_entry_resources: Vec<HashSet<String>>,
    aggregate_counter: usize,
    /// Posición (línea, columna) de la sentencia/declaración en curso.
    current_pos: Option<(usize, usize)>,
}

impl NaodoChecker {
    pub fn new() -> Self {
        NaodoChecker {
            ownership: OwnershipTracker::new(),
            borrow_checker: BorrowChecker::new(),
            scope_counter: 0,
            function_params: HashMap::new(),
            copy_variables: HashSet::new(),
            loop_entry_resources: Vec::new(),
            aggregate_counter: 0,
            current_pos: None,
        }
    }

    /// Posición de la sentencia/declaración en curso al fallar la verificación.
    pub fn current_position(&self) -> Option<(usize, usize)> {
        self.current_pos
    }

    pub fn check_program(&mut self, program: &Program) -> Result<(), String> {
        self.function_params.clear();
        for item in &program.items {
            if let ModuleItem::Declaration(Declaration::Function(function)) = item {
                self.function_params.insert(
                    function.name.clone(),
                    function
                        .params
                        .iter()
                        .map(|param| param.memory_modifier.clone())
                        .collect(),
                );
            }
        }
        for item in &program.items {
            self.check_module_item(item)?;
        }
        Ok(())
    }

    fn check_module_item(&mut self, item: &ModuleItem) -> Result<(), String> {
        match item {
            ModuleItem::Declaration(decl) => self.check_declaration(decl),
            ModuleItem::Import(_) => Ok(()),
        }
    }

    fn check_declaration(&mut self, decl: &Declaration) -> Result<(), String> {
        let saved = self.current_pos;
        self.current_pos = Some(decl.position());
        let result = self.check_declaration_inner(decl);
        if result.is_ok() {
            self.current_pos = saved;
        }
        result
    }

    fn check_declaration_inner(&mut self, decl: &Declaration) -> Result<(), String> {
        match decl {
            Declaration::Function(func) => self.check_function(func),
            Declaration::Variable(var) => self.check_var_decl(var),
            Declaration::Constant(_) => Ok(()),
            Declaration::Struct(_) | Declaration::Enum(_) => Ok(()),
        }
    }

    fn check_function(&mut self, func: &FunctionDecl) -> Result<(), String> {
        self.copy_variables.clear();
        let scope_name = format!("func_{}", func.name);
        self.ownership.enter_scope(&scope_name);

        // Registrar parámetros como recursos
        for param in &func.params {
            if is_copy_type(&param.param_type) {
                self.copy_variables.insert(param.name.clone());
            }
            match &param.memory_modifier {
                Some(MemoryModifier::Own) | None => {
                    self.ownership.create_resource(&param.name, &param.name)?;
                }
                Some(MemoryModifier::Borrow) | Some(MemoryModifier::Bmut) => {
                    // Préstamos: se validan en el sitio de uso (modelo simplificado)
                }
            }
        }

        // Verificar cuerpo
        for stmt in &func.body {
            self.check_statement(stmt)?;
        }

        // Al salir del scope, verificar que no haya fugas de préstamos
        self.check_scope_cleanup(&scope_name)?;

        self.borrow_checker.release_scope(&scope_name);
        self.ownership.remove_scope_resources(&scope_name);
        self.ownership.exit_scope();

        Ok(())
    }

    fn check_statement(&mut self, stmt: &Statement) -> Result<(), String> {
        let saved = self.current_pos;
        if let Some(pos) = stmt.position() {
            self.current_pos = Some(pos);
        }
        let result = self.check_statement_inner(stmt);
        if result.is_ok() {
            self.current_pos = saved;
        }
        result
    }

    fn check_statement_inner(&mut self, stmt: &Statement) -> Result<(), String> {
        match stmt {
            Statement::VarDecl(var) => self.check_var_decl(var),

            Statement::Assignment { target, value, .. } => self.check_assignment(target, value),

            Statement::Expression(expr) => self.check_expression(expr),

            Statement::If(if_stmt) => {
                self.check_expression(&if_stmt.condition)?;
                let base_ownership = self.ownership.clone();
                let base_borrows = self.borrow_checker.clone();
                let base_copies = self.copy_variables.clone();
                let mut ownership_paths = Vec::new();
                let mut borrow_paths = Vec::new();
                let mut copy_paths = Vec::new();

                self.check_scoped_block("if_then", &if_stmt.then_block)?;
                if block_can_fall_through(&if_stmt.then_block) {
                    ownership_paths.push(self.ownership.clone());
                    borrow_paths.push(self.borrow_checker.clone());
                    copy_paths.push(self.copy_variables.clone());
                }

                for (elif_cond, elif_block) in &if_stmt.elif_blocks {
                    self.ownership = base_ownership.clone();
                    self.borrow_checker = base_borrows.clone();
                    self.copy_variables = base_copies.clone();
                    self.check_expression(elif_cond)?;
                    self.check_scoped_block("elif", elif_block)?;
                    if block_can_fall_through(elif_block) {
                        ownership_paths.push(self.ownership.clone());
                        borrow_paths.push(self.borrow_checker.clone());
                        copy_paths.push(self.copy_variables.clone());
                    }
                }

                if let Some(else_block) = &if_stmt.else_block {
                    self.ownership = base_ownership.clone();
                    self.borrow_checker = base_borrows.clone();
                    self.copy_variables = base_copies.clone();
                    self.check_scoped_block("if_else", else_block)?;
                    if block_can_fall_through(else_block) {
                        ownership_paths.push(self.ownership.clone());
                        borrow_paths.push(self.borrow_checker.clone());
                        copy_paths.push(self.copy_variables.clone());
                    }
                } else {
                    ownership_paths.push(base_ownership.clone());
                    borrow_paths.push(base_borrows.clone());
                    copy_paths.push(base_copies.clone());
                }

                if ownership_paths.is_empty() {
                    self.ownership = base_ownership;
                    self.borrow_checker = base_borrows;
                    self.copy_variables = base_copies;
                } else {
                    self.ownership = merge_ownership_paths(&ownership_paths);
                    self.borrow_checker = merge_borrow_paths(&borrow_paths);
                    self.copy_variables = merge_copy_paths(&copy_paths);
                }
                Ok(())
            }

            Statement::While(while_stmt) => {
                self.check_expression(&while_stmt.condition)?;

                let while_scope = format!("while_{}", self.scope_counter);
                self.scope_counter += 1;
                self.loop_entry_resources.push(self.active_resources());
                self.ownership.enter_scope(&while_scope);
                for stmt in &while_stmt.body {
                    self.check_statement(stmt)?;
                }
                self.borrow_checker.release_scope(&while_scope);
                self.ownership.remove_scope_resources(&while_scope);
                self.ownership.exit_scope();
                self.loop_entry_resources.pop();

                Ok(())
            }

            Statement::For(for_stmt) => {
                let for_scope = format!("for_{}", self.scope_counter);
                self.scope_counter += 1;
                self.loop_entry_resources.push(self.active_resources());
                self.ownership.enter_scope(&for_scope);

                self.ownership
                    .create_resource(&for_stmt.variable, &for_stmt.variable)?;

                for stmt in &for_stmt.body {
                    self.check_statement(stmt)?;
                }

                self.borrow_checker.release_scope(&for_scope);
                self.ownership.remove_scope_resources(&for_scope);
                self.ownership.exit_scope();
                self.loop_entry_resources.pop();

                Ok(())
            }

            Statement::Match(match_stmt) => {
                self.check_expression(&match_stmt.subject)?;

                for _arm in &match_stmt.arms {
                    let arm_scope = format!("match_arm_{}", self.scope_counter);
                    self.scope_counter += 1;
                    self.ownership.enter_scope(&arm_scope);

                    if let Pattern::Guard(_, guard) = &_arm.pattern {
                        self.check_expression(guard)?;
                    }
                    self.check_expression(&_arm.body)?;

                    self.borrow_checker.release_scope(&arm_scope);
                    self.ownership.remove_scope_resources(&arm_scope);
                    self.ownership.exit_scope();
                }

                Ok(())
            }

            Statement::Return(expr) => {
                if let Some(expr) = expr {
                    self.check_expression(expr)?;
                }
                Ok(())
            }

            Statement::Break | Statement::Continue => Ok(()),

            Statement::Assert(expr) | Statement::Panic(expr) => self.check_expression(expr),
        }
    }

    fn check_var_decl(&mut self, var: &VarDecl) -> Result<(), String> {
        if let Some(init) = &var.initializer {
            self.check_expression(init)?;

            // Si el inicializador es un identificador, es una transferencia de propiedad
            if let Expression::Identifier(source) = init {
                if self.ownership.is_active(source) {
                    let is_copy = var.var_type.as_ref().is_some_and(is_copy_type)
                        || self.copy_variables.contains(source);
                    if is_copy {
                        self.copy_variables.insert(var.name.clone());
                    } else {
                        self.reject_loop_entry_move(source)?;
                        self.ownership.move_resource(source, &var.name)?;
                        return Ok(());
                    }
                }
            }
        }

        if var.var_type.as_ref().is_some_and(is_copy_type) {
            self.copy_variables.insert(var.name.clone());
        }

        // Crear nuevo recurso
        self.ownership.create_resource(&var.name, &var.name)?;

        Ok(())
    }

    fn check_assignment(&mut self, target: &str, value: &Expression) -> Result<(), String> {
        self.check_expression(value)?;

        if !self.ownership.is_active(target) {
            return Err(format!("Variable '{}' no existe o está inactiva", target));
        }

        if let Expression::Identifier(source) = value {
            if self.ownership.is_active(source) {
                if !self.copy_variables.contains(source) && !self.copy_variables.contains(target) {
                    self.reject_loop_entry_move(source)?;
                    self.ownership.move_resource(source, target)?;
                }
            }
        }

        Ok(())
    }

    fn check_expression(&mut self, expr: &Expression) -> Result<(), String> {
        match expr {
            Expression::Literal(_) => Ok(()),

            Expression::Identifier(name) => {
                // Identificadores pueden ser funciones/tipos; solo exigimos actividad si es recurso conocido
                if self.ownership.resources.contains_key(name) && !self.ownership.is_active(name) {
                    return Err(format!(
                        "Variable '{}' no existe o ya fue movida/liberada",
                        name
                    ));
                }
                Ok(())
            }

            Expression::Res => Ok(()),

            Expression::BinaryOp { left, right, .. } => {
                self.check_expression(left)?;
                self.check_expression(right)
            }

            Expression::UnaryOp { operand, .. } => self.check_expression(operand),

            Expression::FunctionCall { name, args } => {
                let mut owned_arguments = Vec::new();
                if let Some(modifiers) = self.function_params.get(name) {
                    let mut borrowed: HashMap<&str, (bool, usize)> = HashMap::new();
                    for (argument, modifier) in args.iter().zip(modifiers) {
                        let is_immutable = modifier == &Some(MemoryModifier::Borrow);
                        let is_mutable = modifier == &Some(MemoryModifier::Bmut);
                        if is_immutable || is_mutable {
                            if let Expression::Identifier(variable) = argument {
                                let entry = borrowed.entry(variable).or_insert((false, 0));
                                entry.0 |= is_mutable;
                                entry.1 += 1;
                            }
                        }
                        if modifier == &Some(MemoryModifier::Own) {
                            if let Expression::Identifier(variable) = argument {
                                owned_arguments.push(variable.as_str());
                            }
                        }
                    }
                    for (variable, (has_mutable, count)) in &borrowed {
                        if *has_mutable && *count > 1 {
                            return Err(format!(
                                "noaDO: '{}' se presta como mutable junto con otro préstamo en la llamada a '{}'",
                                variable, name
                            ));
                        }
                    }
                    for variable in &owned_arguments {
                        if borrowed.contains_key(variable) {
                            return Err(format!(
                                "noaDO: '{}' no puede pasarse como own y borrow en la llamada a '{}'",
                                variable, name
                            ));
                        }
                        if !self.ownership.is_active(variable) {
                            return Err(format!(
                                "noaDO: '{}' ya fue movida/liberada antes de pasarla a '{}'",
                                variable, name
                            ));
                        }
                        self.reject_loop_entry_move(variable)?;
                    }
                }
                for arg in args {
                    self.check_expression(arg)?;
                }
                for (index, variable) in owned_arguments.into_iter().enumerate() {
                    let callee_owner = format!("__call_{}_{}_owner", name, index);
                    self.ownership.move_resource(variable, &callee_owner)?;
                }
                if name == "free" || name.ends_with("_free") {
                    for arg in args {
                        if let Expression::Identifier(variable) = arg {
                            if self.ownership.resources.contains_key(variable) {
                                self.reject_loop_entry_move(variable)?;
                                self.ownership.drop_resource(variable)?;
                            }
                        }
                    }
                }
                Ok(())
            }

            Expression::EnumInit { args, .. } => {
                for argument in args {
                    self.check_expression(argument)?;
                }
                self.transfer_aggregate_resources(args.iter())?;
                Ok(())
            }

            Expression::StructInit { fields, .. } => {
                for (_, expr) in fields {
                    self.check_expression(expr)?;
                }
                self.transfer_aggregate_resources(fields.iter().map(|(_, expr)| expr))?;
                Ok(())
            }

            Expression::FieldAccess { object, .. } => self.check_expression(object),

            Expression::Cast { expr, .. } => self.check_expression(expr),

            Expression::Assign { target, value } => {
                self.check_expression(value)?;
                if let Expression::Identifier(name) = target.as_ref() {
                    if self.ownership.resources.contains_key(name)
                        && !self.ownership.is_active(name)
                    {
                        return Err(format!(
                            "Variable '{}' no existe o ya fue movida/liberada",
                            name
                        ));
                    }
                } else {
                    self.check_expression(target)?;
                }
                Ok(())
            }
        }
    }

    fn check_scope_cleanup(&self, scope_name: &str) -> Result<(), String> {
        // Verificar que no haya préstamos activos al final del scope
        for (resource_name, resource) in &self.ownership.resources {
            if resource.location == scope_name {
                if let super::ownership::ResourceState::Borrowed { .. } = &resource.state {
                    return Err(format!(
                        "Fuga de préstamo: recurso '{}' aún está prestado al final del scope '{}'",
                        resource_name, scope_name
                    ));
                }
            }
        }

        Ok(())
    }

    fn check_scoped_block(&mut self, prefix: &str, statements: &[Statement]) -> Result<(), String> {
        let scope = format!("{}_{}", prefix, self.scope_counter);
        self.scope_counter += 1;
        self.ownership.enter_scope(&scope);
        for statement in statements {
            self.check_statement(statement)?;
        }
        self.borrow_checker.release_scope(&scope);
        self.ownership.remove_scope_resources(&scope);
        self.ownership.exit_scope();
        Ok(())
    }

    fn active_resources(&self) -> HashSet<String> {
        self.ownership
            .resources
            .keys()
            .filter(|name| self.ownership.is_active(name))
            .cloned()
            .collect()
    }

    fn transfer_aggregate_resources<'a>(
        &mut self,
        expressions: impl Iterator<Item = &'a Expression>,
    ) -> Result<(), String> {
        let aggregate_id = self.aggregate_counter;
        self.aggregate_counter += 1;
        for (index, expression) in expressions.enumerate() {
            let Expression::Identifier(source) = expression else {
                continue;
            };
            if self.copy_variables.contains(source)
                || !self.ownership.resources.contains_key(source)
            {
                continue;
            }
            self.reject_loop_entry_move(source)?;
            let owner = format!("\0aggregate_{aggregate_id}_{index}");
            self.ownership.move_resource(source, &owner)?;
        }
        Ok(())
    }

    fn reject_loop_entry_move(&self, variable: &str) -> Result<(), String> {
        if self
            .loop_entry_resources
            .iter()
            .any(|resources| resources.contains(variable))
        {
            return Err(format!(
                "noaDO: no se puede mover o liberar '{}' dentro de un bucle porque podría repetirse",
                variable
            ));
        }
        Ok(())
    }
}

fn merge_ownership_paths(paths: &[OwnershipTracker]) -> OwnershipTracker {
    let mut merged = paths[0].clone();
    merged.resources.retain(|name, resource| {
        let states = paths
            .iter()
            .filter_map(|path| path.resources.get(name))
            .collect::<Vec<_>>();
        if states.len() != paths.len() {
            return false;
        }
        if states.iter().any(|other| other.state != resource.state) {
            resource.state = ResourceState::Moved;
        }
        true
    });
    merged
}

fn block_can_fall_through(statements: &[Statement]) -> bool {
    !statements.iter().any(statement_terminates)
}

fn statement_terminates(statement: &Statement) -> bool {
    match statement {
        Statement::Return(_) | Statement::Panic(_) => true,
        Statement::If(if_statement) => {
            if_statement
                .else_block
                .as_ref()
                .is_some_and(|else_block| !block_can_fall_through(else_block))
                && !block_can_fall_through(&if_statement.then_block)
                && if_statement
                    .elif_blocks
                    .iter()
                    .all(|(_, block)| !block_can_fall_through(block))
        }
        _ => false,
    }
}

fn merge_borrow_paths(paths: &[BorrowChecker]) -> BorrowChecker {
    let mut merged = paths[0].clone();
    merged.active_borrows.retain(|name, borrows| {
        paths
            .iter()
            .all(|path| path.active_borrows.get(name) == Some(borrows))
    });
    merged
}

fn merge_copy_paths(paths: &[HashSet<String>]) -> HashSet<String> {
    let mut merged = paths[0].clone();
    merged.retain(|name| paths.iter().all(|path| path.contains(name)));
    merged
}

fn is_copy_type(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Int | Type::I64 | Type::U64 | Type::I32 | Type::U32 | Type::Float | Type::Bool
    )
}

#[cfg(test)]
mod tests {
    use super::NaodoChecker;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn check(source: &str) -> Result<(), String> {
        let mut parser = Parser::new(Lexer::new(source));
        let program = parser.parse_program()?;
        NaodoChecker::new().check_program(&program)
    }

    #[test]
    fn own_argument_moves_only_after_the_call_arguments_are_checked() {
        assert!(check(
            "fn take(own item: string) {} fn main() { var item: string = \"x\"; take(item); }"
        )
        .is_ok());
    }

    #[test]
    fn own_argument_cannot_be_used_twice() {
        assert!(check(
            "fn take(own item: string) {} fn main() { var item: string = \"x\"; take(item); take(item); }"
        )
        .is_err());
    }

    #[test]
    fn moving_a_loop_entry_resource_is_rejected() {
        let result = check(
            "fn take(own item: string) {} fn main() { var item: string = \"x\"; while true { take(item); } }",
        );
        assert!(result.unwrap_err().contains("dentro de un bucle"));
    }

    #[test]
    fn a_fresh_resource_can_be_moved_inside_a_loop() {
        assert!(check(
            "fn take(own item: string) {} fn main() { while true { var item: string = \"x\"; take(item); break; } }"
        )
        .is_ok());
    }

    #[test]
    fn mutually_exclusive_branches_can_each_move_the_same_resource() {
        assert!(check(
            "fn take(own item: string) {} fn main() { var condition: bool = true; var item: string = \"x\"; if condition { take(item); } else { take(item); } }"
        )
        .is_ok());
    }

    #[test]
    fn a_move_in_only_one_branch_is_inactive_after_the_join() {
        let result = check(
            "fn take(own item: string) {} fn main() { var condition: bool = true; var item: string = \"x\"; if condition { take(item); } else {} take(item); }",
        );
        assert!(result.unwrap_err().contains("ya fue movida/liberada"));
    }

    #[test]
    fn returning_branch_is_excluded_from_the_ownership_join() {
        assert!(check(
            "fn take(own item: string) {} fn main() { var condition: bool = true; var item: string = \"x\"; if condition { take(item); return; } take(item); }"
        )
        .is_ok());
    }
}
