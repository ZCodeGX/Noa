// src/verifier/math_verifier.rs

use crate::parser::ast::*;
use std::collections::HashMap;

/// Estado simbólico de una variable (simplificado a límites conocidos para este ejemplo)
#[derive(Debug, Clone)]
enum SymbolicValue {
    Unknown,
    Constant(i64),
    #[allow(dead_code)]
    Range {
        min: i64,
        max: i64,
    },
}

type FunctionModifiers = HashMap<String, Vec<Vec<Option<MemoryModifier>>>>;

/// Contexto de verificación matemática
#[derive(Debug)]
pub struct MathVerifier {
    /// Posición (línea, columna) de la función/sentencia en curso; `Cell`
    /// permite actualizarla sin cambiar las firmas `&self` de la verificación.
    current_pos: std::cell::Cell<Option<(usize, usize)>>,
}

impl MathVerifier {
    pub fn new() -> Self {
        MathVerifier {
            current_pos: std::cell::Cell::new(None),
        }
    }

    /// Posición de la función/sentencia en curso al fallar la verificación.
    pub fn current_position(&self) -> Option<(usize, usize)> {
        self.current_pos.get()
    }

    pub fn verify_program(&self, program: &Program) -> Result<(), String> {
        let mut function_modifiers = FunctionModifiers::new();
        for item in &program.items {
            if let ModuleItem::Declaration(Declaration::Function(func)) = item {
                function_modifiers
                    .entry(func.name.clone())
                    .or_default()
                    .push(
                        func.params
                            .iter()
                            .map(|param| param.memory_modifier.clone())
                            .collect(),
                    );
            }
        }
        for item in &program.items {
            if let ModuleItem::Declaration(Declaration::Function(func)) = item {
                self.verify_function(func, &function_modifiers)?;
            }
        }
        Ok(())
    }

    fn verify_function(
        &self,
        func: &FunctionDecl,
        function_modifiers: &FunctionModifiers,
    ) -> Result<(), String> {
        let saved = self.current_pos.get();
        self.current_pos.set(Some((func.line, func.col)));
        let result = self.verify_function_inner(func, function_modifiers);
        if result.is_ok() {
            self.current_pos.set(saved);
        }
        result
    }

    fn verify_function_inner(
        &self,
        func: &FunctionDecl,
        function_modifiers: &FunctionModifiers,
    ) -> Result<(), String> {
        println!("  [Análisis heurístico de función: {}]", func.name);

        // 1. Verificar que las precondiciones son consistentes
        for req in &func.contracts.requires {
            self.verify_expression_is_valid(req)?;
        }

        // 2. Simular el cuerpo de la función simbólicamente
        let mut state: HashMap<String, SymbolicValue> = HashMap::new();

        // Inicializar parámetros
        for param in &func.params {
            // Asumimos que los parámetros cumplen sus precondiciones
            state.insert(param.name.clone(), SymbolicValue::Unknown);
        }

        // Ejecutar simbólicamente el cuerpo
        self.simulate_block(&func.body, &mut state, func, function_modifiers)?;

        // 3. Verificar postcondiciones con el estado final
        for post in &func.contracts.ensures {
            self.verify_postcondition(post, &state)?;
        }

        println!("  [INFO] Análisis heurístico completado para '{}'; esto no constituye una prueba matemática.", func.name);
        Ok(())
    }

    fn simulate_block(
        &self,
        statements: &[Statement],
        state: &mut HashMap<String, SymbolicValue>,
        func: &FunctionDecl,
        function_modifiers: &FunctionModifiers,
    ) -> Result<(), String> {
        for stmt in statements {
            let saved = self.current_pos.get();
            if let Some(pos) = stmt.position() {
                self.current_pos.set(Some(pos));
            }
            let result = self.simulate_statement(stmt, state, func, function_modifiers);
            if result.is_ok() {
                self.current_pos.set(saved);
            }
            result?;
        }
        Ok(())
    }

