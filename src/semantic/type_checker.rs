// src/semantic/type_checker.rs

use super::symbol_table::{Symbol, SymbolTable};
use crate::parser::ast::{BinaryOperator, Expression, Literal, Type, UnaryOperator};

pub struct TypeChecker<'a> {
    pub symbols: &'a mut SymbolTable,
}

impl<'a> TypeChecker<'a> {
    pub fn new(symbols: &'a mut SymbolTable) -> Self {
        TypeChecker { symbols }
    }

    /// Verifica el tipo de una expresión y lo retorna
    pub fn check_expression(&mut self, expr: &Expression) -> Result<Type, String> {
        match expr {
            Expression::Literal(lit) => self.check_literal(lit),

            Expression::Identifier(name) => match self.symbols.lookup(name) {
                Some(Symbol::Variable { var_type, .. }) => Ok(var_type.clone()),
                Some(Symbol::Function { .. }) => {
                    Err(format!("'{}' es una función, no un valor", name))
                }
                Some(Symbol::Struct { .. }) | Some(Symbol::Enum { .. }) => {
                    Err(format!("'{}' es un tipo, no un valor", name))
                }
                None => Err(format!("Variable '{}' no definida", name)),
            },

            Expression::Res => {
                // 'res' solo es válido dentro de post-condiciones
                Err("'res' solo puede usarse dentro de post-condiciones".to_string())
            }

            Expression::BinaryOp {
                left,
                operator,
                right,
            } => {
                let (left_type, right_type) = if is_integer_literal_expression(left) {
                    let right_type = self.check_expression(right)?;
                    if integer_literal_fits_type(left, &right_type) {
                        (right_type.clone(), right_type)
                    } else {
                        (self.check_expression(left)?, right_type)
                    }
                } else {
                    let left_type = self.check_expression(left)?;
                    let right_type = if is_integer_literal_expression(right)
                        && integer_literal_fits_type(right, &left_type)
                    {
                        left_type.clone()
                    } else {
                        self.check_expression(right)?
                    };
                    (left_type, right_type)
                };
                self.check_binary_op(&left_type, operator, &right_type)
            }

            Expression::UnaryOp { operator, operand } => {
                if *operator == UnaryOperator::Neg {
                    if let Expression::Literal(Literal::Number(number)) = operand.as_ref() {
                        if !number.contains('.') {
                            let negative = format!("-{}", number);
                            if negative.parse::<i64>().is_err() {
                                return Err(format!(
                                    "Literal entero '{}' fuera del rango de i64",
                                    negative
                                ));
                            }
                            return Ok(Type::I64);
                        }
                    }
                }
                let operand_type = self.check_expression(operand)?;
                self.check_unary_op(operator, &operand_type)
            }

            Expression::FunctionCall { name, args } => self.check_function_call(name, args),

            Expression::EnumInit {
                enum_name,
                variant_name,
                args,
            } => self.check_enum_init(enum_name, variant_name, args),

            Expression::StructInit { name, fields } => self.check_struct_init(name, fields),

            Expression::FieldAccess { object, field } => {
                let obj_type = self.check_expression(object)?;
                self.check_field_access(&obj_type, field)
            }

            Expression::Cast { expr, target_type } => {
                let _ = self.check_expression(expr)?;
                Ok(target_type.clone())
            }

            Expression::Assign { target, value } => {
                let target_type = self.check_expression(target)?;
                let value_type = if integer_literal_fits_type(value, &target_type) {
                    target_type.clone()
                } else {
                    self.check_expression(value)?
                };
                if target_type != value_type {
                    return Err(format!(
                        "Asignación incompatible: {:?} = {:?}",
                        target_type, value_type
                    ));
                }
                if let Expression::Identifier(name) = target.as_ref() {
                    if let Some(Symbol::Variable { mutable, .. }) = self.symbols.lookup(name) {
                        if !mutable {
                            return Err(format!(
                                "No se puede asignar a variable inmutable '{}'",
                                name
                            ));
                        }
                    }
                }
                Ok(target_type)
            }
        }
    }

    fn check_literal(&self, lit: &Literal) -> Result<Type, String> {
        match lit {
            Literal::Number(n) => {
                if n.contains('.') {
                    Ok(Type::Float)
                } else if n.parse::<i64>().is_ok() {
                    Ok(Type::I64)
                } else {
                    Err(format!("Literal entero '{}' fuera del rango de i64", n))
                }
            }
            Literal::String(_) => Ok(Type::String),
            Literal::Bool(_) => Ok(Type::Bool),
        }
    }

