// src/llvm/ir_generator.rs

use crate::parser::ast::*;
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
struct FnSig {
    params: Vec<String>,
    ret: String,
    return_type: Option<Type>,
    is_variadic: bool,
}

fn is_prelude_strcmp<T: AsRef<str>>(
    name: &str,
    ret: &str,
    params: &[T],
    is_variadic: bool,
) -> bool {
    name == "strcmp"
        && ret == "i32"
        && !is_variadic
        && params.len() == 2
        && params[0].as_ref() == "i8*"
        && params[1].as_ref() == "i8*"
}

pub struct LLVMGenerator {
    pub output: Vec<String>,
    pub temp_counter: usize,
    pub label_counter: usize,
    pub var_pointers: HashMap<String, String>,
    var_types: HashMap<String, String>,
    param_types: HashMap<String, String>,
    local_semantic_types: HashMap<String, Type>,
    param_semantic_types: HashMap<String, Type>,
    loop_stack: Vec<(String, String)>,
    fn_sigs: HashMap<String, FnSig>,
    string_literals: HashMap<String, (String, usize)>,
    string_literal_order: Vec<String>,
    current_block: Option<String>,
    library_mode: bool,
}

pub fn validate_supported(program: &Program) -> Result<(), String> {
    for item in &program.items {
        match item {
            ModuleItem::Import(_) => {}
            ModuleItem::Declaration(Declaration::Function(function)) => {
                if function.contracts.ensures.len() > 0 {
                    return Err(format!(
                        "función '{}': las postcondiciones no se verifican en tiempo de ejecución",
                        function.name
                    ));
                }
                let mut local_names = function
                    .params
                    .iter()
                    .map(|param| param.name.clone())
                    .collect::<HashSet<_>>();
                validate_statements(&function.body, function.is_extern, false, &mut local_names)?;
                if !function.is_extern
                    && function.return_type.is_some()
                    && !block_always_returns(&function.body)
                {
                    return Err(format!(
                        "función '{}': no todas las rutas devuelven un valor",
                        function.name
                    ));
                }
            }
            ModuleItem::Declaration(Declaration::Variable(_)) => {
                return Err("variables globales todavía no están implementadas en LLVM".to_string());
            }
            ModuleItem::Declaration(Declaration::Constant(_)) => {
                return Err(
                    "las constantes de módulo deben resolverse durante la compilación".to_string(),
                );
            }
            ModuleItem::Declaration(Declaration::Struct(_)) => {}
            ModuleItem::Declaration(Declaration::Enum(enumeration)) => {
                for variant in &enumeration.variants {
                    if variant.fields.iter().any(|ty| {
                        !matches!(
                            ty,
                            Type::Int
                                | Type::I64
                                | Type::U64
                                | Type::I32
                                | Type::U32
                                | Type::Float
                                | Type::Bool
                                | Type::String
                        )
                    }) {
                        return Err(format!(
                            "enum '{}': tipo de payload no admitido",
                            enumeration.name
                        ));
                    }
                }
            }
        }
    }
    validate_struct_layouts(program)?;
    Ok(())
}

fn validate_struct_layouts(program: &Program) -> Result<(), String> {
    let structs = program
        .items
        .iter()
        .filter_map(|item| match item {
            ModuleItem::Declaration(Declaration::Struct(structure)) => {
                Some((structure.name.as_str(), structure))
            }
            _ => None,
        })
        .collect::<HashMap<_, _>>();
    fn visit(
        name: &str,
        structs: &HashMap<&str, &StructDecl>,
        visiting: &mut HashSet<String>,
        visited: &mut HashSet<String>,
    ) -> Result<(), String> {
        if visited.contains(name) || !structs.contains_key(name) {
            return Ok(());
        }
        if !visiting.insert(name.to_string()) {
            return Err(format!(
                "struct '{}': ciclos de campos por valor no están permitidos",
                name
            ));
        }
        for field in &structs[name].fields {
            if let Type::Custom(field_type) = &field.field_type {
                visit(field_type, structs, visiting, visited)?;
            }
        }
        visiting.remove(name);
        visited.insert(name.to_string());
        Ok(())
    }

    let mut visiting = HashSet::new();
    let mut visited = HashSet::new();
    for name in structs.keys() {
        visit(name, &structs, &mut visiting, &mut visited)?;
    }
    Ok(())
}

fn validate_statements(
    statements: &[Statement],
    is_extern: bool,
    in_loop: bool,
    local_names: &mut HashSet<String>,
) -> Result<(), String> {
    if is_extern {
        return Ok(());
    }
    for statement in statements {
        match statement {
            Statement::VarDecl(variable) => {
                if !local_names.insert(variable.name.clone()) {
                    return Err(format!(
                        "variable '{}': ya fue declarada en este ámbito",
                        variable.name
                    ));
                }
                if let Some(expression) = &variable.initializer {
                    validate_expression(expression)?;
                }
            }
            Statement::Assignment { value, .. } => validate_expression(value)?,
            Statement::Expression(Expression::Assign { target, value }) => {
                let assignable = matches!(target.as_ref(), Expression::Identifier(_))
                    || field_access_root(target).is_some();
                if !assignable {
                    return Err(
                        "la asignación de expresiones requiere una variable o uno de sus campos"
                            .to_string(),
                    );
                }
                validate_expression(value)?;
            }
            Statement::Expression(expression) => validate_expression(expression)?,
            Statement::Return(Some(expression))
            | Statement::Assert(expression)
            | Statement::Panic(expression) => validate_expression(expression)?,
            Statement::Return(None) => {}
            Statement::Break if !in_loop => {
                return Err("`break` solo se puede usar dentro de un bucle".to_string())
            }
            Statement::Continue if !in_loop => {
                return Err("`continue` solo se puede usar dentro de un bucle".to_string())
            }
            Statement::Break | Statement::Continue => {}
            Statement::While(loop_statement) => {
                validate_expression(&loop_statement.condition)?;
                validate_statements(&loop_statement.body, false, true, &mut HashSet::new())?;
            }
            Statement::If(conditional) => {
                validate_expression(&conditional.condition)?;
                validate_statements(&conditional.then_block, false, in_loop, &mut HashSet::new())?;
                for (condition, block) in &conditional.elif_blocks {
                    validate_expression(condition)?;
                    validate_statements(block, false, in_loop, &mut HashSet::new())?;
                }
                if let Some(block) = &conditional.else_block {
                    validate_statements(block, false, in_loop, &mut HashSet::new())?;
                }
            }
            Statement::For(loop_statement) => {
                validate_expression(&loop_statement.iterator)?;
                let Some(end) = &loop_statement.range_end else {
                    return Err("`for` requiere un rango numérico `inicio..fin`".to_string());
                };
                validate_expression(end)?;
                let mut for_names = HashSet::from([loop_statement.variable.clone()]);
                validate_statements(&loop_statement.body, false, true, &mut for_names)?;
            }
            Statement::Match(match_statement) => {
                validate_expression(&match_statement.subject)?;
                for arm in &match_statement.arms {
                    if let Pattern::Guard(_, guard) = &arm.pattern {
                        validate_expression(guard)?;
                    }
                    validate_expression(&arm.body)?;
                }
            }
        }
    }
    Ok(())
}

fn field_access_root(expression: &Expression) -> Option<&str> {
    let mut current = expression;
    while let Expression::FieldAccess { object, .. } = current {
        current = object;
    }
    match current {
        Expression::Identifier(name) => Some(name),
        _ => None,
    }
}

fn validate_expression(expression: &Expression) -> Result<(), String> {
    match expression {
        Expression::StructInit { fields, .. } => {
            for (_, value) in fields {
                validate_expression(value)?;
            }
        }
        Expression::EnumInit { args, .. } => {
            for argument in args {
                validate_expression(argument)?;
            }
        }
        Expression::FieldAccess { object, .. } => validate_expression(object)?,
        Expression::BinaryOp {
            left,
            operator,
            right,
        } => {
            if matches!(operator, BinaryOperator::In) {
                return Err("el operador `in` todavía no está implementado en LLVM".to_string());
            }
            validate_expression(left)?;
            validate_expression(right)?;
        }
        Expression::UnaryOp { operand, .. } | Expression::Cast { expr: operand, .. } => {
            validate_expression(operand)?
        }
        Expression::FunctionCall { args, .. } => {
            for argument in args {
                validate_expression(argument)?;
            }
        }
        Expression::Assign { .. } => {
            return Err(
                "asignación dentro de otra expresión todavía no está implementada".to_string(),
            )
        }
        Expression::Literal(_) | Expression::Identifier(_) | Expression::Res => {}
    }
    Ok(())
}

fn block_always_returns(statements: &[Statement]) -> bool {
    match statements.last() {
        Some(Statement::Return(_)) | Some(Statement::Panic(_)) => true,
        Some(Statement::If(conditional)) if conditional.elif_blocks.is_empty() => {
            conditional.else_block.as_ref().is_some_and(|else_block| {
                block_always_returns(&conditional.then_block) && block_always_returns(else_block)
            })
        }
        _ => false,
    }
}