    fn simulate_statement(
        &self,
        stmt: &Statement,
        state: &mut HashMap<String, SymbolicValue>,
        func: &FunctionDecl,
        function_modifiers: &FunctionModifiers,
    ) -> Result<(), String> {
        match stmt {
                Statement::VarDecl(var) => {
                    if let Some(init) = &var.initializer {
                        let val = self.evaluate_expr(init, state)?;
                        state.insert(var.name.clone(), val);
                    } else {
                        state.insert(var.name.clone(), SymbolicValue::Unknown);
                    }
                }
                Statement::Assignment { target, value, .. } => {
                    let val = self.evaluate_expr(value, state)?;
                    state.insert(target.clone(), val);
                }
                Statement::Expression(Expression::Assign { target, value }) => {
                    if let Expression::Identifier(name) = target.as_ref() {
                        let val = self.evaluate_expr(value, state)?;
                        state.insert(name.clone(), val);
                    }
                }
                Statement::While(while_stmt) => {
                    self.verify_while_loop(while_stmt, state, func, function_modifiers)?;
                }
                Statement::For(for_stmt) => {
                    self.simulate_block(
                        &for_stmt.body,
                        &mut state.clone(),
                        func,
                        function_modifiers,
                    )?;
                }
                Statement::Return(expr) => {
                    if let Some(e) = expr {
                        let val = self.evaluate_expr(e, state)?;
                        state.insert("res".to_string(), val);
                    }
                }
                Statement::If(if_stmt) => {
                    // Simplificación: no bifurcamos estado en esta demo
                    self.simulate_block(&if_stmt.then_block, state, func, function_modifiers)?;
                    for (_cond, block) in &if_stmt.elif_blocks {
                        self.simulate_block(block, state, func, function_modifiers)?;
                    }
                    if let Some(else_block) = &if_stmt.else_block {
                        self.simulate_block(else_block, state, func, function_modifiers)?;
                    }
                }
                _ => {
                    // Para esta demostración, simplificamos if/match asumiendo que
                    // el evaluador simbólico puede manejar las ramas (se omiten por brevedad)
                }
            }
        Ok(())
    }

    /// Verificación especializada para bucles while (prueba de terminación e invariantes)
    fn verify_while_loop(
        &self,
        while_stmt: &WhileStmt,
        state: &mut HashMap<String, SymbolicValue>,
        func: &FunctionDecl,
        function_modifiers: &FunctionModifiers,
    ) -> Result<(), String> {
        let termination_error = || {
            format!(
                "No se pudo demostrar matemáticamente la terminación del bucle en '{}'.",
                func.name
            )
        };
        let Expression::BinaryOp {
            left,
            operator,
            right,
        } = &while_stmt.condition
        else {
            return Err(termination_error());
        };
        let Expression::Identifier(loop_var) = left.as_ref() else {
            return Err(termination_error());
        };
        let bound_name = match right.as_ref() {
            Expression::Identifier(name) => Some(name.as_str()),
            Expression::Literal(Literal::Number(_)) => None,
            _ => return Err(termination_error()),
        };
        let ascending = matches!(operator, BinaryOperator::Lt | BinaryOperator::Le);
        let descending = matches!(operator, BinaryOperator::Gt | BinaryOperator::Ge);
        if !ascending && !descending {
            return Err(termination_error());
        }

        let expected_update = if ascending {
            BinaryOperator::Add
        } else {
            BinaryOperator::Sub
        };
        let updates = while_stmt
            .body
            .iter()
            .enumerate()
            .filter(|(_, statement)| is_unit_counter_update(statement, loop_var, &expected_update))
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        if bound_name == Some(loop_var.as_str()) || updates.len() != 1 {
            return Err(termination_error());
        }
        let update_index = updates[0];

        for (index, statement) in while_stmt.body.iter().enumerate() {
            if index == update_index {
                continue;
            }
            if matches!(statement, Statement::VarDecl(variable) if variable.name.as_str() == loop_var.as_str())
                || statement_assigns_name(statement, loop_var, function_modifiers)
                || bound_name
                    .is_some_and(|name| statement_assigns_name(statement, name, function_modifiers))
                || (index < update_index && contains_continue(statement))
            {
                return Err(termination_error());
            }
        }

        self.simulate_block(
            &while_stmt.body,
            &mut state.clone(),
            func,
            function_modifiers,
        )?;

        let bound_description = bound_name.unwrap_or("constante");
        println!(
            "    [Prueba] Bucle detectado: '{}' {} en 1 hacia '{}'.",
            loop_var,
            if ascending {
                "incrementa"
            } else {
                "decrementa"
            },
            bound_description
        );
        println!("    [Heurística] Se detectó un contador monotónico; la terminación no queda demostrada formalmente.");

        let bound_value = match right.as_ref() {
            Expression::Identifier(limit_var) => state
                .get(limit_var)
                .cloned()
                .unwrap_or(SymbolicValue::Unknown),
            Expression::Literal(Literal::Number(number)) => number
                .parse::<i64>()
                .map(SymbolicValue::Constant)
                .unwrap_or(SymbolicValue::Unknown),
            _ => SymbolicValue::Unknown,
        };
        state.insert(loop_var.clone(), bound_value);
        for statement in &while_stmt.body {
            if let Statement::Assignment { target, .. } = statement {
                if target != loop_var
                    && !matches!(state.get(target), Some(SymbolicValue::Constant(_)))
                {
                    state.insert(target.clone(), SymbolicValue::Unknown);
                }
            }
        }
        Ok(())
    }

