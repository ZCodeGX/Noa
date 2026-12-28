use crate::parser::ast::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct NCProgram {
    pub structs: Vec<StructDecl>,
    pub enums: Vec<EnumDecl>,
    pub functions: Vec<NCFunction>,
}

#[derive(Debug, Clone)]
pub struct NCFunction {
    pub name: String,
    pub params: Vec<Parameter>,
    pub return_type: Option<Type>,
    pub is_extern: bool,
    pub abi: Option<String>,
    pub is_variadic: bool,
    pub locals: Vec<(String, Type)>,
    pub instructions: Vec<NCOp>,
}

#[derive(Debug, Clone)]
pub enum NCOp {
    Constant {
        dst: String,
        ty: Type,
        value: Literal,
    },
    Load {
        dst: String,
        variable: String,
        ty: Type,
    },
    Store {
        variable: String,
        src: String,
    },
    Binary {
        dst: String,
        operator: BinaryOperator,
        ty: Type,
        left: String,
        right: String,
    },
    Unary {
        dst: String,
        operator: UnaryOperator,
        ty: Type,
        operand: String,
    },
    Cast {
        dst: String,
        source_type: Type,
        target_type: Type,
        operand: String,
    },
    Call {
        dst: Option<String>,
        name: String,
        args: Vec<(String, Type)>,
        return_type: Option<Type>,
    },
    Label(String),
    Jump(String),
    Branch {
        condition: String,
        when_true: String,
        when_false: String,
    },
    Return {
        value: Option<String>,
        return_type: Option<Type>,
    },
    Assert {
        condition: String,
    },
    Panic {
        message: String,
    },
    StructInit {
        dst: String,
        ty: String,
        fields: Vec<(usize, String, Type)>,
    },
    FieldAccess {
        dst: String,
        object: String,
        object_type: String,
        field_index: usize,
        field_type: Type,
    },
    SetField {
        object_variable: String,
        object_type: String,
        path: Vec<(String, usize, Type)>,
        value: String,
        field_type: Type,
    },
    EnumInit {
        dst: String,
        enum_type: String,
        variant_index: usize,
        values: Vec<(String, Type)>,
    },
    EnumTag {
        dst: String,
        object: String,
        enum_type: String,
    },
    EnumPayload {
        dst: String,
        object: String,
        enum_type: String,
        payload_index: usize,
        payload_type: Type,
    },
}

pub struct NCLowerer {
    next_register: usize,
    next_label: usize,
    functions: HashMap<String, (Vec<Type>, Option<Type>)>,
    struct_fields: HashMap<String, Vec<StructField>>,
    enum_variants: HashMap<String, Vec<EnumVariant>>,
    variables: HashMap<String, Type>,
    variable_slots: HashMap<String, String>,
    scopes: Vec<(HashMap<String, Type>, HashMap<String, String>)>,
    next_local: usize,
    locals: Vec<(String, Type)>,
    instructions: Vec<NCOp>,
    loops: Vec<(String, String)>,
    return_type: Option<Type>,
}