impl LLVMGenerator {
    /// Generates LLVM exclusively from the typed NC intermediate representation.
    pub fn generate_nc(&mut self, program: &crate::nc::NCProgram) -> String {
        use crate::nc::NCOp;
        self.output.clear();
        self.fn_sigs.clear();
        self.string_literals.clear();
        self.string_literal_order.clear();
        for function in &program.functions {
            let ret = function
                .return_type
                .as_ref()
                .map(type_to_llvm)
                .unwrap_or_else(|| "void".into());
            let params = function
                .params
                .iter()
                .map(|p| type_to_llvm(&p.param_type))
                .collect::<Vec<_>>();
            self.fn_sigs.insert(
                function.name.clone(),
                FnSig {
                    params,
                    ret,
                    return_type: function.return_type.clone(),
                    is_variadic: function.is_variadic,
                },
            );
            for op in &function.instructions {
                if let NCOp::Constant {
                    value: Literal::String(value),
                    ..
                } = op
                {
                    if !self.string_literals.contains_key(value) {
                        let label = format!(".str.nc.{}", self.string_literal_order.len());
                        self.string_literals
                            .insert(value.clone(), (label, value.len() + 1));
                        self.string_literal_order.push(value.clone());
                    }
                }
            }
        }
        for structure in &program.structs {
            let fields = structure
                .fields
                .iter()
                .map(|field| type_to_llvm(&field.field_type))
                .collect::<Vec<_>>()
                .join(", ");
            self.emit(format!("%{} = type {{ {} }}", structure.name, fields));
        }
        for enumeration in &program.enums {
            let payload_count = enumeration
                .variants
                .iter()
                .map(|variant| variant.fields.len())
                .max()
                .unwrap_or(0);
            self.emit(format!(
                "%{} = type {{ i32, [{} x i64] }}",
                enumeration.name, payload_count
            ));
        }
        self.emit("declare void @abort()");
        self.emit("declare i32 @fflush(i8*)");
        self.emit("declare i32 @dprintf(i32, i8*, ...)");
        self.emit("declare i32 @strcmp(i8*, i8*)");
        self.emit("declare {i64, i1} @llvm.sadd.with.overflow.i64(i64, i64)");
        self.emit("declare {i64, i1} @llvm.ssub.with.overflow.i64(i64, i64)");
        self.emit("declare {i64, i1} @llvm.smul.with.overflow.i64(i64, i64)");
        self.emit("declare {i64, i1} @llvm.uadd.with.overflow.i64(i64, i64)");
        self.emit("declare {i64, i1} @llvm.usub.with.overflow.i64(i64, i64)");
        self.emit("declare {i64, i1} @llvm.umul.with.overflow.i64(i64, i64)");
        self.emit("declare {i32, i1} @llvm.sadd.with.overflow.i32(i32, i32)");
        self.emit("declare {i32, i1} @llvm.ssub.with.overflow.i32(i32, i32)");
        self.emit("declare {i32, i1} @llvm.smul.with.overflow.i32(i32, i32)");
        self.emit("declare {i32, i1} @llvm.uadd.with.overflow.i32(i32, i32)");
        self.emit("declare {i32, i1} @llvm.usub.with.overflow.i32(i32, i32)");
        self.emit("declare {i32, i1} @llvm.umul.with.overflow.i32(i32, i32)");
        self.emit("@.str.panic_format = private unnamed_addr constant [4 x i8] c\"%s\\0A\\00\"");
        let panic_linkage = if self.library_mode { "internal " } else { "" };
        self.emit(format!(
            "define {}void @noa_panic(i8* %msg) {{",
            panic_linkage
        ));
        self.emit("entry:");
        self.emit("  call i32 @fflush(i8* null)");
        self.emit("  call i32 (i32, i8*, ...) @dprintf(i32 2, i8* getelementptr inbounds ([4 x i8], [4 x i8]* @.str.panic_format, i32 0, i32 0), i8* %msg)");
        self.emit("  call void @abort()");
        self.emit("  unreachable");
        self.emit("}");
        self.emit("@.str.req_failed = private unnamed_addr constant [11 x i8] c\"req failed\\00\"");
        self.emit("@.str.integer_overflow = private unnamed_addr constant [17 x i8] c\"integer overflow\\00\"");
        self.emit("@.str.division_by_zero = private unnamed_addr constant [17 x i8] c\"division by zero\\00\"");
        for value in self.string_literal_order.clone() {
            let (label, size) = self.string_literals[&value].clone();
            self.emit(format!(
                "@{} = private unnamed_addr constant [{} x i8] c\"{}\\00\", align 1",
                label,
                size,
                llvm_string_bytes(&value)
            ));
        }
        for function in &program.functions {
            let ret = function
                .return_type
                .as_ref()
                .map(type_to_llvm)
                .unwrap_or_else(|| "void".into());
            let params = function
                .params
                .iter()
                .map(|p| format!("{} %{}", type_to_llvm(&p.param_type), p.name))
                .collect::<Vec<_>>()
                .join(", ");
            if function.is_extern {
                let arg_tys = params
                    .split(", ")
                    .filter(|s| !s.is_empty())
                    .map(|s| s.split_whitespace().next().unwrap())
                    .collect::<Vec<_>>();
                let sig = if function.is_variadic {
                    if arg_tys.is_empty() {
                        "(...)".to_string()
                    } else {
                        format!("({}, ...)", arg_tys.join(", "))
                    }
                } else {
                    format!("({})", arg_tys.join(", "))
                };
                if !is_prelude_strcmp(&function.name, &ret, &arg_tys, function.is_variadic) {
                    self.emit(format!("declare {} @{}{}", ret, function.name, sig));
                }
                continue;
            }
            self.var_pointers.clear();
            self.var_types.clear();
            self.temp_counter = 0;
            let is_main = function.name == "main";
            let llvm_ret = if is_main && ret == "void" {
                "i32"
            } else {
                &ret
            };
            let linkage = if self.library_mode && function.abi.as_deref() != Some("C") {
                "internal "
            } else {
                ""
            };
            self.emit(format!(
                "define {}{} @{}({}) {{",
                linkage, llvm_ret, function.name, params
            ));
            self.emit("entry:");
            for (name, ty) in function
                .params
                .iter()
                .map(|p| (&p.name, &p.param_type))
                .chain(function.locals.iter().map(|(n, t)| (n, t)))
            {
                let slot = format!("%slot.{}", name);
                let llty = type_to_llvm(ty);
                self.var_pointers.insert(name.clone(), slot.clone());
                self.var_types.insert(name.clone(), llty.clone());
                self.emit(format!("  {} = alloca {}", slot, llty));
            }
            for param in &function.params {
                self.emit(format!(
                    "  store {} %{}, {}* %slot.{}",
                    type_to_llvm(&param.param_type),
                    param.name,
                    type_to_llvm(&param.param_type),
                    param.name
                ));
            }
            self.emit("  br label %nc.start");
            self.emit("nc.start:");
            let mut regs: HashMap<String, (String, Type)> = HashMap::new();
            let mut terminated = false;
            for op in &function.instructions {
                if terminated && !matches!(op, NCOp::Label(_)) {
                    continue;
                }
                if let NCOp::Label(label) = op {
                    if !terminated {
                        self.emit(format!("  br label %{}", label));
                    }
                    self.emit(format!("{}:", label));
                    terminated = false;
                    continue;
                }
                match op {
                    NCOp::Constant { dst, ty, value } => {
                        let out = format!("%nc{}", self.temp_counter);
                        self.temp_counter += 1;
                        match value {
                            Literal::Number(n) => {
                                if *ty == Type::Float {
                                    self.emit(format!("  {} = fadd double 0.0, {}", out, n));
                                } else {
                                    self.emit(format!(
                                        "  {} = add {} 0, {}",
                                        out,
                                        type_to_llvm(ty),
                                        n
                                    ));
                                }
                            }
                            Literal::Bool(b) => self.emit(format!(
                                "  {} = xor i1 {}, false",
                                out,
                                if *b { "true" } else { "false" }
                            )),
                            Literal::String(s) => {
                                let (label, size) = self.string_literals[s].clone();
                                self.emit(format!("  {} = getelementptr inbounds [{} x i8], [{} x i8]* @{}, i64 0, i64 0",out,size,size,label));
                            }
                        }
                        regs.insert(dst.clone(), (out, ty.clone()));
                    }
                    NCOp::Load { dst, variable, ty } => {
                        let out = format!("%nc{}", self.temp_counter);
                        self.temp_counter += 1;
                        let p = self
                            .var_pointers
                            .get(variable)
                            .cloned()
                            .unwrap_or_else(|| format!("%slot.{}", variable));
                        let t = type_to_llvm(ty);
                        self.emit(format!("  {} = load {}, {}* {}", out, t, t, p));
                        regs.insert(dst.clone(), (out, ty.clone()));
                    }
                    NCOp::Store { variable, src } => {
                        if let Some((v, t)) = regs.get(src) {
                            let p = self
                                .var_pointers
                                .get(variable)
                                .cloned()
                                .unwrap_or_else(|| format!("%slot.{}", variable));
                            let lt = type_to_llvm(t);
                            self.emit(format!("  store {} {}, {}* {}", lt, v, lt, p));
                        }
                    }
                    NCOp::Jump(label) => {
                        self.emit(format!("  br label %{}", label));
                        terminated = true;
                    }
                    NCOp::Label(_) => unreachable!(),
                    NCOp::Branch {
                        condition,
                        when_true,
                        when_false,
                    } => {
                        if let Some((v, _)) = regs.get(condition) {
                            self.emit(format!(
                                "  br i1 {}, label %{}, label %{}",
                                v, when_true, when_false
                            ));
                            terminated = true;
                        }
                    }
                    NCOp::Return { value, .. } => {
                        if let Some(reg) = value {
                            if let Some((v, t)) = regs.get(reg) {
                                self.emit(format!("  ret {} {}", type_to_llvm(t), v));
                                terminated = true;
                            }
                        } else if is_main {
                            self.emit("  ret i32 0");
                            terminated = true;
                        } else {
                            self.emit("  ret void");
                            terminated = true;
                        }
                    }
                    NCOp::Assert { condition } => {
                        if let Some((v, _)) = regs.get(condition) {
                            let ok = format!("%assert{}", self.temp_counter);
                            self.temp_counter += 1;
                            let yes = format!("assert.ok{}", self.label_counter);
                            let no = format!("assert.fail{}", self.label_counter);
                            self.label_counter += 1;
                            self.emit(format!("  {} = icmp ne i1 {}, false", ok, v));
                            self.emit(format!("  br i1 {}, label %{}, label %{}", ok, yes, no));
                            self.emit(format!("{}:", no));
                            self.emit("  call void @noa_panic(i8* getelementptr inbounds ([11 x i8], [11 x i8]* @.str.req_failed, i32 0, i32 0))");
                            self.emit("  unreachable");
                            self.emit(format!("{}:", yes));
                            terminated = false;
                        }
                    }
                    NCOp::Binary {
                        dst,
                        operator,
                        ty,
                        left,
                        right,
                    } => {
                        if let (Some((a, _)), Some((b, _))) = (regs.get(left), regs.get(right)) {
                            let out = format!("%nc{}", self.temp_counter);
                            self.temp_counter += 1;
                            let t = type_to_llvm(ty);
                            let is_float = *ty == Type::Float;
                            let unsigned = matches!(ty, Type::U64 | Type::U32);
                            let is_comparison = matches!(
                                operator,
                                BinaryOperator::Eq
                                    | BinaryOperator::Neq
                                    | BinaryOperator::Lt
                                    | BinaryOperator::Le
                                    | BinaryOperator::Gt
                                    | BinaryOperator::Ge
                            );
                            if *ty == Type::String && is_comparison {
                                let strcmp_out = format!("%nc{}", self.temp_counter);
                                self.temp_counter += 1;
                                self.emit(format!(
                                    "  {} = call i32 @strcmp(i8* {}, i8* {})",
                                    strcmp_out, a, b
                                ));
                                let predicate = match operator {
                                    BinaryOperator::Eq => "eq",
                                    BinaryOperator::Neq => "ne",
                                    BinaryOperator::Lt => "slt",
                                    BinaryOperator::Le => "sle",
                                    BinaryOperator::Gt => "sgt",
                                    BinaryOperator::Ge => "sge",
                                    _ => unreachable!(),
                                };
                                self.emit(format!(
                                    "  {} = icmp {} i32 {}, 0",
                                    out, predicate, strcmp_out
                                ));
                                regs.insert(dst.clone(), (out, Type::Bool));
                                continue;
                            }
                            if let Some(value) =
                                self.emit_checked_integer_operation(ty, operator, a, b)
                            {
                                regs.insert(dst.clone(), (value, ty.clone()));
                                continue;
                            }
                            let op = match operator {
                                BinaryOperator::Add => {
                                    if is_float {
                                        "fadd"
                                    } else {
                                        "add"
                                    }
                                }
                                BinaryOperator::Sub => {
                                    if is_float {
                                        "fsub"
                                    } else {
                                        "sub"
                                    }
                                }
                                BinaryOperator::Mul => {
                                    if is_float {
                                        "fmul"
                                    } else {
                                        "mul"
                                    }
                                }
                                BinaryOperator::Div => {
                                    if is_float {
                                        "fdiv"
                                    } else if unsigned {
                                        "udiv"
                                    } else {
                                        "sdiv"
                                    }
                                }
                                BinaryOperator::Mod => {
                                    if is_float {
                                        "frem"
                                    } else if unsigned {
                                        "urem"
                                    } else {
                                        "srem"
                                    }
                                }
                                BinaryOperator::Eq => {
                                    if is_float {
                                        "fcmp oeq"
                                    } else {
                                        "icmp eq"
                                    }
                                }
                                BinaryOperator::Neq => {
                                    if is_float {
                                        "fcmp one"
                                    } else {
                                        "icmp ne"
                                    }
                                }
                                BinaryOperator::Lt => {
                                    if is_float {
                                        "fcmp olt"
                                    } else if unsigned {
                                        "icmp ult"
                                    } else {
                                        "icmp slt"
                                    }
                                }
                                BinaryOperator::Le => {
                                    if is_float {
                                        "fcmp ole"
                                    } else if unsigned {
                                        "icmp ule"
                                    } else {
                                        "icmp sle"
                                    }
                                }
                                BinaryOperator::Gt => {
                                    if is_float {
                                        "fcmp ogt"
                                    } else if unsigned {
                                        "icmp ugt"
                                    } else {
                                        "icmp sgt"
                                    }
                                }
                                BinaryOperator::Ge => {
                                    if is_float {
                                        "fcmp oge"
                                    } else if unsigned {
                                        "icmp uge"
                                    } else {
                                        "icmp sge"
                                    }
                                }
                                BinaryOperator::And => "and",
                                BinaryOperator::Or => "or",
                                BinaryOperator::In => continue,
                            };
                            let result_ty = if matches!(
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
                                ty.clone()
                            };
                            self.emit(format!("  {} = {} {} {}, {}", out, op, t, a, b));
                            regs.insert(dst.clone(), (out, result_ty));
                        }
                    }
                    NCOp::Unary {
                        dst,
                        operator,
                        ty,
                        operand,
                    } => {
                        if let Some((v, _)) = regs.get(operand) {
                            if *operator == UnaryOperator::Neg {
                                if let Some(value) = self.emit_checked_integer_negation(ty, v) {
                                    regs.insert(dst.clone(), (value, ty.clone()));
                                    continue;
                                }
                            }
                            let out = format!("%nc{}", self.temp_counter);
                            self.temp_counter += 1;
                            let t = type_to_llvm(ty);
                            if *operator == UnaryOperator::Not {
                                self.emit(format!("  {} = xor i1 {}, true", out, v));
                            } else if *ty == Type::Float {
                                self.emit(format!("  {} = fneg {} {}", out, t, v));
                            } else {
                                self.emit(format!("  {} = sub {} 0, {}", out, t, v));
                            }
                            regs.insert(dst.clone(), (out, ty.clone()));
                        }
                    }
                    NCOp::Call {
                        dst,
                        name,
                        args,
                        return_type,
                    } => {
                        let argtext = args
                            .iter()
                            .filter_map(|(r, t)| {
                                regs.get(r)
                                    .map(|(v, _)| format!("{} {}", type_to_llvm(t), v))
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        let variadic = self
                            .fn_sigs
                            .get(name)
                            .map(|s| s.is_variadic)
                            .unwrap_or(false);
                        let fn_ty = if variadic {
                            let tys = args
                                .iter()
                                .filter_map(|(r, t)| {
                                    if regs.contains_key(r) {
                                        Some(type_to_llvm(t))
                                    } else {
                                        None
                                    }
                                })
                                .collect::<Vec<_>>();
                            if tys.is_empty() {
                                "(...)".to_string()
                            } else {
                                format!("({}, ...)", tys.join(", "))
                            }
                        } else {
                            String::new()
                        };
                        if let Some(rt) = return_type {
                            let out = format!("%nc{}", self.temp_counter);
                            self.temp_counter += 1;
                            if variadic {
                                self.emit(format!(
                                    "  {} = call {} {} @{}({})",
                                    out,
                                    type_to_llvm(rt),
                                    fn_ty,
                                    name,
                                    argtext
                                ));
                            } else {
                                self.emit(format!(
                                    "  {} = call {} @{}({})",
                                    out,
                                    type_to_llvm(rt),
                                    name,
                                    argtext
                                ));
                            }
                            if let Some(dst) = dst {
                                regs.insert(dst.clone(), (out, rt.clone()));
                            }
                        } else if variadic {
                            self.emit(format!("  call void {} @{}({})", fn_ty, name, argtext));
                        } else {
                            self.emit(format!("  call void @{}({})", name, argtext));
                        }
                    }
                    NCOp::Cast {
                        dst,
                        source_type,
                        target_type,
                        operand,
                    } => {
                        if let Some((v, _)) = regs.get(operand) {
                            let out = format!("%nc{}", self.temp_counter);
                            self.temp_counter += 1;
                            let src = type_to_llvm(source_type);
                            let target = type_to_llvm(target_type);
                            let instruction = cast_instruction(source_type, target_type);
                            if instruction == "icmp ne" {
                                self.emit(format!("  {} = icmp ne {} {}, 0", out, src, v));
                            } else if instruction == "identity" {
                                self.emit(format!("  {} = add {} {}, 0", out, src, v));
                            } else {
                                self.emit(format!(
                                    "  {} = {} {} {} to {}",
                                    out, instruction, src, v, target
                                ));
                            }
                            regs.insert(dst.clone(), (out, target_type.clone()));
                        }
                    }
                    NCOp::Panic { message } => {
                        if let Some((v, _)) = regs.get(message) {
                            self.emit(format!("  call void @noa_panic(i8* {})", v));
                            self.emit("  unreachable");
                            terminated = true;
                        }
                    }
                    NCOp::StructInit { dst, ty, fields } => {
                        let llvm_ty = type_to_llvm(&Type::Custom(ty.clone()));
                        let mut aggregate = "zeroinitializer".to_string();
                        for (index, register, field_type) in fields {
                            if let Some((value, _)) = regs.get(register) {
                                let out = format!("%nc{}", self.temp_counter);
                                self.temp_counter += 1;
                                self.emit(format!(
                                    "  {} = insertvalue {} {}, {} {}, {}",
                                    out,
                                    llvm_ty,
                                    aggregate,
                                    type_to_llvm(field_type),
                                    value,
                                    index
                                ));
                                aggregate = out;
                            }
                        }
                        regs.insert(dst.clone(), (aggregate, Type::Custom(ty.clone())));
                    }
                    NCOp::FieldAccess {
                        dst,
                        object,
                        object_type,
                        field_index,
                        field_type,
                    } => {
                        if let Some((value, _)) = regs.get(object) {
                            let out = format!("%nc{}", self.temp_counter);
                            self.temp_counter += 1;
                            self.emit(format!(
                                "  {} = extractvalue {} {}, {}",
                                out,
                                type_to_llvm(&Type::Custom(object_type.clone())),
                                value,
                                field_index
                            ));
                            regs.insert(dst.clone(), (out, field_type.clone()));
                        }
                    }
                    NCOp::SetField {
                        object_variable,
                        object_type,
                        path,
                        value,
                        field_type: _,
                    } => {
                        let pointer = self
                            .var_pointers
                            .get(object_variable)
                            .cloned()
                            .unwrap_or_else(|| format!("%slot.{}", object_variable));
                        if let Some((field_value, _)) = regs.get(value) {
                            let root_type = type_to_llvm(&Type::Custom(object_type.clone()));
                            let mut aggregate_type = object_type.clone();
                            let mut aggregate_value = format!("%nc{}", self.temp_counter);
                            self.temp_counter += 1;
                            self.emit(format!(
                                "  {} = load {}, {}* {}",
                                aggregate_value, root_type, root_type, pointer
                            ));

                            let mut parents = Vec::new();
                            for (position, (owner_type, field_index, field_type)) in
                                path.iter().take(path.len().saturating_sub(1)).enumerate()
                            {
                                let owner_llvm = type_to_llvm(&Type::Custom(owner_type.clone()));
                                let extracted = format!("%nc{}", self.temp_counter);
                                self.temp_counter += 1;
                                self.emit(format!(
                                    "  {} = extractvalue {} {}, {}",
                                    extracted, owner_llvm, aggregate_value, field_index
                                ));
                                parents.push((
                                    owner_type.clone(),
                                    *field_index,
                                    field_type.clone(),
                                    aggregate_value,
                                ));
                                aggregate_value = extracted;
                                aggregate_type = path[position + 1].0.clone();
                            }

                            if let Some((_, field_index, field_type)) = path.last() {
                                let aggregate_llvm =
                                    type_to_llvm(&Type::Custom(aggregate_type.clone()));
                                let updated = format!("%nc{}", self.temp_counter);
                                self.temp_counter += 1;
                                self.emit(format!(
                                    "  {} = insertvalue {} {}, {} {}, {}",
                                    updated,
                                    aggregate_llvm,
                                    aggregate_value,
                                    type_to_llvm(field_type),
                                    field_value,
                                    field_index
                                ));
                                aggregate_value = updated;
                            }

                            for (owner_type, field_index, field_type, parent_value) in
                                parents.into_iter().rev()
                            {
                                let owner_llvm = type_to_llvm(&Type::Custom(owner_type));
                                let updated = format!("%nc{}", self.temp_counter);
                                self.temp_counter += 1;
                                self.emit(format!(
                                    "  {} = insertvalue {} {}, {} {}, {}",
                                    updated,
                                    owner_llvm,
                                    parent_value,
                                    type_to_llvm(&field_type),
                                    aggregate_value,
                                    field_index
                                ));
                                aggregate_value = updated;
                            }
                            self.emit(format!(
                                "  store {} {}, {}* {}",
                                root_type, aggregate_value, root_type, pointer
                            ));
                        }
                    }
                    NCOp::EnumInit {
                        dst,
                        enum_type,
                        variant_index,
                        values,
                    } => {
                        let llvm_ty = type_to_llvm(&Type::Custom(enum_type.clone()));
                        let mut aggregate = "zeroinitializer".to_string();
                        let tag = format!("%nc{}", self.temp_counter);
                        self.temp_counter += 1;
                        self.emit(format!(
                            "  {} = insertvalue {} {}, i32 {}, 0",
                            tag, llvm_ty, aggregate, variant_index
                        ));
                        aggregate = tag;
                        for (index, (register, value_type)) in values.iter().enumerate() {
                            if let Some((value, _)) = regs.get(register) {
                                let encoded = match value_type {
                                    Type::I64 | Type::Int | Type::U64 => value.clone(),
                                    Type::I32 | Type::U32 => {
                                        let out = format!("%nc{}", self.temp_counter);
                                        self.temp_counter += 1;
                                        self.emit(format!("  {} = zext i32 {} to i64", out, value));
                                        out
                                    }
                                    Type::Bool => {
                                        let out = format!("%nc{}", self.temp_counter);
                                        self.temp_counter += 1;
                                        self.emit(format!("  {} = zext i1 {} to i64", out, value));
                                        out
                                    }
                                    Type::Float => {
                                        let out = format!("%nc{}", self.temp_counter);
                                        self.temp_counter += 1;
                                        self.emit(format!(
                                            "  {} = bitcast double {} to i64",
                                            out, value
                                        ));
                                        out
                                    }
                                    Type::String => {
                                        let out = format!("%nc{}", self.temp_counter);
                                        self.temp_counter += 1;
                                        self.emit(format!(
                                            "  {} = ptrtoint i8* {} to i64",
                                            out, value
                                        ));
                                        out
                                    }
                                    Type::Custom(_) => continue,
                                };
                                let out = format!("%nc{}", self.temp_counter);
                                self.temp_counter += 1;
                                self.emit(format!(
                                    "  {} = insertvalue {} {}, i64 {}, 1, {}",
                                    out, llvm_ty, aggregate, encoded, index
                                ));
                                aggregate = out;
                            }
                        }
                        regs.insert(dst.clone(), (aggregate, Type::Custom(enum_type.clone())));
                    }
                    NCOp::EnumTag {
                        dst,
                        object,
                        enum_type,
                    } => {
                        if let Some((value, _)) = regs.get(object) {
                            let out = format!("%nc{}", self.temp_counter);
                            self.temp_counter += 1;
                            self.emit(format!(
                                "  {} = extractvalue {} {}, 0",
                                out,
                                type_to_llvm(&Type::Custom(enum_type.clone())),
                                value
                            ));
                            regs.insert(dst.clone(), (out, Type::I32));
                        }
                    }
                    NCOp::EnumPayload {
                        dst,
                        object,
                        enum_type,
                        payload_index,
                        payload_type,
                    } => {
                        if let Some((value, _)) = regs.get(object) {
                            let bits = format!("%nc{}", self.temp_counter);
                            self.temp_counter += 1;
                            self.emit(format!(
                                "  {} = extractvalue {} {}, 1, {}",
                                bits,
                                type_to_llvm(&Type::Custom(enum_type.clone())),
                                value,
                                payload_index
                            ));
                            let out = match payload_type {
                                Type::I64 | Type::Int | Type::U64 => bits,
                                Type::I32 | Type::U32 => {
                                    let out = format!("%nc{}", self.temp_counter);
                                    self.temp_counter += 1;
                                    self.emit(format!("  {} = trunc i64 {} to i32", out, bits));
                                    out
                                }
                                Type::Bool => {
                                    let out = format!("%nc{}", self.temp_counter);
                                    self.temp_counter += 1;
                                    self.emit(format!("  {} = trunc i64 {} to i1", out, bits));
                                    out
                                }
                                Type::Float => {
                                    let out = format!("%nc{}", self.temp_counter);
                                    self.temp_counter += 1;
                                    self.emit(format!(
                                        "  {} = bitcast i64 {} to double",
                                        out, bits
                                    ));
                                    out
                                }
                                Type::String => {
                                    let out = format!("%nc{}", self.temp_counter);
                                    self.temp_counter += 1;
                                    self.emit(format!("  {} = inttoptr i64 {} to i8*", out, bits));
                                    out
                                }
                                Type::Custom(_) => continue,
                            };
                            regs.insert(dst.clone(), (out, payload_type.clone()));
                        }
                    }
                }
            }
            if !terminated {
                if is_main {
                    self.emit(format!("  ret {} 0", llvm_ret));
                } else if llvm_ret == "void" {
                    self.emit("  ret void");
                } else {
                    self.emit("  unreachable");
                }
            }
            self.emit("}");
        }
        self.output.join("\n")
    }

    pub fn new() -> Self {
        LLVMGenerator {
            output: Vec::new(),
            temp_counter: 0,
            label_counter: 0,
            var_pointers: HashMap::new(),
            var_types: HashMap::new(),
            param_types: HashMap::new(),
            local_semantic_types: HashMap::new(),
            param_semantic_types: HashMap::new(),
            loop_stack: Vec::new(),
            fn_sigs: HashMap::new(),
            string_literals: HashMap::new(),
            string_literal_order: Vec::new(),
            current_block: None,
            library_mode: false,
        }
    }

    pub fn set_library_mode(&mut self, enabled: bool) {
        self.library_mode = enabled;
    }

    pub fn generate(&mut self, program: &Program) -> String {
        self.output.clear();
        self.fn_sigs.clear();
        self.string_literal_order = collect_string_literals(program);
        self.string_literals.clear();
        for (index, value) in self.string_literal_order.iter().enumerate() {
            self.string_literals.insert(
                value.clone(),
                (format!(".str.literal.{index}"), value.len() + 1),
            );
        }

        self.emit("; =========================================================");
        self.emit("; Código LLVM IR generado por el compilador noa");
        self.emit("; Verificación Semántica, noaDO y Matemática: PASADAS");
        self.emit("; =========================================================");
        self.emit("");
        self.emit("declare void @abort()");
        self.emit("declare i32 @fflush(i8*)");
        self.emit("declare i32 @dprintf(i32, i8*, ...)");
        self.emit("declare i32 @strcmp(i8*, i8*)");
        self.emit("declare {i64, i1} @llvm.sadd.with.overflow.i64(i64, i64)");
        self.emit("declare {i64, i1} @llvm.ssub.with.overflow.i64(i64, i64)");
        self.emit("declare {i64, i1} @llvm.smul.with.overflow.i64(i64, i64)");
        self.emit("declare {i64, i1} @llvm.uadd.with.overflow.i64(i64, i64)");
        self.emit("declare {i64, i1} @llvm.usub.with.overflow.i64(i64, i64)");
        self.emit("declare {i64, i1} @llvm.umul.with.overflow.i64(i64, i64)");
        self.emit("declare {i32, i1} @llvm.sadd.with.overflow.i32(i32, i32)");
        self.emit("declare {i32, i1} @llvm.ssub.with.overflow.i32(i32, i32)");
        self.emit("declare {i32, i1} @llvm.smul.with.overflow.i32(i32, i32)");
        self.emit("declare {i32, i1} @llvm.uadd.with.overflow.i32(i32, i32)");
        self.emit("declare {i32, i1} @llvm.usub.with.overflow.i32(i32, i32)");
        self.emit("declare {i32, i1} @llvm.umul.with.overflow.i32(i32, i32)");
        self.emit("@.str.panic_format = private unnamed_addr constant [4 x i8] c\"%s\\0A\\00\"");
        self.emit("define void @noa_panic(i8* %msg) {");
        self.emit("entry:");
        self.emit("  call i32 @fflush(i8* null)");
        self.emit("  call i32 (i32, i8*, ...) @dprintf(i32 2, i8* getelementptr inbounds ([4 x i8], [4 x i8]* @.str.panic_format, i32 0, i32 0), i8* %msg)");
        self.emit("  call void @abort()");
        self.emit("  unreachable");
        self.emit("}");
        self.emit("");
        self.emit("@.str.req_failed = private unnamed_addr constant [11 x i8] c\"req failed\\00\"");
        self.emit("@.str.integer_overflow = private unnamed_addr constant [17 x i8] c\"integer overflow\\00\"");
        self.emit("@.str.division_by_zero = private unnamed_addr constant [17 x i8] c\"division by zero\\00\"");
        self.emit("");
        for value in self.string_literal_order.clone() {
            let (name, length) = self.string_literals[&value].clone();
            self.emit(format!(
                "@{} = private unnamed_addr constant [{} x i8] c\"{}\\00\", align 1",
                name,
                length,
                llvm_string_bytes(&value)
            ));
        }
        self.emit("");

        // registrar firmas y declarar externs
        for item in &program.items {
            if let ModuleItem::Declaration(Declaration::Function(func)) = item {
                let ret = func
                    .return_type
                    .as_ref()
                    .map(type_to_llvm)
                    .unwrap_or_else(|| "void".to_string());
                let params = func
                    .params
                    .iter()
                    .map(|p| type_to_llvm(&p.param_type))
                    .collect::<Vec<_>>();
                self.fn_sigs.insert(
                    func.name.clone(),
                    FnSig {
                        params: params.clone(),
                        ret: ret.clone(),
                        return_type: func.return_type.clone(),
                        is_variadic: func.is_variadic,
                    },
                );
                if func.is_extern && !is_prelude_strcmp(&func.name, &ret, &params, func.is_variadic)
                {
                    let mut declaration_params = params.clone();
                    if func.is_variadic {
                        declaration_params.push("...".to_string());
                    }
                    self.emit(format!(
                        "declare {} @{}({})",
                        ret,
                        func.name,
                        declaration_params.join(", ")
                    ));
                }
            }
        }
        self.emit("");

        for item in &program.items {
            if let ModuleItem::Declaration(Declaration::Function(func)) = item {
                if !func.is_extern {
                    self.generate_function(func);
                }
            }
        }

        self.output.join("\n")
    }

    fn generate_function(&mut self, func: &FunctionDecl) {
        self.var_pointers.clear();
        self.var_types.clear();
        self.param_types.clear();
        self.local_semantic_types.clear();
        self.param_semantic_types.clear();
        self.loop_stack.clear();
        self.temp_counter = 0;
        self.label_counter = 0;

        let mut ret_type = func
            .return_type
            .as_ref()
            .map(type_to_llvm)
            .unwrap_or_else(|| "void".to_string());
        let is_main = func.name == "main";
        if is_main && ret_type == "void" {
            ret_type = "i32".to_string();
        }
        let params_llvm: Vec<String> = func
            .params
            .iter()
            .map(|p| format!("{} %{}", type_to_llvm(&p.param_type), p.name))
            .collect();
        for param in &func.params {
            self.param_types
                .insert(param.name.clone(), type_to_llvm(&param.param_type));
            self.param_semantic_types
                .insert(param.name.clone(), param.param_type.clone());
        }
        let linkage = if func.is_public || is_main {
            ""
        } else {
            "internal "
        };

        self.emit(format!(
            "define {}{} @{}({}) {{",
            linkage,
            ret_type,
            func.name,
            params_llvm.join(", ")
        ));
        self.emit("entry:");

        self.allocate_function_locals(&func.body);

        for req in &func.contracts.requires {
            let cond_reg = self.gen_expression(req);
            let fail_label = self.new_label();
            let cont_label = self.new_label();
            self.emit(format!(
                "  br i1 {}, label %{}, label %{}",
                cond_reg, cont_label, fail_label
            ));

            self.emit(format!("{}:", fail_label));
            self.emit("  call void @noa_panic(i8* getelementptr inbounds ([11 x i8], [11 x i8]* @.str.req_failed, i32 0, i32 0))");
            self.emit("  unreachable");

            self.emit(format!("{}:", cont_label));
        }

        self.generate_block(&func.body, &ret_type);

        if !self.last_is_terminator() {
            if ret_type == "void" {
                self.emit("  ret void");
            } else if ret_type == "i32" && is_main && func.return_type.is_none() {
                self.emit("  ret i32 0");
            } else {
                self.emit(format!("  ret {} 0", ret_type));
            }
        }

        self.emit("}");
        self.emit("");
    }

    fn generate_block(&mut self, statements: &[Statement], ret_type: &str) {
        for stmt in statements {
            if self.last_is_terminator() {
                break;
            }
            match stmt {
                Statement::VarDecl(var) => {
                    let llvm_type = var.var_type.as_ref().map(type_to_llvm).unwrap_or_else(|| {
                        var.initializer
                            .as_ref()
                            .map(|expr| self.expression_llvm_type(expr))
                            .unwrap_or_else(|| "i64".to_string())
                    });
                    let ptr = self
                        .var_pointers
                        .get(&var.name)
                        .cloned()
                        .unwrap_or_else(|| {
                            let ptr = format!("%{}_ptr_{}", var.name, self.temp_counter);
                            self.temp_counter += 1;
                            self.var_pointers.insert(var.name.clone(), ptr.clone());
                            self.var_types.insert(var.name.clone(), llvm_type.clone());
                            let semantic_type = var.var_type.clone().unwrap_or_else(|| {
                                var.initializer
                                    .as_ref()
                                    .map(|value| self.expression_semantic_type(value))
                                    .unwrap_or(Type::I64)
                            });
                            self.local_semantic_types
                                .insert(var.name.clone(), semantic_type);
                            self.emit(format!("  {} = alloca {}", ptr, llvm_type));
                            ptr
                        });

                    if let Some(init) = &var.initializer {
                        let val_reg = self.gen_expression(init);
                        self.emit(format!(
                            "  store {} {}, {}* {}",
                            llvm_type, val_reg, llvm_type, ptr
                        ));
                    } else {
                        let zero = match llvm_type.as_str() {
                            "double" => "0.0",
                            "i1" => "0",
                            "i8*" => "null",
                            _ => "0",
                        };
                        self.emit(format!(
                            "  store {} {}, {}* {}",
                            llvm_type, zero, llvm_type, ptr
                        ));
                    }
                }
                Statement::Assignment { target, value, .. } => {
                    if let Some(ptr) = self.var_pointers.get(target).cloned() {
                        let val_reg = self.gen_expression(value);
                        let llvm_type = self
                            .var_types
                            .get(target)
                            .cloned()
                            .unwrap_or_else(|| "i64".to_string());
                        self.emit(format!(
                            "  store {} {}, {}* {}",
                            llvm_type, val_reg, llvm_type, ptr
                        ));
                    }
                }
                Statement::Expression(Expression::Assign { target, value }) => {
                    if let Expression::Identifier(name) = target.as_ref() {
                        if let Some(ptr) = self.var_pointers.get(name).cloned() {
                            let val_reg = self.gen_expression(value);
                            let llvm_type = self
                                .var_types
                                .get(name)
                                .cloned()
                                .unwrap_or_else(|| "i64".to_string());
                            self.emit(format!(
                                "  store {} {}, {}* {}",
                                llvm_type, val_reg, llvm_type, ptr
                            ));
                        }
                    }
                }
                Statement::Expression(expr) => {
                    self.gen_expression(expr);
                }
                Statement::Return(expr) => {
                    if let Some(e) = expr {
                        let val_reg = self.gen_expression(e);
                        let rt = if ret_type == "void" { "i64" } else { ret_type };
                        self.emit(format!("  ret {} {}", rt, val_reg));
                    } else {
                        if ret_type == "void" {
                            self.emit("  ret void");
                        } else {
                            self.emit(format!("  ret {} 0", ret_type));
                        }
                    }
                }
                Statement::While(while_stmt) => {
                    let cond_label = self.new_label();
                    let body_label = self.new_label();
                    let end_label = self.new_label();

                    self.emit(format!("  br label %{}", cond_label));
                    self.emit(format!("{}:", cond_label));

                    let cond_reg = self.gen_expression(&while_stmt.condition);
                    self.emit(format!(
                        "  br i1 {}, label %{}, label %{}",
                        cond_reg, body_label, end_label
                    ));

                    self.emit(format!("{}:", body_label));
                    self.loop_stack
                        .push((cond_label.clone(), end_label.clone()));
                    self.generate_block(&while_stmt.body, ret_type);
                    self.loop_stack.pop();
                    if !self.last_is_terminator() {
                        self.emit(format!("  br label %{}", cond_label));
                    }

                    self.emit(format!("{}:", end_label));
                }
                Statement::If(if_stmt) => {
                    let then_label = self.new_label();
                    let end_label = self.new_label();
                    let else_label = if if_stmt.else_block.is_some() {
                        self.new_label()
                    } else {
                        end_label.clone()
                    };

                    let cond_reg = self.gen_expression(&if_stmt.condition);
                    self.emit(format!(
                        "  br i1 {}, label %{}, label %{}",
                        cond_reg, then_label, else_label
                    ));

                    self.emit(format!("{}:", then_label));
                    self.generate_block(&if_stmt.then_block, ret_type);
                    if !self.last_is_terminator() {
                        self.emit(format!("  br label %{}", end_label));
                    }

                    if let Some(else_block) = &if_stmt.else_block {
                        self.emit(format!("{}:", else_label));
                        self.generate_block(else_block, ret_type);
                        if !self.last_is_terminator() {
                            self.emit(format!("  br label %{}", end_label));
                        }
                    }

                    self.emit(format!("{}:", end_label));
                }
                Statement::Break => {
                    if let Some((_, end_label)) = self.loop_stack.last() {
                        self.emit(format!("  br label %{}", end_label));
                    }
                }
                Statement::Continue => {
                    if let Some((condition_label, _)) = self.loop_stack.last() {
                        self.emit(format!("  br label %{}", condition_label));
                    }
                }
                Statement::Assert(expression) => {
                    let condition = self.gen_expression(expression);
                    let pass_label = self.new_label();
                    let fail_label = self.new_label();
                    self.emit(format!(
                        "  br i1 {}, label %{}, label %{}",
                        condition, pass_label, fail_label
                    ));
                    self.emit(format!("{}:", fail_label));
                    self.emit("  call void @noa_panic(i8* getelementptr inbounds ([11 x i8], [11 x i8]* @.str.req_failed, i32 0, i32 0))");
                    self.emit("  unreachable");
                    self.emit(format!("{}:", pass_label));
                }
                Statement::Panic(expression) => {
                    let message = self.gen_expression(expression);
                    self.emit(format!("  call void @noa_panic(i8* {})", message));
                    self.emit("  unreachable");
                }
                _ => {}
            }
        }
    }

    fn allocate_function_locals(&mut self, statements: &[Statement]) {
        let mut variables = Vec::new();
        collect_local_declarations(statements, &mut variables);
        for variable in variables {
            if self.var_pointers.contains_key(&variable.name) {
                continue;
            }
            let llvm_type = variable
                .var_type
                .as_ref()
                .map(type_to_llvm)
                .unwrap_or_else(|| {
                    variable
                        .initializer
                        .as_ref()
                        .map(|expr| self.expression_llvm_type(expr))
                        .unwrap_or_else(|| "i64".to_string())
                });
            let pointer = format!("%{}_ptr_{}", variable.name, self.temp_counter);
            self.temp_counter += 1;
            self.emit(format!("  {} = alloca {}", pointer, llvm_type));
            self.var_pointers.insert(variable.name.clone(), pointer);
            self.var_types.insert(variable.name.clone(), llvm_type);
            let semantic_type = variable.var_type.clone().unwrap_or_else(|| {
                variable
                    .initializer
                    .as_ref()
                    .map(|expr| self.expression_semantic_type(expr))
                    .unwrap_or(Type::I64)
            });
            self.local_semantic_types
                .insert(variable.name.clone(), semantic_type);
        }
    }

    fn gen_expression(&mut self, expr: &Expression) -> String {
        match expr {
            Expression::Literal(Literal::Number(n)) => {
                if n.contains('.') {
                    let reg = self.new_temp();
                    self.emit(format!("  {} = fadd double 0.0, {}", reg, n));
                    reg
                } else {
                    let reg = self.new_temp();
                    self.emit(format!("  {} = add i64 0, {}", reg, n));
                    reg
                }
            }
            Expression::Literal(Literal::Bool(b)) => {
                let reg = self.new_temp();
                let val = if *b { "1" } else { "0" };
                self.emit(format!("  {} = add i1 0, {}", reg, val));
                reg
            }
            Expression::Literal(Literal::String(value)) => {
                let (name, length) = self
                    .string_literals
                    .get(value)
                    .expect("string literal must be collected before LLVM generation");
                format!(
                    "getelementptr inbounds ([{} x i8], [{} x i8]* @{}, i32 0, i32 0)",
                    length, length, name
                )
            }
            Expression::Identifier(name) => {
                let reg = self.new_temp();
                if let Some(ptr) = self.var_pointers.get(name).cloned() {
                    let llvm_type = self
                        .var_types
                        .get(name)
                        .cloned()
                        .unwrap_or_else(|| "i64".to_string());
                    self.emit(format!(
                        "  {} = load {}, {}* {}",
                        reg, llvm_type, llvm_type, ptr
                    ));
                    reg
                } else if name == "res" {
                    "%0".to_string()
                } else {
                    format!("%{}", name)
                }
            }
            Expression::BinaryOp {
                left,
                operator,
                right,
            } => {
                if matches!(operator, BinaryOperator::And | BinaryOperator::Or) {
                    return self.gen_short_circuit_expression(left, operator, right);
                }
                let operand_type = self.expression_llvm_type(left);
                let unsigned = matches!(self.expression_semantic_type(left), Type::U64 | Type::U32);
                let l_reg = self.gen_expression(left);
                let r_reg = self.gen_expression(right);
                let res_reg = self.new_temp();
                let floating = operand_type == "double";
                let string_operand = operand_type == "i8*";
                let comparison = matches!(
                    operator,
                    BinaryOperator::Eq
                        | BinaryOperator::Neq
                        | BinaryOperator::Lt
                        | BinaryOperator::Le
                        | BinaryOperator::Gt
                        | BinaryOperator::Ge
                );
                if string_operand && comparison {
                    let strcmp_reg = self.new_temp();
                    self.emit(format!(
                        "  {} = call i32 @strcmp(i8* {}, i8* {})",
                        strcmp_reg, l_reg, r_reg
                    ));
                    let predicate = match operator {
                        BinaryOperator::Eq => "eq",
                        BinaryOperator::Neq => "ne",
                        BinaryOperator::Lt => "slt",
                        BinaryOperator::Le => "sle",
                        BinaryOperator::Gt => "sgt",
                        BinaryOperator::Ge => "sge",
                        _ => unreachable!(),
                    };
                    self.emit(format!(
                        "  {} = icmp {} i32 {}, 0",
                        res_reg, predicate, strcmp_reg
                    ));
                    return res_reg;
                }
                let semantic_type = self.expression_semantic_type(left);
                if let Some(value) =
                    self.emit_checked_integer_operation(&semantic_type, operator, &l_reg, &r_reg)
                {
                    return value;
                }
                let opcode = match operator {
                    BinaryOperator::Add if floating => "fadd double".to_string(),
                    BinaryOperator::Sub if floating => "fsub double".to_string(),
                    BinaryOperator::Mul if floating => "fmul double".to_string(),
                    BinaryOperator::Div if floating => "fdiv double".to_string(),
                    BinaryOperator::Div if unsigned => format!("udiv {}", operand_type),
                    BinaryOperator::Mod if floating => "frem double".to_string(),
                    BinaryOperator::Mod if unsigned => format!("urem {}", operand_type),
                    BinaryOperator::Add => format!("add {}", operand_type),
                    BinaryOperator::Sub => format!("sub {}", operand_type),
                    BinaryOperator::Mul => format!("mul {}", operand_type),
                    BinaryOperator::Div => format!("sdiv {}", operand_type),
                    BinaryOperator::Mod => format!("srem {}", operand_type),
                    BinaryOperator::And => "and i1".to_string(),
                    BinaryOperator::Or => "or i1".to_string(),
                    _ => "add i64".to_string(),
                };
                if comparison {
                    let predicate = match operator {
                        BinaryOperator::Eq => {
                            if floating {
                                "oeq"
                            } else {
                                "eq"
                            }
                        }
                        BinaryOperator::Neq => {
                            if floating {
                                "une"
                            } else {
                                "ne"
                            }
                        }
                        BinaryOperator::Lt => {
                            if floating {
                                "olt"
                            } else if unsigned {
                                "ult"
                            } else {
                                "slt"
                            }
                        }
                        BinaryOperator::Le => {
                            if floating {
                                "ole"
                            } else if unsigned {
                                "ule"
                            } else {
                                "sle"
                            }
                        }
                        BinaryOperator::Gt => {
                            if floating {
                                "ogt"
                            } else if unsigned {
                                "ugt"
                            } else {
                                "sgt"
                            }
                        }
                        BinaryOperator::Ge => {
                            if floating {
                                "oge"
                            } else if unsigned {
                                "uge"
                            } else {
                                "sge"
                            }
                        }
                        _ => unreachable!(),
                    };
                    let opcode = if floating { "fcmp" } else { "icmp" };
                    self.emit(format!(
                        "  {} = {} {} {} {}, {}",
                        res_reg, opcode, predicate, operand_type, l_reg, r_reg
                    ));
                } else {
                    self.emit(format!("  {} = {} {}, {}", res_reg, opcode, l_reg, r_reg));
                }
                res_reg
            }
            Expression::FunctionCall { name, args } => {
                let sig = self.fn_sigs.get(name).cloned();
                let (ret, param_tys, is_variadic) = if let Some(s) = sig {
                    (s.ret, s.params, s.is_variadic)
                } else {
                    (
                        "i64".to_string(),
                        vec!["i64".to_string(); args.len()],
                        false,
                    )
                };
                let mut args_llvm = Vec::new();
                let mut arg_tys = Vec::new();
                for (i, a) in args.iter().enumerate() {
                    let ty = param_tys.get(i).cloned().unwrap_or_else(|| {
                        if is_variadic {
                            self.expression_llvm_type(a)
                        } else {
                            "i64".to_string()
                        }
                    });
                    arg_tys.push(ty.clone());
                    args_llvm.push(format!("{} {}", ty, self.gen_expression(a)));
                }
                let fn_ty = if is_variadic {
                    if arg_tys.is_empty() {
                        "(...)".to_string()
                    } else {
                        format!("({}, ...)", arg_tys.join(", "))
                    }
                } else {
                    String::new()
                };
                if ret == "void" {
                    if is_variadic {
                        self.emit(format!(
                            "  call void {} @{}({})",
                            fn_ty,
                            name,
                            args_llvm.join(", ")
                        ));
                    } else {
                        self.emit(format!("  call void @{}({})", name, args_llvm.join(", ")));
                    }
                    "0".to_string()
                } else {
                    let res_reg = self.new_temp();
                    if is_variadic {
                        self.emit(format!(
                            "  {} = call {} {} @{}({})",
                            res_reg,
                            ret,
                            fn_ty,
                            name,
                            args_llvm.join(", ")
                        ));
                    } else {
                        self.emit(format!(
                            "  {} = call {} @{}({})",
                            res_reg,
                            ret,
                            name,
                            args_llvm.join(", ")
                        ));
                    }
                    res_reg
                }
            }
            Expression::UnaryOp { operator, operand } => {
                if *operator == UnaryOperator::Neg {
                    if let Expression::Literal(Literal::Number(number)) = operand.as_ref() {
                        return self.gen_expression(&Expression::Literal(Literal::Number(
                            format!("-{}", number),
                        )));
                    }
                }
                let value_type = self.expression_llvm_type(operand);
                let value = self.gen_expression(operand);
                match operator {
                    UnaryOperator::Neg if value_type == "double" => {
                        let result = self.new_temp();
                        self.emit(format!("  {} = fneg double {}", result, value));
                        result
                    }
                    UnaryOperator::Neg => {
                        let ty = self.expression_semantic_type(operand);
                        if let Some(result) = self.emit_checked_integer_negation(&ty, &value) {
                            return result;
                        }
                        let result = self.new_temp();
                        self.emit(format!(
                            "  {} = sub {} 0, {}",
                            result,
                            type_to_llvm(&ty),
                            value
                        ));
                        result
                    }
                    UnaryOperator::Not => {
                        let result = self.new_temp();
                        self.emit(format!("  {} = xor i1 {}, true", result, value));
                        result
                    }
                }
            }
            Expression::Cast { expr, target_type } => {
                let from = self.expression_llvm_type(expr);
                let to = type_to_llvm(target_type);
                let value = self.gen_expression(expr);
                if from == to {
                    return value;
                }
                let result = self.new_temp();
                let instruction = match (from.as_str(), to.as_str()) {
                    ("i64", "double") => "sitofp i64",
                    ("double", "i64") => "fptosi double",
                    _ => return value,
                };
                self.emit(format!(
                    "  {} = {} {} to {}",
                    result, instruction, value, to
                ));
                result
            }
            _ => "0".to_string(),
        }
    }

    fn expression_llvm_type(&self, expr: &Expression) -> String {
        match expr {
            Expression::Literal(Literal::Number(number)) => if number.contains('.') {
                "double"
            } else {
                "i64"
            }
            .to_string(),
            Expression::Literal(Literal::Bool(_)) => "i1".to_string(),
            Expression::Literal(Literal::String(_)) => "i8*".to_string(),
            Expression::Identifier(name) => self
                .var_types
                .get(name)
                .or_else(|| self.param_types.get(name))
                .cloned()
                .unwrap_or_else(|| "i64".to_string()),
            Expression::FunctionCall { name, .. } => self
                .fn_sigs
                .get(name)
                .map(|signature| signature.ret.clone())
                .unwrap_or_else(|| "i64".to_string()),
            Expression::Cast { target_type, .. } => type_to_llvm(target_type),
            Expression::UnaryOp { operand, .. } => self.expression_llvm_type(operand),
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
                    "i1".to_string()
                } else {
                    self.expression_llvm_type(left)
                }
            }
            _ => "i64".to_string(),
        }
    }