    pub fn check_binary_op(
        &self,
        left: &Type,
        op: &BinaryOperator,
        right: &Type,
    ) -> Result<Type, String> {
        match op {
            // Operadores aritméticos
            BinaryOperator::Add
            | BinaryOperator::Sub
            | BinaryOperator::Mul
            | BinaryOperator::Div
            | BinaryOperator::Mod => {
                if left != right {
                    return Err(format!(
                        "Tipos incompatibles en operación aritmética: {:?} y {:?}",
                        left, right
                    ));
                }
                if !self.is_numeric(left) {
                    return Err(format!(
                        "Operador {:?} requiere tipos numéricos, no {:?}",
                        op, left
                    ));
                }
                Ok(left.clone())
            }

            // Operadores de comparación
            BinaryOperator::Eq
            | BinaryOperator::Neq
            | BinaryOperator::Lt
            | BinaryOperator::Le
            | BinaryOperator::Gt
            | BinaryOperator::Ge => {
                if left != right {
                    return Err(format!(
                        "Tipos incompatibles en comparación: {:?} y {:?}",
                        left, right
                    ));
                }
                Ok(Type::Bool)
            }

            // Operadores lógicos
            BinaryOperator::And | BinaryOperator::Or => {
                if *left != Type::Bool || *right != Type::Bool {
                    return Err(format!(
                        "Operador {:?} requiere operandos bool, no {:?} y {:?}",
                        op, left, right
                    ));
                }
                Ok(Type::Bool)
            }

            BinaryOperator::In => Ok(Type::Bool),
        }
    }

    fn check_unary_op(&self, op: &UnaryOperator, operand: &Type) -> Result<Type, String> {
        match op {
            UnaryOperator::Not => {
                if *operand != Type::Bool {
                    return Err(format!("Operador 'not' requiere bool, no {:?}", operand));
                }
                Ok(Type::Bool)
            }
            UnaryOperator::Neg => {
                if !self.is_numeric(operand) {
                    return Err(format!(
                        "Operador '-' unario requiere tipo numérico, no {:?}",
                        operand
                    ));
                }
                Ok(operand.clone())
            }
        }
    }

    fn check_function_call(&mut self, name: &str, args: &[Expression]) -> Result<Type, String> {
        // utils.type es una intrínseca: el tipo del argumento se conserva en
        // compilación y no está restringido al parámetro ficticio de su stub.
        if name.ends_with("utils_type") {
            if args.len() != 1 {
                return Err(format!(
                    "Función '{}' espera 1 argumento, pero recibió {}",
                    name,
                    args.len()
                ));
            }
            self.check_expression(&args[0])?;
            return Ok(Type::String);
        }
        if name.ends_with("utils_print") {
            if args.len() != 1 {
                return Err(format!(
                    "Función '{}' espera 1 argumento, pero recibió {}",
                    name,
                    args.len()
                ));
            }
            let value_type = self.check_expression(&args[0])?;
            if matches!(value_type, Type::Custom(_)) {
                return Err(format!(
                    "utils.print no admite valores de tipo {:?}",
                    value_type
                ));
            }
            return Ok(Type::Int);
        }
        if name.ends_with("utils_stringify") {
            if args.len() != 1 {
                return Err(format!(
                    "Función '{}' espera 1 argumento, pero recibió {}",
                    name,
                    args.len()
                ));
            }
            self.check_expression(&args[0])?;
            return Ok(Type::String);
        }

        let (params, return_type, is_variadic) = match self.symbols.lookup(name) {
            Some(Symbol::Function {
                params,
                return_type,
                is_variadic,
            }) => (params.clone(), return_type.clone(), *is_variadic),
            Some(_) => return Err(format!("'{}' no es una función", name)),
            None => return Err(format!("Función '{}' no definida", name)),
        };

        if (!is_variadic && args.len() != params.len())
            || (is_variadic && args.len() < params.len())
        {
            return Err(format!(
                "Función '{}' espera {} argumentos, pero recibió {}",
                name,
                params.len(),
                args.len()
            ));
        }

        for (i, (arg, (_param_name, param_type, _))) in args.iter().zip(params.iter()).enumerate() {
            let arg_type = if is_integer_literal_expression(arg) {
                if !integer_literal_fits_type(arg, param_type) {
                    return Err(format!(
                        "Argumento {} de '{}': literal entero fuera del rango de {:?}",
                        i + 1,
                        name,
                        param_type
                    ));
                }
                param_type.clone()
            } else {
                self.check_expression(arg)?
            };
            if arg_type != *param_type && !integer_literal_fits_type(arg, param_type) {
                return Err(format!(
                    "Argumento {} de '{}': esperaba {:?}, recibió {:?}",
                    i + 1,
                    name,
                    param_type,
                    arg_type
                ));
            }
        }

        for arg in args.iter().skip(params.len()) {
            let arg_type = self.check_expression(arg)?;
            if is_variadic && matches!(arg_type, Type::Custom(_)) {
                return Err(format!(
                    "la función variádica '{}' no admite valores de tipo {:?}",
                    name, arg_type
                ));
            }
        }

        Ok(return_type.unwrap_or(Type::Int))
    }