impl NCLowerer {
    pub fn lower(program: &Program) -> NCProgram {
        let structs = program
            .items
            .iter()
            .filter_map(|item| match item {
                ModuleItem::Declaration(Declaration::Struct(decl)) => Some(decl.clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        let enums = program
            .items
            .iter()
            .filter_map(|item| match item {
                ModuleItem::Declaration(Declaration::Enum(decl)) => Some(decl.clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        let struct_fields = structs
            .iter()
            .map(|decl| (decl.name.clone(), decl.fields.clone()))
            .collect();
        let enum_variants = enums
            .iter()
            .map(|decl| (decl.name.clone(), decl.variants.clone()))
            .collect();
        let functions = program
            .items
            .iter()
            .filter_map(|item| match item {
                ModuleItem::Declaration(Declaration::Function(function)) => Some((
                    function.name.clone(),
                    (
                        function
                            .params
                            .iter()
                            .map(|param| param.param_type.clone())
                            .collect(),
                        function.return_type.clone(),
                    ),
                )),
                _ => None,
            })
            .collect();
        let mut lowerer = Self {
            next_register: 0,
            next_label: 0,
            functions,
            struct_fields,
            enum_variants,
            variables: HashMap::new(),
            variable_slots: HashMap::new(),
            scopes: Vec::new(),
            next_local: 0,
            locals: Vec::new(),
            instructions: Vec::new(),
            loops: Vec::new(),
            return_type: None,
        };
        let functions = program
            .items
            .iter()
            .filter_map(|item| match item {
                ModuleItem::Declaration(Declaration::Function(function)) => {
                    Some(lowerer.lower_function(function))
                }
                _ => None,
            })
            .collect();
        NCProgram {
            structs,
            enums,
            functions,
        }
    }

    fn lower_function(&mut self, function: &FunctionDecl) -> NCFunction {
        self.next_register = 0;
        self.next_label = 0;
        self.variables.clear();
        self.variable_slots.clear();
        self.scopes.clear();
        self.next_local = 0;
        self.locals.clear();
        self.instructions.clear();
        self.loops.clear();
        self.return_type = function.return_type.clone();
        for param in &function.params {
            self.variables
                .insert(param.name.clone(), param.param_type.clone());
            self.variable_slots
                .insert(param.name.clone(), param.name.clone());
        }
        if !function.is_extern {
            for requirement in &function.contracts.requires {
                let condition = self.lower_expression(requirement);
                self.instructions.push(NCOp::Assert { condition });
            }
            for statement in &function.body {
                self.lower_statement(statement);
            }
        }
        let locals = self.locals.clone();
        NCFunction {
            name: function.name.clone(),
            params: function.params.clone(),
            return_type: function.return_type.clone(),
            is_extern: function.is_extern,
            abi: function.abi.clone(),
            is_variadic: function.is_variadic,
            locals,
            instructions: self.instructions.clone(),
        }
    }

    fn enter_scope(&mut self) {
        self.scopes
            .push((self.variables.clone(), self.variable_slots.clone()));
    }

    fn exit_scope(&mut self) {
        if let Some((variables, slots)) = self.scopes.pop() {
            self.variables = variables;
            self.variable_slots = slots;
        }
    }

    fn declare_local(&mut self, name: &str, ty: Type) -> String {
        let internal_name = format!("{}.local{}", name, self.next_local);
        self.next_local += 1;
        self.variables.insert(name.to_string(), ty.clone());
        self.variable_slots
            .insert(name.to_string(), internal_name.clone());
        self.locals.push((internal_name.clone(), ty));
        internal_name
    }

    fn lower_statement(&mut self, statement: &Statement) {
        match statement {
            Statement::VarDecl(variable) => {
                let target_type = variable
                    .var_type
                    .clone()
                    .or_else(|| {
                        variable
                            .initializer
                            .as_ref()
                            .map(|expr| self.expression_type(expr))
                    })
                    .unwrap_or(Type::I64);
                let internal_name = self.declare_local(&variable.name, target_type.clone());
                if let Some(value) = &variable.initializer {
                    let src = self.lower_expression_as(value, &target_type);
                    self.instructions.push(NCOp::Store {
                        variable: internal_name,
                        src,
                    });
                }
            }
            Statement::Assignment { target, value, .. } => {
                let target_type = self.variables.get(target).cloned().unwrap_or(Type::I64);
                let internal_name = self
                    .variable_slots
                    .get(target)
                    .cloned()
                    .unwrap_or_else(|| target.clone());
                let src = self.lower_expression_as(value, &target_type);
                self.instructions.push(NCOp::Store {
                    variable: internal_name,
                    src,
                });
            }
            Statement::Expression(expression) => {
                self.lower_expression(expression);
            }
            Statement::Return(value) => {
                let expected = self.return_type.clone();
                let value = value.as_ref().map(|expression| {
                    expected
                        .as_ref()
                        .map(|ty| self.lower_expression_as(expression, ty))
                        .unwrap_or_else(|| self.lower_expression(expression))
                });
                self.instructions.push(NCOp::Return {
                    value,
                    return_type: self.current_return_type(),
                });
            }
            Statement::Assert(expression) => {
                let condition = self.lower_expression(expression);
                self.instructions.push(NCOp::Assert { condition });
            }
            Statement::Panic(expression) => {
                let message = self.lower_expression(expression);
                self.instructions.push(NCOp::Panic { message });
            }
            Statement::Break => {
                if let Some((_, end)) = self.loops.last() {
                    self.instructions.push(NCOp::Jump(end.clone()));
                }
            }
            Statement::Continue => {
                if let Some((condition, _)) = self.loops.last() {
                    self.instructions.push(NCOp::Jump(condition.clone()));
                }
            }
            Statement::If(conditional) => self.lower_if(conditional),
            Statement::While(loop_statement) => self.lower_while(loop_statement),
            Statement::For(loop_statement) => self.lower_for(loop_statement),
            Statement::Match(match_statement) => self.lower_match(match_statement),
        }
    }

    fn lower_if(&mut self, conditional: &IfStmt) {
        let then_label = self.label("if_then");
        let end_label = self.label("if_end");
        let condition = self.lower_expression(&conditional.condition);
        let first_else = self.label("if_else");
        self.instructions.push(NCOp::Branch {
            condition,
            when_true: then_label.clone(),
            when_false: first_else.clone(),
        });
        self.instructions.push(NCOp::Label(then_label));
        self.enter_scope();
        for statement in &conditional.then_block {
            self.lower_statement(statement);
        }
        self.exit_scope();
        self.instructions.push(NCOp::Jump(end_label.clone()));

        self.instructions.push(NCOp::Label(first_else));
        for (elif_condition, elif_block) in &conditional.elif_blocks {
            let elif_then = self.label("elif_then");
            let next_else = self.label("elif_else");
            let condition = self.lower_expression(elif_condition);
            self.instructions.push(NCOp::Branch {
                condition,
                when_true: elif_then.clone(),
                when_false: next_else.clone(),
            });
            self.instructions.push(NCOp::Label(elif_then));
            self.enter_scope();
            for statement in elif_block {
                self.lower_statement(statement);
            }
            self.exit_scope();
            self.instructions.push(NCOp::Jump(end_label.clone()));
            self.instructions.push(NCOp::Label(next_else));
        }
        if let Some(block) = &conditional.else_block {
            self.enter_scope();
            for statement in block {
                self.lower_statement(statement);
            }
            self.exit_scope();
        }
        self.instructions.push(NCOp::Label(end_label));
    }

    fn lower_while(&mut self, loop_statement: &WhileStmt) {
        let condition_label = self.label("while_cond");
        let body_label = self.label("while_body");
        let end_label = self.label("while_end");
        self.instructions.push(NCOp::Label(condition_label.clone()));
        let condition = self.lower_expression(&loop_statement.condition);
        self.instructions.push(NCOp::Branch {
            condition,
            when_true: body_label.clone(),
            when_false: end_label.clone(),
        });
        self.instructions.push(NCOp::Label(body_label));
        self.enter_scope();
        self.loops
            .push((condition_label.clone(), end_label.clone()));
        for statement in &loop_statement.body {
            self.lower_statement(statement);
        }
        self.loops.pop();
        self.exit_scope();
        self.instructions.push(NCOp::Jump(condition_label));
        self.instructions.push(NCOp::Label(end_label));
    }

    fn lower_for(&mut self, loop_statement: &ForStmt) {
        let Some(end) = &loop_statement.range_end else {
            return;
        };
        let variable_type = self.expression_type(&loop_statement.iterator);
        let start = self.lower_expression_as(&loop_statement.iterator, &variable_type);
        self.enter_scope();
        let variable_slot = self.declare_local(&loop_statement.variable, variable_type.clone());
        self.instructions.push(NCOp::Store {
            variable: variable_slot.clone(),
            src: start,
        });
        let upper = self.lower_expression_as(end, &variable_type);

        let condition_label = self.label("for_cond");
        let body_label = self.label("for_body");
        let increment_label = self.label("for_increment");
        let end_label = self.label("for_end");
        self.instructions.push(NCOp::Label(condition_label.clone()));
        let current =
            self.lower_expression(&Expression::Identifier(loop_statement.variable.clone()));
        let condition = self.register();
        self.instructions.push(NCOp::Binary {
            dst: condition.clone(),
            operator: BinaryOperator::Lt,
            ty: variable_type.clone(),
            left: current,
            right: upper,
        });
        self.instructions.push(NCOp::Branch {
            condition,
            when_true: body_label.clone(),
            when_false: end_label.clone(),
        });
        self.instructions.push(NCOp::Label(body_label));
        self.enter_scope();
        self.loops
            .push((increment_label.clone(), end_label.clone()));
        for statement in &loop_statement.body {
            self.lower_statement(statement);
        }
        self.loops.pop();
        self.exit_scope();
        self.instructions.push(NCOp::Label(increment_label));
        let current =
            self.lower_expression(&Expression::Identifier(loop_statement.variable.clone()));
        let one = self.register();
        self.instructions.push(NCOp::Constant {
            dst: one.clone(),
            ty: variable_type.clone(),
            value: Literal::Number("1".to_string()),
        });
        let next = self.register();
        self.instructions.push(NCOp::Binary {
            dst: next.clone(),
            operator: BinaryOperator::Add,
            ty: variable_type,
            left: current,
            right: one,
        });
        self.instructions.push(NCOp::Store {
            variable: variable_slot,
            src: next,
        });
        self.instructions.push(NCOp::Jump(condition_label));
        self.instructions.push(NCOp::Label(end_label));
        self.exit_scope();
    }

    fn lower_match(&mut self, match_statement: &MatchStmt) {
        let subject = self.lower_expression(&match_statement.subject);
        let subject_type = self.expression_type(&match_statement.subject);
        let enum_name = match &subject_type {
            Type::Custom(name) if self.enum_variants.contains_key(name) => Some(name.clone()),
            _ => None,
        };
        let tag = enum_name.as_ref().map(|name| {
            let register = self.register();
            self.instructions.push(NCOp::EnumTag {
                dst: register.clone(),
                object: subject.clone(),
                enum_type: name.clone(),
            });
            register
        });
        let end_label = self.label("match_end");

        for arm in &match_statement.arms {
            let arm_label = self.label("match_arm");
            let next_label = self.label("match_next");
            let condition = match &arm.pattern {
                Pattern::Any | Pattern::Identifier(_) => None,
                Pattern::Variant { name, .. } => {
                    if let (Some(enum_name), Some(tag_register)) = (&enum_name, &tag) {
                        let variant_index = self.enum_variants[enum_name]
                            .iter()
                            .position(|variant| variant.name == *name)
                            .unwrap_or(0);
                        let constant = self.register();
                        self.instructions.push(NCOp::Constant {
                            dst: constant.clone(),
                            ty: Type::I32,
                            value: Literal::Number(variant_index.to_string()),
                        });
                        let condition = self.register();
                        self.instructions.push(NCOp::Binary {
                            dst: condition.clone(),
                            operator: BinaryOperator::Eq,
                            ty: Type::I32,
                            left: tag_register.clone(),
                            right: constant,
                        });
                        Some(condition)
                    } else {
                        None
                    }
                }
                Pattern::Literal(literal) => {
                    let literal_expression = Expression::Literal(literal.clone());
                    let expected_type = subject_type.clone();
                    let pattern_value =
                        self.lower_expression_as(&literal_expression, &expected_type);
                    let condition = self.register();
                    self.instructions.push(NCOp::Binary {
                        dst: condition.clone(),
                        operator: BinaryOperator::Eq,
                        ty: expected_type,
                        left: subject.clone(),
                        right: pattern_value,
                    });
                    Some(condition)
                }
                Pattern::Range(start, end) => {
                    let low = self
                        .lower_expression_as(&Expression::Literal(start.clone()), &subject_type);
                    let high =
                        self.lower_expression_as(&Expression::Literal(end.clone()), &subject_type);
                    let lower_cmp = self.register();
                    self.instructions.push(NCOp::Binary {
                        dst: lower_cmp.clone(),
                        operator: BinaryOperator::Ge,
                        ty: subject_type.clone(),
                        left: subject.clone(),
                        right: low,
                    });
                    let upper_cmp = self.register();
                    self.instructions.push(NCOp::Binary {
                        dst: upper_cmp.clone(),
                        operator: BinaryOperator::Lt,
                        ty: subject_type.clone(),
                        left: subject.clone(),
                        right: high,
                    });
                    let condition = self.register();
                    self.instructions.push(NCOp::Binary {
                        dst: condition.clone(),
                        operator: BinaryOperator::And,
                        ty: Type::Bool,
                        left: lower_cmp,
                        right: upper_cmp,
                    });
                    Some(condition)
                }
                Pattern::Guard(_, _) => None,
            };
            if let Some(condition) = condition {
                self.instructions.push(NCOp::Branch {
                    condition,
                    when_true: arm_label.clone(),
                    when_false: next_label.clone(),
                });
            } else {
                self.instructions.push(NCOp::Jump(arm_label.clone()));
            }
            self.instructions.push(NCOp::Label(arm_label));
            self.enter_scope();
            match &arm.pattern {
                Pattern::Variant { name, bindings, .. } => {
                    if let Some(enum_name) = &enum_name {
                        let variant_fields = self.enum_variants[enum_name]
                            .iter()
                            .find(|variant| variant.name == *name)
                            .map(|variant| variant.fields.clone());
                        if let Some(variant_fields) = variant_fields {
                            for (index, (binding, field_type)) in
                                bindings.iter().zip(&variant_fields).enumerate()
                            {
                                let slot = self.declare_local(binding, field_type.clone());
                                let value = self.register();
                                self.instructions.push(NCOp::EnumPayload {
                                    dst: value.clone(),
                                    object: subject.clone(),
                                    enum_type: enum_name.clone(),
                                    payload_index: index,
                                    payload_type: field_type.clone(),
                                });
                                self.instructions.push(NCOp::Store {
                                    variable: slot,
                                    src: value,
                                });
                            }
                        }
                    }
                }
                Pattern::Identifier(binding) | Pattern::Guard(binding, _) => {
                    let slot = self.declare_local(binding, subject_type.clone());
                    self.instructions.push(NCOp::Store {
                        variable: slot,
                        src: subject.clone(),
                    });
                }
                _ => {}
            }
            if let Pattern::Guard(_, guard) = &arm.pattern {
                let guard = self.lower_expression(guard);
                let guarded_label = self.label("match_guarded");
                self.instructions.push(NCOp::Branch {
                    condition: guard,
                    when_true: guarded_label.clone(),
                    when_false: next_label.clone(),
                });
                self.instructions.push(NCOp::Label(guarded_label));
            }
            self.lower_expression(&arm.body);
            self.exit_scope();
            self.instructions.push(NCOp::Jump(end_label.clone()));
            self.instructions.push(NCOp::Label(next_label));
        }

        let failure = self.constant_string("non-exhaustive match");
        self.instructions.push(NCOp::Panic { message: failure });
        self.instructions.push(NCOp::Label(end_label));
    }

    fn constant_string(&mut self, value: &str) -> String {
        let register = self.register();
        self.instructions.push(NCOp::Constant {
            dst: register.clone(),
            ty: Type::String,
            value: Literal::String(value.to_string()),
        });
        register
    }

    fn lower_expression(&mut self, expression: &Expression) -> String {
        let dst = self.register();
        match expression {
            Expression::Literal(literal) => self.instructions.push(NCOp::Constant {
                dst: dst.clone(),
                ty: self.expression_type(expression),
                value: literal.clone(),
            }),
            Expression::Identifier(variable) => self.instructions.push(NCOp::Load {
                dst: dst.clone(),
                variable: self
                    .variable_slots
                    .get(variable)
                    .cloned()
                    .unwrap_or_else(|| variable.clone()),
                ty: self.variables.get(variable).cloned().unwrap_or(Type::I64),
            }),
            Expression::BinaryOp {
                left,
                operator,
                right,
            } => {
                if matches!(operator, BinaryOperator::And | BinaryOperator::Or) {
                    let left_reg = self.lower_expression(left);
                    let result_variable = loop {
                        let name = format!("__noa_logic_result_{}", self.next_register);
                        self.next_register += 1;
                        if !self.variables.contains_key(&name) {
                            self.variables.insert(name.clone(), Type::Bool);
                            self.locals.push((name.clone(), Type::Bool));
                            break name;
                        }
                    };
                    let right_label = self.label("logic_right");
                    let short_label = self.label("logic_short");
                    let end_label = self.label("logic_end");
                    let (when_true, when_false) = if *operator == BinaryOperator::And {
                        (right_label.clone(), short_label.clone())
                    } else {
                        (short_label.clone(), right_label.clone())
                    };
                    self.instructions.push(NCOp::Branch {
                        condition: left_reg,
                        when_true,
                        when_false,
                    });
                    self.instructions.push(NCOp::Label(short_label));
                    let short_value = self.register();
                    self.instructions.push(NCOp::Constant {
                        dst: short_value.clone(),
                        ty: Type::Bool,
                        value: Literal::Bool(*operator == BinaryOperator::Or),
                    });
                    self.instructions.push(NCOp::Store {
                        variable: result_variable.clone(),
                        src: short_value,
                    });
                    self.instructions.push(NCOp::Jump(end_label.clone()));
                    self.instructions.push(NCOp::Label(right_label));
                    let right_reg = self.lower_expression(right);
                    self.instructions.push(NCOp::Store {
                        variable: result_variable.clone(),
                        src: right_reg,
                    });
                    self.instructions.push(NCOp::Jump(end_label.clone()));
                    self.instructions.push(NCOp::Label(end_label));
                    self.instructions.push(NCOp::Load {
                        dst: dst.clone(),
                        variable: result_variable,
                        ty: Type::Bool,
                    });
                    return dst;
                }
                let left_reg = self.lower_expression(left);
                let operand_type = self.expression_type(left);
                let right_reg = self.lower_expression_as(right, &operand_type);
                self.instructions.push(NCOp::Binary {
                    dst: dst.clone(),
                    operator: operator.clone(),
                    ty: operand_type,
                    left: left_reg,
                    right: right_reg,
                });
            }
            Expression::UnaryOp { operator, operand } => {
                if *operator == UnaryOperator::Neg {
                    if let Expression::Literal(Literal::Number(number)) = operand.as_ref() {
                        self.instructions.push(NCOp::Constant {
                            dst: dst.clone(),
                            ty: self.expression_type(expression),
                            value: Literal::Number(format!("-{}", number)),
                        });
                        return dst;
                    }
                }
                let operand_reg = self.lower_expression(operand);
                self.instructions.push(NCOp::Unary {
                    dst: dst.clone(),
                    operator: operator.clone(),
                    ty: self.expression_type(operand),
                    operand: operand_reg,
                });
            }
            Expression::Cast { expr, target_type } => {
                let operand = self.lower_expression(expr);
                self.instructions.push(NCOp::Cast {
                    dst: dst.clone(),
                    source_type: self.expression_type(expr),
                    target_type: target_type.clone(),
                    operand,
                });
            }
            Expression::FunctionCall { name, args } => {
                if name == "__noa_lib_print" {
                    let values = args
                        .iter()
                        .map(|argument| {
                            let ty = self.expression_type(argument);
                            let value = self.lower_expression(argument);
                            (value, ty)
                        })
                        .collect::<Vec<_>>();
                    for (value, ty) in values {
                        let (value, ty) = if ty == Type::Bool {
                            let promoted = self.register();
                            self.instructions.push(NCOp::Cast {
                                dst: promoted.clone(),
                                source_type: Type::Bool,
                                target_type: Type::I32,
                                operand: value,
                            });
                            (promoted, Type::I32)
                        } else {
                            (value, ty)
                        };
                        let format = match ty {
                            Type::I64 | Type::Int => "%lld",
                            Type::I32 => "%d",
                            Type::U64 => "%llu",
                            Type::U32 => "%u",
                            Type::Float => "%g",
                            Type::Bool => unreachable!("bool debe promocionarse a i32"),
                            Type::String => "%s",
                            Type::Custom(_) => unreachable!("print ya valida los tipos"),
                        };
                        let format_register = self.constant_string(format);
                        self.instructions.push(NCOp::Call {
                            dst: None,
                            name: "printf".to_string(),
                            args: vec![(format_register, Type::String), (value, ty)],
                            return_type: Some(Type::I32),
                        });
                    }
                    return dst;
                }
                if (name.ends_with("utils_print") || name.ends_with("utils_stringify"))
                    && args.len() == 1
                {
                    let value_type = self.expression_type(&args[0]);
                    let value = self.lower_expression(&args[0]);
                    let suffix = match value_type {
                        Type::I64 | Type::Int => "i64",
                        Type::I32 => "i32",
                        Type::U64 => "u64",
                        Type::U32 => "u32",
                        Type::Float => "float",
                        Type::Bool => "bool",
                        Type::String => "string",
                        Type::Custom(_) => return dst,
                    };
                    let is_print = name.ends_with("utils_print");
                    let native = if is_print {
                        format!("utils_print_{}_impl", suffix)
                    } else {
                        format!("utils_stringify_{}_impl", suffix)
                    };
                    let return_type = if is_print { None } else { Some(Type::String) };
                    self.instructions.push(NCOp::Call {
                        dst: return_type.as_ref().map(|_| dst.clone()),
                        name: native,
                        args: vec![(value, value_type)],
                        return_type,
                    });
                    return dst;
                }
                if name.ends_with("utils_type") && args.len() == 1 {
                    let value_type = self.expression_type(&args[0]);
                    // Genera la expresión normalmente para conservar efectos
                    // laterales (por ejemplo, una llamada usada como argumento).
                    self.lower_expression(&args[0]);
                    let type_name = type_name(&value_type);
                    self.instructions.push(NCOp::Constant {
                        dst: dst.clone(),
                        ty: Type::String,
                        value: Literal::String(type_name),
                    });
                    return dst;
                }
                let signature = self.functions.get(name).cloned().unwrap_or_default();
                let lowered_args = args
                    .iter()
                    .enumerate()
                    .map(|(index, argument)| {
                        let arg_type = signature
                            .0
                            .get(index)
                            .cloned()
                            .unwrap_or_else(|| self.expression_type(argument));
                        let register = self.lower_expression_as(argument, &arg_type);
                        (register, arg_type)
                    })
                    .collect();
                self.instructions.push(NCOp::Call {
                    dst: if signature.1.is_none() {
                        None
                    } else {
                        Some(dst.clone())
                    },
                    name: name.clone(),
                    args: lowered_args,
                    return_type: signature.1,
                });
            }
            Expression::EnumInit {
                enum_name,
                variant_name,
                args,
            } => {
                let variants = self
                    .enum_variants
                    .get(enum_name)
                    .cloned()
                    .unwrap_or_default();
                if let Some((variant_index, variant)) = variants
                    .iter()
                    .enumerate()
                    .find(|(_, variant)| variant.name == *variant_name)
                {
                    let values = args
                        .iter()
                        .zip(&variant.fields)
                        .map(|(arg, ty)| (self.lower_expression_as(arg, ty), ty.clone()))
                        .collect();
                    self.instructions.push(NCOp::EnumInit {
                        dst: dst.clone(),
                        enum_type: enum_name.clone(),
                        variant_index,
                        values,
                    });
                }
            }
            Expression::Assign { target, value } => {
                if let Expression::Identifier(variable) = target.as_ref() {
                    let src = self.lower_expression_as(
                        value,
                        &self.variables.get(variable).cloned().unwrap_or(Type::I64),
                    );
                    let variable = self
                        .variable_slots
                        .get(variable)
                        .cloned()
                        .unwrap_or_else(|| variable.clone());
                    self.instructions.push(NCOp::Store {
                        variable,
                        src: src.clone(),
                    });
                    return src;
                }
                if let Some((variable, type_name, path, field_type)) =
                    self.field_assignment_path(target)
                {
                    let src = self.lower_expression_as(value, &field_type);
                    let object_variable = self
                        .variable_slots
                        .get(&variable)
                        .cloned()
                        .unwrap_or(variable);
                    self.instructions.push(NCOp::SetField {
                        object_variable,
                        object_type: type_name,
                        path,
                        value: src.clone(),
                        field_type,
                    });
                    return src;
                }
            }
            Expression::Res => self.instructions.push(NCOp::Load {
                dst: dst.clone(),
                variable: "res".to_string(),
                ty: Type::I64,
            }),
            Expression::StructInit { name, fields } => {
                let declarations = self.struct_fields.get(name).cloned().unwrap_or_default();
                let mut lowered_fields = Vec::new();
                for (index, field) in declarations.iter().enumerate() {
                    if let Some((_, value)) = fields
                        .iter()
                        .find(|(field_name, _)| field_name == &field.name)
                    {
                        let register = self.lower_expression_as(value, &field.field_type);
                        lowered_fields.push((index, register, field.field_type.clone()));
                    }
                }
                self.instructions.push(NCOp::StructInit {
                    dst: dst.clone(),
                    ty: name.clone(),
                    fields: lowered_fields,
                });
            }
            Expression::FieldAccess { object, field } => {
                let object_type = self.expression_type(object);
                if let Type::Custom(type_name) = &object_type {
                    if let Some((index, field_type)) =
                        self.struct_fields.get(type_name).and_then(|fields| {
                            fields
                                .iter()
                                .enumerate()
                                .find(|(_, declaration)| declaration.name == *field)
                                .map(|(index, declaration)| (index, declaration.field_type.clone()))
                        })
                    {
                        let type_name = type_name.clone();
                        let object = self.lower_expression(object);
                        self.instructions.push(NCOp::FieldAccess {
                            dst: dst.clone(),
                            object,
                            object_type: type_name,
                            field_index: index,
                            field_type,
                        });
                    }
                }
            }
        }
        dst
    }

    fn lower_expression_as(&mut self, expression: &Expression, target_type: &Type) -> String {
        let value = self.lower_expression(expression);
        let source_type = self.expression_type(expression);
        if source_type == *target_type {
            return value;
        }
        let dst = self.register();
        self.instructions.push(NCOp::Cast {
            dst: dst.clone(),
            source_type,
            target_type: target_type.clone(),
            operand: value,
        });
        dst
    }

    fn expression_type(&self, expression: &Expression) -> Type {
        match expression {
            Expression::Literal(Literal::Number(number)) => {
                if number.contains('.') {
                    Type::Float
                } else {
                    Type::I64
                }
            }
            Expression::Literal(Literal::Bool(_)) => Type::Bool,
            Expression::Literal(Literal::String(_)) => Type::String,
            Expression::Identifier(name) => self.variables.get(name).cloned().unwrap_or(Type::I64),
            Expression::FunctionCall { name, .. } => self
                .functions
                .get(name)
                .and_then(|signature| signature.1.clone())
                .unwrap_or(Type::Int),
            Expression::EnumInit { enum_name, .. } => Type::Custom(enum_name.clone()),
            Expression::BinaryOp { left, operator, .. } => {
                if matches!(
                    operator,
                    BinaryOperator::Eq
                        | BinaryOperator::Neq
                        | BinaryOperator::Lt
                        | BinaryOperator::Le
                        | BinaryOperator::Gt
                        | BinaryOperator::Ge
                        | BinaryOperator::And
                        | BinaryOperator::Or
                ) {
                    Type::Bool
                } else {
                    self.expression_type(left)
                }
            }
            Expression::UnaryOp { operand, .. } => self.expression_type(operand),
            Expression::Cast { target_type, .. } => target_type.clone(),
            Expression::Assign { value, .. } => self.expression_type(value),
            Expression::StructInit { name, .. } => Type::Custom(name.clone()),
            Expression::FieldAccess { object, field } => match self.expression_type(object) {
                Type::Custom(name) => self
                    .struct_fields
                    .get(&name)
                    .and_then(|fields| fields.iter().find(|decl| decl.name == *field))
                    .map(|decl| decl.field_type.clone())
                    .unwrap_or(Type::I64),
                _ => Type::I64,
            },
            Expression::Res => Type::I64,
        }
    }

    fn field_assignment_path(
        &self,
        target: &Expression,
    ) -> Option<(String, String, Vec<(String, usize, Type)>, Type)> {
        fn collect(
            lowerer: &NCLowerer,
            expression: &Expression,
            path: &mut Vec<(String, usize, Type)>,
        ) -> Option<(String, Type)> {
            match expression {
                Expression::Identifier(name) => {
                    Some((name.clone(), lowerer.variables.get(name)?.clone()))
                }
                Expression::FieldAccess { object, field } => {
                    let (root, object_type) = collect(lowerer, object, path)?;
                    let Type::Custom(type_name) = object_type else {
                        return None;
                    };
                    let (index, field_type) = lowerer
                        .struct_fields
                        .get(&type_name)?
                        .iter()
                        .enumerate()
                        .find(|(_, declaration)| declaration.name == *field)
                        .map(|(index, declaration)| (index, declaration.field_type.clone()))?;
                    path.push((type_name, index, field_type.clone()));
                    Some((root, field_type))
                }
                _ => None,
            }
        }

        let mut path = Vec::new();
        let (variable, field_type) = collect(self, target, &mut path)?;
        let Type::Custom(object_type) = self.variables.get(&variable)? else {
            return None;
        };
        Some((variable, object_type.clone(), path, field_type))
    }

    fn current_return_type(&self) -> Option<Type> {
        self.return_type.clone()
    }
    fn register(&mut self) -> String {
        let name = format!("r{}", self.next_register);
        self.next_register += 1;
        name
    }
    fn label(&mut self, prefix: &str) -> String {
        let name = format!("{}_{}", prefix, self.next_label);
        self.next_label += 1;
        name
    }
}

impl NCProgram {
    /// Formato textual `.nc` (lossless): sirve para escribir NC a mano y
    /// para volver a parsearlo con `crate::nc::parse_nc_text`.
    pub fn to_text(&self) -> String {
        let mut output = Vec::new();
        for structure in &self.structs {
            let fields = structure
                .fields
                .iter()
                .map(|field| format!("{}: {}", field.name, type_name(&field.field_type)))
                .collect::<Vec<_>>()
                .join(", ");
            output.push(format!("struct {} {{ {} }}", structure.name, fields));
        }
        for enumeration in &self.enums {
            let variants = enumeration
                .variants
                .iter()
                .map(|variant| {
                    if variant.fields.is_empty() {
                        variant.name.clone()
                    } else {
                        format!(
                            "{}({})",
                            variant.name,
                            variant
                                .fields
                                .iter()
                                .map(type_name)
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");
            output.push(format!("enum {} {{ {} }}", enumeration.name, variants));
        }
        for function in &self.functions {
            let mut params = function
                .params
                .iter()
                .map(|param| format!("{}:{}", param.name, type_name(&param.param_type)))
                .collect::<Vec<_>>();
            if function.is_variadic {
                params.push("...".to_string());
            }
            let params = params.join(", ");
            let ret = function
                .return_type
                .as_ref()
                .map(type_name)
                .unwrap_or_else(|| "void".to_string());
            let mut header = format!("func {}({}) -> {}", function.name, params, ret);
            if function.is_extern {
                header.push_str(" extern");
                if let Some(abi) = &function.abi {
                    header.push_str(&format!(" \"{}\"", abi));
                }
            }
            output.push(header);
            for (name, ty) in &function.locals {
                output.push(format!("  local {}: {}", name, type_name(ty)));
            }
            for instruction in &function.instructions {
                output.push(format!("  {}", instruction_text(instruction)));
            }
            output.push("end".to_string());
        }
        output.join("\n")
    }
}

fn type_name(ty: &Type) -> String {
    match ty {
        Type::Int => "int".to_string(),
        Type::I64 => "i64".to_string(),
        Type::U64 => "u64".to_string(),
        Type::I32 => "i32".to_string(),
        Type::U32 => "u32".to_string(),
        Type::Float => "float".to_string(),
        Type::Bool => "bool".to_string(),
        Type::String => "string".to_string(),
        Type::Custom(name) => name.clone(),
    }
}

fn instruction_text(instruction: &NCOp) -> String {
    match instruction {
        NCOp::Constant { dst, ty, value } => {
            let literal = match value {
                Literal::String(text) => format!("{:?}", text),
                Literal::Bool(flag) => flag.to_string(),
                Literal::Number(text) => text.clone(),
            };
            format!("{}:{} = const {}", dst, type_name(ty), literal)
        }
        NCOp::Load { dst, variable, ty } => {
            format!("{}:{} = load {}", dst, type_name(ty), variable)
        }
        NCOp::Store { variable, src } => format!("store {}, {}", variable, src),
        NCOp::Binary {
            dst,
            operator,
            ty,
            left,
            right,
        } => format!(
            "{}:{} = {:?} {}, {}",
            dst,
            type_name(ty),
            operator,
            left,
            right
        ),
        NCOp::Unary {
            dst,
            operator,
            ty,
            operand,
        } => format!("{}:{} = {:?} {}", dst, type_name(ty), operator, operand),
        NCOp::Cast {
            dst,
            source_type,
            target_type,
            operand,
        } => format!(
            "{}:{} = cast {} {}",
            dst,
            type_name(target_type),
            type_name(source_type),
            operand
        ),
        NCOp::Call {
            dst,
            name,
            args,
            return_type,
        } => {
            let arguments = args
                .iter()
                .map(|(register, ty)| format!("{}:{}", register, type_name(ty)))
                .collect::<Vec<_>>()
                .join(", ");
            match (dst, return_type) {
                (Some(register), Some(ty)) => format!(
                    "{}:{} = call {}({})",
                    register,
                    type_name(ty),
                    name,
                    arguments
                ),
                (Some(register), None) => {
                    format!("{} = call {}({})", register, name, arguments)
                }
                (None, _) => format!("call {}({})", name, arguments),
            }
        }
        NCOp::Label(name) => format!("{}:", name),
        NCOp::Jump(target) => format!("jump {}", target),
        NCOp::Branch {
            condition,
            when_true,
            when_false,
        } => format!("branch {}, {}, {}", condition, when_true, when_false),
        NCOp::Return { value, .. } => match value {
            Some(register) => format!("return {}", register),
            None => "return".to_string(),
        },
        NCOp::Assert { condition } => format!("assert {}", condition),
        NCOp::Panic { message } => format!("panic {}", message),
        NCOp::StructInit { dst, ty, fields } => {
            let entries = fields
                .iter()
                .map(|(index, register, field_type)| {
                    format!("{}:{}:{}", index, register, type_name(field_type))
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("{} = struct {} {{{}}}", dst, ty, entries)
        }
        NCOp::FieldAccess {
            dst,
            object,
            object_type,
            field_index,
            field_type,
        } => format!(
            "{}:{} = field {} {} {}",
            dst,
            type_name(field_type),
            object_type,
            object,
            field_index
        ),
        NCOp::SetField {
            object_variable,
            object_type,
            path,
            value,
            ..
        } => {
            let entries = path
                .iter()
                .map(|(owner, index, field_type)| {
                    format!("{}:{}:{}", owner, index, type_name(field_type))
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "set_field {} {} {{{}}} {}",
                object_variable, object_type, entries, value
            )
        }
        NCOp::EnumInit {
            dst,
            enum_type,
            variant_index,
            values,
        } => {
            let entries = values
                .iter()
                .map(|(register, value_type)| {
                    format!("{}:{}", register, type_name(value_type))
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("{} = enum {}::{} {{{}}}", dst, enum_type, variant_index, entries)
        }
        NCOp::EnumTag {
            dst,
            object,
            enum_type,
        } => format!("{} = enum_tag {} {}", dst, enum_type, object),
        NCOp::EnumPayload {
            dst,
            object,
            enum_type,
            payload_index,
            payload_type,
        } => format!(
            "{}:{} = enum_payload {} {} {}",
            dst,
            type_name(payload_type),
            object,
            enum_type,
            payload_index
        ),
    }
}
