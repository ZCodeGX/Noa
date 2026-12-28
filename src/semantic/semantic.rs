// src/semantic/semantic.rs

use super::symbol_table::{Symbol, SymbolTable};
use super::type_checker::{integer_literal_fits_type, is_integer_literal_expression, TypeChecker};
use crate::parser::ast::*;

pub struct SemanticAnalyzer {
    pub symbols: SymbolTable,
    current_return_type: Option<Type>,
    /// Posición (línea, columna) de la sentencia/declaración que se está
    /// verificando; se usa para localizar el error en el código fuente.
    current_pos: Option<(usize, usize)>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        SemanticAnalyzer {
            symbols: SymbolTable::new(),
            current_return_type: None,
            current_pos: None,
        }
    }

    /// Posición de la sentencia/declaración en curso al fallar la verificación.
    pub fn current_position(&self) -> Option<(usize, usize)> {
        self.current_pos
    }

    pub fn analyze(&mut self, program: &Program) -> Result<(), String> {
        // Primera pasada: registrar todas las declaraciones (hoisting)
        for item in &program.items {
            self.register_declaration(item)?;
        }

        // Segunda pasada: verificar cuerpos de funciones y statements
        for item in &program.items {
            self.verify_declaration(item)?;
        }

        Ok(())
    }

    fn register_declaration(&mut self, item: &ModuleItem) -> Result<(), String> {
        if let ModuleItem::Declaration(decl) = item {
            self.current_pos = Some(decl.position());
        }
        match item {
            ModuleItem::Declaration(decl) => match decl {
                Declaration::Function(func) => {
                    let params: Vec<(String, Type, Option<MemoryModifier>)> = func
                        .params
                        .iter()
                        .map(|p| {
                            (
                                p.name.clone(),
                                p.param_type.clone(),
                                p.memory_modifier.clone(),
                            )
                        })
                        .collect();

                    self.symbols.define(
                        func.name.clone(),
                        Symbol::Function {
                            params,
                            return_type: func.return_type.clone(),
                            is_variadic: func.is_variadic,
                        },
                    )?;
                }
                Declaration::Struct(s) => {
                    let fields: Vec<(String, Type, bool)> = s
                        .fields
                        .iter()
                        .map(|f| (f.name.clone(), f.field_type.clone(), f.public))
                        .collect();

                    self.symbols
                        .define(s.name.clone(), Symbol::Struct { fields })?;
                }
                Declaration::Enum(e) => {
                    let variants: Vec<(String, Vec<Type>)> = e
                        .variants
                        .iter()
                        .map(|v| (v.name.clone(), v.fields.clone()))
                        .collect();

                    self.symbols
                        .define(e.name.clone(), Symbol::Enum { variants })?;
                }
                Declaration::Variable(_) => {
                    // Variables globales: se verifican en segunda pasada
                }
                Declaration::Constant(_) => {}
            },
            ModuleItem::Import(_) => {
                // Las importaciones se manejarán cuando implementemos módulos
            }
        }
        Ok(())
    }

    fn verify_declaration(&mut self, item: &ModuleItem) -> Result<(), String> {
        let saved = self.current_pos;
        if let ModuleItem::Declaration(decl) = item {
            self.current_pos = Some(decl.position());
        }
        let result = self.verify_declaration_inner(item);
        if result.is_ok() {
            self.current_pos = saved;
        }
        result
    }

    fn verify_declaration_inner(&mut self, item: &ModuleItem) -> Result<(), String> {
        match item {
            ModuleItem::Declaration(decl) => match decl {
                Declaration::Function(func) => self.verify_function(func),
                Declaration::Variable(var) => self.verify_var_decl(var),
                Declaration::Constant(_) => Ok(()),
                Declaration::Struct(structure) => self.verify_struct_fields(structure),
                Declaration::Enum(enumeration) => self.verify_enum_variants(enumeration),
            },
            ModuleItem::Import(_) => Ok(()),
        }
    }

    fn verify_struct_fields(&self, structure: &StructDecl) -> Result<(), String> {
        let mut names = std::collections::HashSet::new();
        for field in &structure.fields {
            if !names.insert(field.name.as_str()) {
                return Err(format!(
                    "Campo '{}' duplicado en struct '{}'",
                    field.name, structure.name
                ));
            }
            self.verify_declared_type(&field.field_type)?;
        }
        Ok(())
    }

    fn verify_enum_variants(&self, enumeration: &EnumDecl) -> Result<(), String> {
        let mut names = std::collections::HashSet::new();
        for variant in &enumeration.variants {
            if !names.insert(variant.name.as_str()) {
                return Err(format!(
                    "Variante '{}' duplicada en enum '{}'",
                    variant.name, enumeration.name
                ));
            }
            for field_type in &variant.fields {
                self.verify_declared_type(field_type)?;
            }
        }
        Ok(())
    }

    fn verify_declared_type(&self, ty: &Type) -> Result<(), String> {
        if let Type::Custom(name) = ty {
            if !matches!(
                self.symbols.lookup(name),
                Some(Symbol::Struct { .. } | Symbol::Enum { .. })
            ) {
                return Err(format!("Tipo compuesto '{}' no definido", name));
            }
        }
        Ok(())
    }

    fn verify_function(&mut self, func: &FunctionDecl) -> Result<(), String> {
        if func.is_extern {
            return Ok(());
        }
        self.symbols.enter_scope();

        // Registrar parámetros en el scope de la función
        for param in &func.params {
            self.symbols.define(
                param.name.clone(),
                Symbol::Variable {
                    var_type: param.param_type.clone(),
                    mutable: false,
                },
            )?;
        }

        // Verificar contratos
        self.verify_contracts(&func.contracts, func.return_type.as_ref())?;

        // Verificar cuerpo
        self.current_return_type = func.return_type.clone();
        for stmt in &func.body {
            self.verify_statement(stmt)?;
        }
        self.current_return_type = None;

        self.symbols.exit_scope();
        Ok(())
    }

    fn verify_contracts(
        &mut self,
        contracts: &Contracts,
        return_type: Option<&Type>,
    ) -> Result<(), String> {
        for req in &contracts.requires {
            let mut type_checker = TypeChecker::new(&mut self.symbols);
            let req_type = type_checker.check_expression(req)?;
            if req_type != Type::Bool {
                return Err(format!("Pre-condición debe ser bool, no {:?}", req_type));
            }
        }

        for post in &contracts.ensures {
            let post_type = self.check_post_expression(post, return_type)?;
            if post_type != Type::Bool {
                return Err(format!("Post-condición debe ser bool, no {:?}", post_type));
            }
        }

        Ok(())
    }

    fn check_post_expression(
        &mut self,
        expr: &Expression,
        return_type: Option<&Type>,
    ) -> Result<Type, String> {
        match expr {
            Expression::Res => return_type
                .cloned()
                .ok_or_else(|| "'res' usado en función sin tipo de retorno".to_string()),
            Expression::BinaryOp {
                left,
                operator,
                right,
            } => {
                let left_type = self.check_post_expression(left, return_type)?;
                let right_type = self.check_post_expression(right, return_type)?;
                let type_checker = TypeChecker::new(&mut self.symbols);
                type_checker.check_binary_op(&left_type, operator, &right_type)
            }
            Expression::UnaryOp { operator, operand } => {
                let operand_type = self.check_post_expression(operand, return_type)?;
                match operator {
                    UnaryOperator::Not => {
                        if operand_type != Type::Bool {
                            return Err(format!(
                                "Operador 'not' requiere bool, no {:?}",
                                operand_type
                            ));
                        }
                        Ok(Type::Bool)
                    }
                    UnaryOperator::Neg => Ok(operand_type),
                }
            }
            _ => {
                let mut type_checker = TypeChecker::new(&mut self.symbols);
                type_checker.check_expression(expr)
            }
        }
    }

    fn verify_statement(&mut self, stmt: &Statement) -> Result<(), String> {
        let saved = self.current_pos;
        if let Some(pos) = stmt.position() {
            self.current_pos = Some(pos);
        }
        let result = self.verify_statement_inner(stmt);
        if result.is_ok() {
            self.current_pos = saved;
        }
        result
    }

    fn verify_statement_inner(&mut self, stmt: &Statement) -> Result<(), String> {
        match stmt {
            Statement::VarDecl(var) => self.verify_var_decl(var),

            Statement::Assignment { target, value, .. } => {
                let (target_type, mutable) = match self.symbols.lookup(target) {
                    Some(Symbol::Variable { var_type, mutable }) => (var_type.clone(), *mutable),
                    Some(_) => return Err(format!("'{}' no es una variable asignable", target)),
                    None => return Err(format!("Variable '{}' no definida", target)),
                };
                if !mutable {
                    return Err(format!(
                        "No se puede asignar a variable inmutable '{}'",
                        target
                    ));
                }
                let mut type_checker = TypeChecker::new(&mut self.symbols);
                let value_type = if integer_literal_fits_type(value, &target_type) {
                    target_type.clone()
                } else {
                    type_checker.check_expression(value)?
                };
                if target_type != value_type {
                    return Err(format!(
                        "Asignación incompatible: {:?} = {:?}",
                        target_type, value_type
                    ));
                }
                Ok(())
            }

            Statement::Expression(Expression::Assign { target, value }) => {
                if let Expression::Identifier(name) = target.as_ref() {
                    if !matches!(
                        self.symbols.lookup(name),
                        Some(Symbol::Variable { mutable: true, .. })
                    ) {
                        return Err(format!(
                            "No se puede asignar a variable inmutable '{}'",
                            name
                        ));
                    }
                } else if let Expression::FieldAccess { object, .. } = target.as_ref() {
                    let mut root = object.as_ref();
                    while let Expression::FieldAccess { object, .. } = root {
                        root = object;
                    }
                    if let Expression::Identifier(name) = root {
                        if !matches!(
                            self.symbols.lookup(name),
                            Some(Symbol::Variable { mutable: true, .. })
                        ) {
                            return Err(format!(
                                "No se puede modificar un campo de variable inmutable '{}'",
                                name
                            ));
                        }
                    }
                }
                let mut type_checker = TypeChecker::new(&mut self.symbols);
                let target_type = type_checker.check_expression(target)?;
                let value_type = if integer_literal_fits_type(value, &target_type) {
                    target_type.clone()
                } else {
                    type_checker.check_expression(value)?
                };
                if target_type != value_type {
                    return Err(format!(
                        "Asignación incompatible: {:?} = {:?}",
                        target_type, value_type
                    ));
                }
                Ok(())
            }

            Statement::Expression(expr) => {
                let mut type_checker = TypeChecker::new(&mut self.symbols);
                type_checker.check_expression(expr)?;
                Ok(())
            }

            Statement::If(if_stmt) => {
                {
                    let mut type_checker = TypeChecker::new(&mut self.symbols);
                    let cond_type = type_checker.check_expression(&if_stmt.condition)?;
                    if cond_type != Type::Bool {
                        return Err(format!("Condición if debe ser bool, no {:?}", cond_type));
                    }
                }

                self.symbols.enter_scope();
                for stmt in &if_stmt.then_block {
                    self.verify_statement(stmt)?;
                }
                self.symbols.exit_scope();

                for (elif_cond, elif_block) in &if_stmt.elif_blocks {
                    {
                        let mut type_checker = TypeChecker::new(&mut self.symbols);
                        let elif_type = type_checker.check_expression(elif_cond)?;
                        if elif_type != Type::Bool {
                            return Err(format!(
                                "Condición elif debe ser bool, no {:?}",
                                elif_type
                            ));
                        }
                    }

                    self.symbols.enter_scope();
                    for stmt in elif_block {
                        self.verify_statement(stmt)?;
                    }
                    self.symbols.exit_scope();
                }

                if let Some(else_block) = &if_stmt.else_block {
                    self.symbols.enter_scope();
                    for stmt in else_block {
                        self.verify_statement(stmt)?;
                    }
                    self.symbols.exit_scope();
                }

                Ok(())
            }

            Statement::While(while_stmt) => {
                {
                    let mut type_checker = TypeChecker::new(&mut self.symbols);
                    let cond_type = type_checker.check_expression(&while_stmt.condition)?;
                    if cond_type != Type::Bool {
                        return Err(format!("Condición while debe ser bool, no {:?}", cond_type));
                    }
                }

                self.symbols.enter_scope();
                for stmt in &while_stmt.body {
                    self.verify_statement(stmt)?;
                }
                self.symbols.exit_scope();

                Ok(())
            }

            Statement::For(for_stmt) => {
                let start_type = {
                    let mut type_checker = TypeChecker::new(&mut self.symbols);
                    type_checker.check_expression(&for_stmt.iterator)?
                };
                let end_type = if let Some(end) = &for_stmt.range_end {
                    let mut type_checker = TypeChecker::new(&mut self.symbols);
                    Some(type_checker.check_expression(end)?)
                } else {
                    None
                };
                if !matches!(
                    &start_type,
                    Type::Int | Type::I64 | Type::I32 | Type::U64 | Type::U32
                ) || end_type.as_ref().is_some_and(|ty| ty != &start_type)
                {
                    return Err("El rango de `for` requiere límites enteros del mismo tipo".into());
                }
                self.symbols.enter_scope();

                self.symbols.define(
                    for_stmt.variable.clone(),
                    Symbol::Variable {
                        var_type: start_type,
                        mutable: false,
                    },
                )?;

                for stmt in &for_stmt.body {
                    self.verify_statement(stmt)?;
                }

                self.symbols.exit_scope();
                Ok(())
            }

            Statement::Match(match_stmt) => {
                let subject_type = {
                    let mut type_checker = TypeChecker::new(&mut self.symbols);
                    type_checker.check_expression(&match_stmt.subject)?
                };
                let enum_variants = match &subject_type {
                    Type::Custom(enum_name) => match self.symbols.lookup(enum_name) {
                        Some(Symbol::Enum { variants }) => Some(variants.clone()),
                        _ => None,
                    },
                    _ => None,
                };
                let mut covered_variants = std::collections::HashSet::new();
                let mut has_catch_all = false;

                for arm in &match_stmt.arms {
                    self.symbols.enter_scope();
                    match &arm.pattern {
                        Pattern::Variant {
                            enum_name,
                            name,
                            bindings,
                        } => {
                            let Some(variants) = &enum_variants else {
                                return Err("Patrones de variante requieren un valor enum".into());
                            };
                            if !matches!(
                                &subject_type,
                                Type::Custom(subject_enum) if subject_enum == enum_name
                            ) {
                                return Err(format!(
                                    "El patrón '{}::{}' no coincide con el tipo {:?}",
                                    enum_name, name, subject_type
                                ));
                            }
                            let Some((_, fields)) =
                                variants.iter().find(|(variant, _)| variant == name)
                            else {
                                return Err(format!("Variante enum desconocida '{}'", name));
                            };
                            if !covered_variants.insert(name.clone()) {
                                return Err(format!("Variante '{}' repetida en match", name));
                            }
                            if fields.len() != bindings.len() {
                                return Err(format!(
                                    "Variante '{}' espera {} bindings, recibió {}",
                                    name,
                                    fields.len(),
                                    bindings.len()
                                ));
                            }
                            for (binding, field_type) in bindings.iter().zip(fields) {
                                self.symbols.define(
                                    binding.clone(),
                                    Symbol::Variable {
                                        var_type: field_type.clone(),
                                        mutable: false,
                                    },
                                )?;
                            }
                        }
                        Pattern::Identifier(binding) => {
                            has_catch_all = true;
                            self.symbols.define(
                                binding.clone(),
                                Symbol::Variable {
                                    var_type: subject_type.clone(),
                                    mutable: false,
                                },
                            )?;
                        }
                        Pattern::Guard(binding, guard) => {
                            self.symbols.define(
                                binding.clone(),
                                Symbol::Variable {
                                    var_type: subject_type.clone(),
                                    mutable: false,
                                },
                            )?;
                            let mut type_checker = TypeChecker::new(&mut self.symbols);
                            if type_checker.check_expression(guard)? != Type::Bool {
                                return Err("La guarda de match debe ser bool".into());
                            }
                        }
                        Pattern::Any => has_catch_all = true,
                        Pattern::Literal(literal) => {
                            let pattern_type = {
                                let mut type_checker = TypeChecker::new(&mut self.symbols);
                                type_checker
                                    .check_expression(&Expression::Literal(literal.clone()))?
                            };
                            if pattern_type != subject_type
                                && !integer_literal_fits_type(
                                    &Expression::Literal(literal.clone()),
                                    &subject_type,
                                )
                            {
                                return Err(format!(
                                    "Patrón de tipo {:?} no coincide con {:?}",
                                    pattern_type, subject_type
                                ));
                            }
                        }
                        Pattern::Range(_, _) => {
                            if !matches!(
                                &subject_type,
                                Type::Int | Type::I64 | Type::I32 | Type::U64 | Type::U32
                            ) {
                                return Err("Los patrones de rango requieren un entero".into());
                            }
                        }
                    }
                    let mut type_checker = TypeChecker::new(&mut self.symbols);
                    type_checker.check_expression(&arm.body)?;
                    self.symbols.exit_scope();
                }

                if let Some(variants) = enum_variants {
                    if !has_catch_all
                        && variants
                            .iter()
                            .any(|(name, _)| !covered_variants.contains(name))
                    {
                        return Err("match no cubre todas las variantes del enum".into());
                    }
                } else if match_stmt.arms.last().map_or(true, |arm| {
                    !matches!(arm.pattern, Pattern::Any | Pattern::Identifier(_))
                }) {
                    return Err(
                        "match sobre un valor no enum requiere un brazo final `any` o un binding"
                            .into(),
                    );
                }
                Ok(())
            }

            Statement::Return(expr) => {
                if let Some(expr) = expr {
                    let expected_type = self.current_return_type.as_ref().ok_or_else(|| {
                        "return con valor no está permitido en una función sin tipo de retorno"
                            .to_string()
                    })?;
                    let actual_type = if is_integer_literal_expression(expr) {
                        if !integer_literal_fits_type(expr, expected_type) {
                            return Err(format!(
                                "retorno incompatible: literal entero fuera del rango de {:?}",
                                expected_type
                            ));
                        }
                        expected_type.clone()
                    } else {
                        let mut type_checker = TypeChecker::new(&mut self.symbols);
                        type_checker.check_expression(expr)?
                    };
                    if actual_type != *expected_type
                        && !integer_literal_fits_type(expr, expected_type)
                    {
                        return Err(format!(
                            "retorno incompatible: se esperaba {:?}, se recibió {:?}",
                            expected_type, actual_type
                        ));
                    }
                } else if self.current_return_type.is_some() {
                    return Err(
                        "return sin valor no está permitido en una función con tipo de retorno"
                            .to_string(),
                    );
                }
                Ok(())
            }

            Statement::Break | Statement::Continue => Ok(()),

            Statement::Assert(expr) => {
                let mut type_checker = TypeChecker::new(&mut self.symbols);
                let expression_type = type_checker.check_expression(expr)?;
                if expression_type != Type::Bool {
                    return Err(format!("assert requiere bool, no {:?}", expression_type));
                }
                Ok(())
            }
            Statement::Panic(expr) => {
                let mut type_checker = TypeChecker::new(&mut self.symbols);
                let expression_type = type_checker.check_expression(expr)?;
                if expression_type != Type::String {
                    return Err(format!("panic requiere string, no {:?}", expression_type));
                }
                Ok(())
            }
        }
    }

    fn verify_var_decl(&mut self, var: &VarDecl) -> Result<(), String> {
        let var_type = if let Some(ref t) = var.var_type {
            t.clone()
        } else if let Some(ref init) = var.initializer {
            let mut type_checker = TypeChecker::new(&mut self.symbols);
            type_checker.check_expression(init)?
        } else {
            return Err(format!(
                "Variable '{}' debe tener tipo explícito o inicializador",
                var.name
            ));
        };

        if let Some(ref init) = var.initializer {
            let init_type = if is_integer_literal_expression(init) {
                if !integer_literal_fits_type(init, &var_type) {
                    return Err(format!(
                        "Variable '{}': literal entero fuera del rango de {:?}",
                        var.name, var_type
                    ));
                }
                var_type.clone()
            } else {
                let mut type_checker = TypeChecker::new(&mut self.symbols);
                type_checker.check_expression(init)?
            };
            if init_type != var_type && !integer_literal_fits_type(init, &var_type) {
                return Err(format!(
                    "Variable '{}': tipo declarado {:?} no coincide con inicializador {:?}",
                    var.name, var_type, init_type
                ));
            }
        }

        self.symbols.define(
            var.name.clone(),
            Symbol::Variable {
                var_type,
                mutable: var.mutable,
            },
        )?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::SemanticAnalyzer;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    fn analyze(source: &str) -> Result<(), String> {
        let mut parser = Parser::new(Lexer::new(source));
        let program = parser.parse_program()?;
        SemanticAnalyzer::new().analyze(&program)
    }

    #[test]
    fn accepts_integer_literals_that_fit_declared_types() {
        assert!(analyze("fn main() { var n: i32 = 29; }").is_ok());
        assert!(analyze("fn main() { var n: i32 = -29; }").is_ok());
    }

    #[test]
    fn rejects_integer_literals_outside_declared_type_range() {
        assert!(analyze("fn main() { var n: i32 = 2147483648; }").is_err());
    }

    #[test]
    fn rejects_i64_literals_outside_range_even_when_their_default_type_is_i64() {
        assert!(analyze("fn main() { var n: i64 = 9223372036854775808; }").is_err());
        assert!(analyze("fn main() { var n = 9223372036854775808; }").is_err());
    }

    #[test]
    fn accepts_u64_literals_above_the_i64_maximum() {
        assert!(analyze("fn main() { var n: u64 = 9223372036854775808; }").is_ok());
    }
}