    fn check_struct_init(
        &mut self,
        name: &str,
        fields: &[(String, Expression)],
    ) -> Result<Type, String> {
        let struct_fields = match self.symbols.lookup(name) {
            Some(Symbol::Struct { fields }) => fields.clone(),
            Some(_) => return Err(format!("'{}' no es un struct", name)),
            None => return Err(format!("Struct '{}' no definido", name)),
        };

        for (field_name, field_type, _) in &struct_fields {
            let init_field = fields.iter().find(|(n, _)| n == field_name);
            match init_field {
                Some((_, expr)) => {
                    let expr_type = if integer_literal_fits_type(expr, field_type) {
                        field_type.clone()
                    } else {
                        self.check_expression(expr)?
                    };
                    if expr_type != *field_type {
                        return Err(format!(
                            "Campo '{}' de '{}': esperaba {:?}, recibió {:?}",
                            field_name, name, field_type, expr_type
                        ));
                    }
                }
                None => {
                    return Err(format!(
                        "Falta el campo '{}' en la inicialización de '{}'",
                        field_name, name
                    ));
                }
            }
        }
        for (field_name, _) in fields {
            if !struct_fields.iter().any(|(name, _, _)| name == field_name) {
                return Err(format!("Campo '{}' no existe en '{}'", field_name, name));
            }
        }
        if fields.len() != struct_fields.len() {
            return Err(format!(
                "La inicialización de '{}' contiene campos repetidos",
                name
            ));
        }

        Ok(Type::Custom(name.to_string()))
    }

    fn check_enum_init(
        &mut self,
        enum_name: &str,
        variant_name: &str,
        args: &[Expression],
    ) -> Result<Type, String> {
        let variants = match self.symbols.lookup(enum_name) {
            Some(Symbol::Enum { variants }) => variants.clone(),
            Some(_) => return Err(format!("'{}' no es un enum", enum_name)),
            None => return Err(format!("Enum '{}' no definido", enum_name)),
        };
        let field_types = variants
            .iter()
            .find(|(name, _)| name == variant_name)
            .map(|(_, fields)| fields)
            .ok_or_else(|| format!("Enum '{}' no tiene variante '{}'", enum_name, variant_name))?;
        if field_types.len() != args.len() {
            return Err(format!(
                "Variante '{}::{}' espera {} valores, recibió {}",
                enum_name,
                variant_name,
                field_types.len(),
                args.len()
            ));
        }
        for (arg, expected) in args.iter().zip(field_types) {
            let actual = self.check_expression(arg)?;
            if actual != *expected && !integer_literal_fits_type(arg, expected) {
                return Err(format!(
                    "Variante '{}::{}': esperaba {:?}, recibió {:?}",
                    enum_name, variant_name, expected, actual
                ));
            }
        }
        Ok(Type::Custom(enum_name.to_string()))
    }

    fn check_field_access(&self, obj_type: &Type, field: &str) -> Result<Type, String> {
        match obj_type {
            Type::Custom(struct_name) => match self.symbols.lookup(struct_name) {
                Some(Symbol::Struct { fields }) => {
                    for (field_name, field_type, _) in fields {
                        if field_name == field {
                            return Ok(field_type.clone());
                        }
                    }
                    Err(format!(
                        "Struct '{}' no tiene campo '{}'",
                        struct_name, field
                    ))
                }
                _ => Err(format!("'{}' no es un struct", struct_name)),
            },
            _ => Err(format!(
                "No se puede acceder a campos de tipo {:?}",
                obj_type
            )),
        }
    }

    fn is_numeric(&self, t: &Type) -> bool {
        matches!(
            t,
            Type::Int | Type::I64 | Type::U64 | Type::I32 | Type::U32 | Type::Float
        )
    }
}

pub(super) fn integer_literal_fits_type(expr: &Expression, target_type: &Type) -> bool {
    let value = match expr {
        Expression::Literal(Literal::Number(value)) if !value.contains('.') => value.clone(),
        Expression::UnaryOp {
            operator: UnaryOperator::Neg,
            operand,
        } => match operand.as_ref() {
            Expression::Literal(Literal::Number(value)) if !value.contains('.') => {
                format!("-{value}")
            }
            _ => return false,
        },
        _ => return false,
    };

    match target_type {
        Type::Int | Type::I64 => value.parse::<i64>().is_ok(),
        Type::U64 => value.parse::<u64>().is_ok(),
        Type::I32 => value.parse::<i32>().is_ok(),
        Type::U32 => value.parse::<u32>().is_ok(),
        _ => false,
    }
}

pub(super) fn is_integer_literal_expression(expr: &Expression) -> bool {
    match expr {
        Expression::Literal(Literal::Number(value)) => !value.contains('.'),
        Expression::UnaryOp {
            operator: UnaryOperator::Neg,
            operand,
        } => matches!(
            operand.as_ref(),
            Expression::Literal(Literal::Number(value)) if !value.contains('.')
        ),
        _ => false,
    }
}