    fn expression_semantic_type(&self, expression: &Expression) -> Type {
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
            Expression::Identifier(name) => self
                .local_semantic_types
                .get(name)
                .or_else(|| self.param_semantic_types.get(name))
                .cloned()
                .unwrap_or(Type::I64),
            Expression::FunctionCall { name, .. } => self
                .fn_sigs
                .get(name)
                .and_then(|signature| signature.return_type.clone())
                .unwrap_or(Type::Int),
            Expression::Cast { target_type, .. } => target_type.clone(),
            Expression::UnaryOp { operand, .. } => self.expression_semantic_type(operand),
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
                    self.expression_semantic_type(left)
                }
            }
            _ => Type::Int,
        }
    }

    fn emit_checked_integer_operation(
        &mut self,
        ty: &Type,
        operator: &BinaryOperator,
        left: &str,
        right: &str,
    ) -> Option<String> {
        let width = match ty {
            Type::I32 | Type::U32 => 32,
            Type::Int | Type::I64 | Type::U64 => 64,
            _ => return None,
        };
        let llvm_type = type_to_llvm(ty);
        let unsigned = matches!(ty, Type::U32 | Type::U64);
        match operator {
            BinaryOperator::Add | BinaryOperator::Sub | BinaryOperator::Mul => {
                let operation = match operator {
                    BinaryOperator::Add => "add",
                    BinaryOperator::Sub => "sub",
                    BinaryOperator::Mul => "mul",
                    _ => unreachable!(),
                };
                let sign = if unsigned { "u" } else { "s" };
                let intrinsic = format!("llvm.{}{}.with.overflow.i{}", sign, operation, width);
                let pair = self.new_temp();
                let value = self.new_temp();
                let overflow = self.new_temp();
                self.emit(format!(
                    "  {} = call {{{}, i1}} @{}({} {}, {} {})",
                    pair, llvm_type, intrinsic, llvm_type, left, llvm_type, right
                ));
                self.emit(format!(
                    "  {} = extractvalue {{{}, i1}} {}, 0",
                    value, llvm_type, pair
                ));
                self.emit(format!(
                    "  {} = extractvalue {{{}, i1}} {}, 1",
                    overflow, llvm_type, pair
                ));
                self.emit_panic_if(&overflow, ".str.integer_overflow", 17);
                Some(value)
            }
            BinaryOperator::Div | BinaryOperator::Mod => {
                let zero = self.new_temp();
                self.emit(format!("  {} = icmp eq {} {}, 0", zero, llvm_type, right));
                self.emit_panic_if(&zero, ".str.division_by_zero", 17);
                if !unsigned {
                    let is_min = self.new_temp();
                    let is_negative_one = self.new_temp();
                    let is_overflow = self.new_temp();
                    let min = if width == 32 {
                        "-2147483648"
                    } else {
                        "-9223372036854775808"
                    };
                    self.emit(format!(
                        "  {} = icmp eq {} {}, {}",
                        is_min, llvm_type, left, min
                    ));
                    self.emit(format!(
                        "  {} = icmp eq {} {}, -1",
                        is_negative_one, llvm_type, right
                    ));
                    self.emit(format!(
                        "  {} = and i1 {}, {}",
                        is_overflow, is_min, is_negative_one
                    ));
                    self.emit_panic_if(&is_overflow, ".str.integer_overflow", 17);
                }
                None
            }
            _ => None,
        }
    }

    fn emit_checked_integer_negation(&mut self, ty: &Type, value: &str) -> Option<String> {
        let width = match ty {
            Type::I32 => 32,
            Type::Int | Type::I64 => 64,
            _ => return None,
        };
        let llvm_type = type_to_llvm(ty);
        let pair = self.new_temp();
        let result = self.new_temp();
        let overflow = self.new_temp();
        let intrinsic = format!("llvm.ssub.with.overflow.i{}", width);
        self.emit(format!(
            "  {} = call {{{}, i1}} @{}({} 0, {} {})",
            pair, llvm_type, intrinsic, llvm_type, llvm_type, value
        ));
        self.emit(format!(
            "  {} = extractvalue {{{}, i1}} {}, 0",
            result, llvm_type, pair
        ));
        self.emit(format!(
            "  {} = extractvalue {{{}, i1}} {}, 1",
            overflow, llvm_type, pair
        ));
        self.emit_panic_if(&overflow, ".str.integer_overflow", 17);
        Some(result)
    }

    fn gen_short_circuit_expression(
        &mut self,
        left: &Expression,
        operator: &BinaryOperator,
        right: &Expression,
    ) -> String {
        let left_value = self.gen_expression(left);
        let right_label = self.new_label();
        let short_label = self.new_label();
        let end_label = self.new_label();
        let (when_true, when_false) = if *operator == BinaryOperator::And {
            (&right_label, &short_label)
        } else {
            (&short_label, &right_label)
        };
        self.emit(format!(
            "  br i1 {}, label %{}, label %{}",
            left_value, when_true, when_false
        ));

        self.emit(format!("{}:", short_label));
        self.emit(format!("  br label %{}", end_label));

        self.emit(format!("{}:", right_label));
        let right_value = self.gen_expression(right);
        let right_end = self
            .current_block
            .clone()
            .expect("expression generation must remain in a basic block");
        self.emit(format!("  br label %{}", end_label));

        self.emit(format!("{}:", end_label));
        let result = self.new_temp();
        let short_value = if *operator == BinaryOperator::Or {
            "true"
        } else {
            "false"
        };
        self.emit(format!(
            "  {} = phi i1 [ {}, %{} ], [ {}, %{} ]",
            result, short_value, short_label, right_value, right_end
        ));
        result
    }

    fn emit_panic_if(&mut self, condition: &str, message: &str, message_len: usize) {
        let fail_label = self.new_label();
        let continue_label = self.new_label();
        self.emit(format!(
            "  br i1 {}, label %{}, label %{}",
            condition, fail_label, continue_label
        ));
        self.emit(format!("{}:", fail_label));
        self.emit(format!(
            "  call void @noa_panic(i8* getelementptr inbounds ([{} x i8], [{} x i8]* @{}, i32 0, i32 0))",
            message_len, message_len, message
        ));
        self.emit("  unreachable");
        self.emit(format!("{}:", continue_label));
    }

    fn last_is_terminator(&self) -> bool {
        self.output
            .last()
            .map(|l| {
                let t = l.trim_start();
                t.starts_with("ret ") || t.starts_with("br ") || t.starts_with("unreachable")
            })
            .unwrap_or(false)
    }

    fn emit(&mut self, line: impl Into<String>) {
        let line = line.into();
        let trimmed = line.trim();
        if trimmed.ends_with(':') && !trimmed.contains(' ') {
            self.current_block = Some(trimmed.trim_end_matches(':').to_string());
        }
        self.output.push(line);
    }

    fn new_temp(&mut self) -> String {
        let reg = format!("%t{}", self.temp_counter);
        self.temp_counter += 1;
        reg
    }

    fn new_label(&mut self) -> String {
        let label = format!("label_{}", self.label_counter);
        self.label_counter += 1;
        label
    }
}