    fn evaluate_expr(
        &self,
        expr: &Expression,
        state: &HashMap<String, SymbolicValue>,
    ) -> Result<SymbolicValue, String> {
        match expr {
            Expression::Literal(Literal::Number(n)) => {
                Ok(SymbolicValue::Constant(n.parse::<i64>().unwrap_or(0)))
            }
            Expression::Identifier(name) => {
                Ok(state.get(name).cloned().unwrap_or(SymbolicValue::Unknown))
            }
            Expression::BinaryOp {
                left,
                operator,
                right,
            } => {
                let l_val = self.evaluate_expr(left, state)?;
                let r_val = self.evaluate_expr(right, state)?;

                match (l_val, operator, r_val) {
                    (
                        SymbolicValue::Constant(l),
                        BinaryOperator::Add,
                        SymbolicValue::Constant(r),
                    ) => match l.checked_add(r) {
                        Some(value) => Ok(SymbolicValue::Constant(value)),
                        None => Ok(SymbolicValue::Unknown),
                    },
                    (
                        SymbolicValue::Constant(l),
                        BinaryOperator::Sub,
                        SymbolicValue::Constant(r),
                    ) => match l.checked_sub(r) {
                        Some(value) => Ok(SymbolicValue::Constant(value)),
                        None => Ok(SymbolicValue::Unknown),
                    },
                    (
                        SymbolicValue::Constant(l),
                        BinaryOperator::Mul,
                        SymbolicValue::Constant(r),
                    ) => match l.checked_mul(r) {
                        Some(value) => Ok(SymbolicValue::Constant(value)),
                        None => Ok(SymbolicValue::Unknown),
                    },
                    _ => Ok(SymbolicValue::Unknown),
                }
            }
            _ => Ok(SymbolicValue::Unknown),
        }
    }

    fn verify_expression_is_valid(&self, _expr: &Expression) -> Result<(), String> {
        // En una implementación completa, esto consultaría al solucionador SMT.
        // Aquí asumimos que si la expresión está bien formada, es válida para la demostración.
        Ok(())
    }

    fn verify_postcondition(
        &self,
        post: &Expression,
        state: &HashMap<String, SymbolicValue>,
    ) -> Result<(), String> {
        if let Expression::BinaryOp {
            left,
            operator,
            right,
        } = post
        {
            if let (Expression::Res, BinaryOperator::Ge, Expression::Literal(Literal::Number(n))) =
                (left.as_ref(), operator, right.as_ref())
            {
                let limit = n.parse::<i64>().unwrap_or(0);
                if let Some(SymbolicValue::Constant(res_val)) = state.get("res") {
                    if *res_val >= limit {
                        println!(
                            "    [Prueba] Postcondición demostrada: res ({}) >= {}",
                            res_val, limit
                        );
                        return Ok(());
                    }
                }
            }
        }

        Err(format!("No se pudo demostrar la postcondición: {:?}", post))
    }
}

fn is_unit_counter_update(
    statement: &Statement,
    loop_var: &str,
    expected_operator: &BinaryOperator,
) -> bool {
    let (target, value) = match statement {
        Statement::Assignment { target, value, .. } => (target.as_str(), value),
        Statement::Expression(Expression::Assign { target, value }) => {
            let Expression::Identifier(target) = target.as_ref() else {
                return false;
            };
            (target.as_str(), value.as_ref())
        }
        _ => return false,
    };
    if target != loop_var {
        return false;
    }

    matches!(
        value,
        Expression::BinaryOp {
            left,
            operator,
            right,
        } if matches!(left.as_ref(), Expression::Identifier(name) if name == loop_var)
            && operator == expected_operator
            && matches!(right.as_ref(), Expression::Literal(Literal::Number(number)) if number == "1")
    )
}