fn collect_local_declarations<'a>(statements: &'a [Statement], output: &mut Vec<&'a VarDecl>) {
    for statement in statements {
        match statement {
            Statement::VarDecl(variable) => output.push(variable),
            Statement::If(conditional) => {
                collect_local_declarations(&conditional.then_block, output);
                for (_, block) in &conditional.elif_blocks {
                    collect_local_declarations(block, output);
                }
                if let Some(block) = &conditional.else_block {
                    collect_local_declarations(block, output);
                }
            }
            Statement::While(loop_statement) => {
                collect_local_declarations(&loop_statement.body, output);
            }
            Statement::For(loop_statement) => {
                collect_local_declarations(&loop_statement.body, output);
            }
            _ => {}
        }
    }
}

fn type_to_llvm(t: &Type) -> String {
    match t {
        Type::Int | Type::I64 | Type::U64 => "i64".to_string(),
        Type::I32 | Type::U32 => "i32".to_string(),
        Type::Float => "double".to_string(),
        Type::Bool => "i1".to_string(),
        Type::String => "i8*".to_string(),
        Type::Custom(name) => format!("%{}", name),
    }
}

fn cast_instruction(source: &Type, target: &Type) -> &'static str {
    if source == target || type_to_llvm(source) == type_to_llvm(target) {
        return "identity";
    }
    if *source == Type::Float {
        return if matches!(target, Type::U64 | Type::U32) {
            "fptoui"
        } else {
            "fptosi"
        };
    }
    if *target == Type::Float {
        return if matches!(source, Type::U64 | Type::U32 | Type::Bool) {
            "uitofp"
        } else {
            "sitofp"
        };
    }
    if *target == Type::Bool {
        return "icmp ne";
    }
    if *source == Type::Bool {
        return "zext";
    }
    match (integer_width(source), integer_width(target)) {
        (Some((from, _)), Some((to, _))) if from > to => "trunc",
        (Some((from, signed)), Some((to, _))) if from < to => {
            if signed {
                "sext"
            } else {
                "zext"
            }
        }
        _ => "identity",
    }
}

fn integer_width(ty: &Type) -> Option<(u8, bool)> {
    match ty {
        Type::I32 => Some((32, true)),
        Type::U32 => Some((32, false)),
        Type::Int | Type::I64 => Some((64, true)),
        Type::U64 => Some((64, false)),
        _ => None,
    }
}

fn collect_string_literals(program: &Program) -> Vec<String> {
    let mut strings = Vec::new();
    let mut seen = HashSet::new();

    for item in &program.items {
        match item {
            ModuleItem::Declaration(Declaration::Function(function)) => {
                for expression in function
                    .contracts
                    .requires
                    .iter()
                    .chain(function.contracts.ensures.iter())
                {
                    collect_expression_strings(expression, &mut strings, &mut seen);
                }
                for statement in &function.body {
                    collect_statement_strings(statement, &mut strings, &mut seen);
                }
            }
            ModuleItem::Declaration(Declaration::Variable(variable)) => {
                if let Some(expression) = &variable.initializer {
                    collect_expression_strings(expression, &mut strings, &mut seen);
                }
            }
            _ => {}
        }
    }

    strings
}

fn collect_statement_strings(
    statement: &Statement,
    strings: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    match statement {
        Statement::VarDecl(variable) => {
            if let Some(expression) = &variable.initializer {
                collect_expression_strings(expression, strings, seen);
            }
        }
        Statement::Assignment { value, .. } => {
            collect_expression_strings(value, strings, seen);
        }
        Statement::Expression(expression)
        | Statement::Return(Some(expression))
        | Statement::Assert(expression)
        | Statement::Panic(expression) => {
            collect_expression_strings(expression, strings, seen);
        }
        Statement::If(if_statement) => {
            collect_expression_strings(&if_statement.condition, strings, seen);
            for statement in &if_statement.then_block {
                collect_statement_strings(statement, strings, seen);
            }
            for (condition, block) in &if_statement.elif_blocks {
                collect_expression_strings(condition, strings, seen);
                for statement in block {
                    collect_statement_strings(statement, strings, seen);
                }
            }
            if let Some(block) = &if_statement.else_block {
                for statement in block {
                    collect_statement_strings(statement, strings, seen);
                }
            }
        }
        Statement::While(while_statement) => {
            collect_expression_strings(&while_statement.condition, strings, seen);
            for statement in &while_statement.body {
                collect_statement_strings(statement, strings, seen);
            }
        }
        Statement::For(for_statement) => {
            collect_expression_strings(&for_statement.iterator, strings, seen);
            if let Some(end) = &for_statement.range_end {
                collect_expression_strings(end, strings, seen);
            }
            for statement in &for_statement.body {
                collect_statement_strings(statement, strings, seen);
            }
        }
        Statement::Match(match_statement) => {
            collect_expression_strings(&match_statement.subject, strings, seen);
            for arm in &match_statement.arms {
                if let Pattern::Literal(Literal::String(value)) = &arm.pattern {
                    if seen.insert(value.clone()) {
                        strings.push(value.clone());
                    }
                }
                collect_expression_strings(&arm.body, strings, seen);
            }
        }
        Statement::Return(None) | Statement::Break | Statement::Continue => {}
    }
}