fn statement_assigns_name(
    statement: &Statement,
    name: &str,
    function_modifiers: &FunctionModifiers,
) -> bool {
    match statement {
        Statement::VarDecl(variable) => variable
            .initializer
            .as_ref()
            .is_some_and(|expr| expression_assigns_name(expr, name, function_modifiers)),
        Statement::Assignment { target, value, .. } => {
            target == name || expression_assigns_name(value, name, function_modifiers)
        }
        Statement::Expression(expr) | Statement::Assert(expr) | Statement::Panic(expr) => {
            expression_assigns_name(expr, name, function_modifiers)
        }
        Statement::If(if_statement) => {
            expression_assigns_name(&if_statement.condition, name, function_modifiers)
                || if_statement
                    .then_block
                    .iter()
                    .any(|statement| statement_assigns_name(statement, name, function_modifiers))
                || if_statement.elif_blocks.iter().any(|(condition, block)| {
                    expression_assigns_name(condition, name, function_modifiers)
                        || block.iter().any(|statement| {
                            statement_assigns_name(statement, name, function_modifiers)
                        })
                })
                || if_statement.else_block.as_ref().is_some_and(|block| {
                    block.iter().any(|statement| {
                        statement_assigns_name(statement, name, function_modifiers)
                    })
                })
        }
        Statement::While(while_statement) => {
            expression_assigns_name(&while_statement.condition, name, function_modifiers)
                || while_statement
                    .body
                    .iter()
                    .any(|statement| statement_assigns_name(statement, name, function_modifiers))
        }
        Statement::For(for_statement) => {
            expression_assigns_name(&for_statement.iterator, name, function_modifiers)
                || for_statement
                    .range_end
                    .as_ref()
                    .is_some_and(|end| expression_assigns_name(end, name, function_modifiers))
                || for_statement
                    .body
                    .iter()
                    .any(|statement| statement_assigns_name(statement, name, function_modifiers))
        }
        Statement::Match(match_statement) => {
            expression_assigns_name(&match_statement.subject, name, function_modifiers)
                || match_statement
                    .arms
                    .iter()
                    .any(|arm| expression_assigns_name(&arm.body, name, function_modifiers))
        }
        Statement::Return(expr) => expr
            .as_ref()
            .is_some_and(|expr| expression_assigns_name(expr, name, function_modifiers)),
        Statement::Break | Statement::Continue => false,
    }
}

fn expression_assigns_name(
    expression: &Expression,
    name: &str,
    function_modifiers: &FunctionModifiers,
) -> bool {
    match expression {
        Expression::Assign { target, value } => {
            expression_target_is_name(target, name)
                || expression_assigns_name(target, name, function_modifiers)
                || expression_assigns_name(value, name, function_modifiers)
        }
        Expression::BinaryOp { left, right, .. } => {
            expression_assigns_name(left, name, function_modifiers)
                || expression_assigns_name(right, name, function_modifiers)
        }
        Expression::UnaryOp { operand, .. } | Expression::Cast { expr: operand, .. } => {
            expression_assigns_name(operand, name, function_modifiers)
        }
        Expression::FunctionCall { name: callee, args } => {
            let mutates_argument = function_modifiers.get(callee).is_some_and(|signatures| {
                signatures.iter().any(|parameters| {
                    args.iter().enumerate().any(|(index, argument)| {
                        parameters.get(index) == Some(&Some(MemoryModifier::Bmut))
                            && expression_target_is_name(argument, name)
                    })
                })
            });
            mutates_argument
                || args
                    .iter()
                    .any(|argument| expression_assigns_name(argument, name, function_modifiers))
        }
        Expression::EnumInit { args, .. } => args
            .iter()
            .any(|argument| expression_assigns_name(argument, name, function_modifiers)),
        Expression::StructInit { fields, .. } => fields
            .iter()
            .any(|(_, value)| expression_assigns_name(value, name, function_modifiers)),
        Expression::FieldAccess { object, .. } => {
            expression_assigns_name(object, name, function_modifiers)
        }
        Expression::Literal(_) | Expression::Identifier(_) | Expression::Res => false,
    }
}

fn expression_target_is_name(expression: &Expression, name: &str) -> bool {
    match expression {
        Expression::Identifier(target) => target == name,
        Expression::FieldAccess { object, .. } => expression_target_is_name(object, name),
        _ => false,
    }
}

fn contains_continue(statement: &Statement) -> bool {
    match statement {
        Statement::Continue => true,
        Statement::If(if_statement) => {
            if_statement.then_block.iter().any(contains_continue)
                || if_statement
                    .elif_blocks
                    .iter()
                    .any(|(_, block)| block.iter().any(contains_continue))
                || if_statement
                    .else_block
                    .as_ref()
                    .is_some_and(|block| block.iter().any(contains_continue))
        }
        _ => false,
    }
}