fn collect_expression_strings(
    expression: &Expression,
    strings: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    match expression {
        Expression::Literal(Literal::String(value)) => {
            if seen.insert(value.clone()) {
                strings.push(value.clone());
            }
        }
        Expression::BinaryOp { left, right, .. } => {
            collect_expression_strings(left, strings, seen);
            collect_expression_strings(right, strings, seen);
        }
        Expression::UnaryOp { operand, .. } | Expression::Cast { expr: operand, .. } => {
            collect_expression_strings(operand, strings, seen);
        }
        Expression::FunctionCall { args, .. } => {
            for argument in args {
                collect_expression_strings(argument, strings, seen);
            }
        }
        Expression::EnumInit { args, .. } => {
            for argument in args {
                collect_expression_strings(argument, strings, seen);
            }
        }
        Expression::StructInit { fields, .. } => {
            for (_, value) in fields {
                collect_expression_strings(value, strings, seen);
            }
        }
        Expression::FieldAccess { object, .. } => {
            collect_expression_strings(object, strings, seen);
        }
        Expression::Assign { target, value } => {
            collect_expression_strings(target, strings, seen);
            collect_expression_strings(value, strings, seen);
        }
        Expression::Literal(_) | Expression::Identifier(_) | Expression::Res => {}
    }
}

fn llvm_string_bytes(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("\\{byte:02X}"))
        .collect()
}
