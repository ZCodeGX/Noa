// src/nc/generator.rs

use super::instructions::NCInstruction;
use crate::parser::ast::*;

pub struct NCGenerator {
    pub output: Vec<String>,
    pub temp_counter: usize,
    pub label_counter: usize,
}

impl NCGenerator {
    pub fn new() -> Self {
        NCGenerator {
            output: Vec::new(),
            temp_counter: 0,
            label_counter: 0,
        }
    }

    pub fn generate(&mut self, program: &Program) -> String {
        for item in &program.items {
            if let ModuleItem::Declaration(Declaration::Function(func)) = item {
                self.generate_function(func);
            }
        }
        self.output.join("\n")
    }

    fn generate_function(&mut self, func: &FunctionDecl) {
        let params: Vec<(String, String)> = func
            .params
            .iter()
            .map(|p| (p.name.clone(), type_to_nc_string(&p.param_type)))
            .collect();

        let ret_type = func
            .return_type
            .as_ref()
            .map(type_to_nc_string)
            .unwrap_or_else(|| "void".to_string());

        self.output.push(
            NCInstruction::Func {
                name: func.name.clone(),
                params,
                return_type: ret_type,
            }
            .to_string(),
        );

        for req in &func.contracts.requires {
            self.output.push(
                NCInstruction::Assert {
                    condition: format!("req: {}", expr_to_nc_simple(req)),
                }
                .to_string(),
            );
        }
        for post in &func.contracts.ensures {
            self.output.push(
                NCInstruction::Assert {
                    condition: format!("post: {}", expr_to_nc_simple(post)),
                }
                .to_string(),
            );
        }

        for stmt in &func.body {
            self.generate_statement(stmt);
        }

        self.output.push(NCInstruction::EndFunc.to_string());
        self.output.push("".to_string());
    }

    fn generate_statement(&mut self, stmt: &Statement) {
        match stmt {
            Statement::VarDecl(var) => {
                if let Some(init) = &var.initializer {
                    let reg = self.new_temp();
                    self.generate_expr_to_reg(init, &reg);
                    self.output.push(
                        NCInstruction::Store {
                            dest: format!("[{}]", var.name),
                            src: reg,
                        }
                        .to_string(),
                    );
                }
            }
            Statement::Return(expr) => {
                if let Some(e) = expr {
                    let reg = self.new_temp();
                    self.generate_expr_to_reg(e, &reg);
                    self.output
                        .push(NCInstruction::Ret { value: Some(reg) }.to_string());
                } else {
                    self.output
                        .push(NCInstruction::Ret { value: None }.to_string());
                }
            }
            Statement::If(if_stmt) => self.generate_if(if_stmt),
            Statement::While(while_stmt) => self.generate_while(while_stmt),
            Statement::Match(match_stmt) => self.generate_match(match_stmt),
            Statement::Expression(expr) => {
                let reg = self.new_temp();
                self.generate_expr_to_reg(expr, &reg);
            }
            Statement::Assignment { target, value, .. } => {
                let reg = self.new_temp();
                self.generate_expr_to_reg(value, &reg);
                self.output.push(
                    NCInstruction::Store {
                        dest: format!("[{}]", target),
                        src: reg,
                    }
                    .to_string(),
                );
            }
            _ => {}
        }
    }

    fn generate_if(&mut self, if_stmt: &IfStmt) {
        let else_label = self.new_label("L_else");
        let end_label = self.new_label("L_end");

        let cond_reg = self.new_temp();
        self.generate_expr_to_reg(&if_stmt.condition, &cond_reg);
        self.output.push(
            NCInstruction::JumpIfFalse {
                cond_reg: cond_reg.clone(),
                target: else_label.clone(),
            }
            .to_string(),
        );

        for stmt in &if_stmt.then_block {
            self.generate_statement(stmt);
        }

        self.output.push(
            NCInstruction::Jump {
                target: end_label.clone(),
            }
            .to_string(),
        );
        self.output.push(
            NCInstruction::Label {
                name: else_label.clone(),
            }
            .to_string(),
        );

        if let Some(else_block) = &if_stmt.else_block {
            for stmt in else_block {
                self.generate_statement(stmt);
            }
        }

        self.output
            .push(NCInstruction::Label { name: end_label }.to_string());
    }

    fn generate_while(&mut self, while_stmt: &WhileStmt) {
        let cond_label = self.new_label("L_while_cond");
        let end_label = self.new_label("L_while_end");

        self.output.push(
            NCInstruction::Label {
                name: cond_label.clone(),
            }
            .to_string(),
        );

        let cond_reg = self.new_temp();
        self.generate_expr_to_reg(&while_stmt.condition, &cond_reg);
        self.output.push(
            NCInstruction::JumpIfFalse {
                cond_reg: cond_reg.clone(),
                target: end_label.clone(),
            }
            .to_string(),
        );

        for stmt in &while_stmt.body {
            self.generate_statement(stmt);
        }

        self.output
            .push(NCInstruction::Jump { target: cond_label }.to_string());
        self.output
            .push(NCInstruction::Label { name: end_label }.to_string());
    }

    fn generate_match(&mut self, match_stmt: &MatchStmt) {
        let subject_reg = self.new_temp();
        self.generate_expr_to_reg(&match_stmt.subject, &subject_reg);

        let end_label = self.new_label("L_match_end");
        let current_match_id = self.label_counter;
        self.label_counter += 1;

        for (i, arm) in match_stmt.arms.iter().enumerate() {
            let is_last = i == match_stmt.arms.len() - 1;
            let next_label = if is_last {
                end_label.clone()
            } else {
                format!("L_match_arm_{}_{}", current_match_id, i + 1)
            };

            match &arm.pattern {
                Pattern::Any => {
                    // Fallthrough directo al cuerpo
                }
                Pattern::Literal(lit) => {
                    let lit_reg = self.new_temp();
                    self.generate_literal_to_reg(lit, &lit_reg);
                    let cmp_reg = self.new_temp();
                    self.output.push(
                        NCInstruction::CmpEq {
                            dest: cmp_reg.clone(),
                            src1: subject_reg.clone(),
                            src2: lit_reg,
                        }
                        .to_string(),
                    );
                    self.output.push(
                        NCInstruction::JumpIfFalse {
                            cond_reg: cmp_reg,
                            target: next_label.clone(),
                        }
                        .to_string(),
                    );
                }
                _ => {
                    // Patrones complejos (Range, Guard) se pueden expandir aquí
                }
            }

            let body_reg = self.new_temp();
            self.generate_expr_to_reg(&arm.body, &body_reg);

            if !matches!(arm.pattern, Pattern::Any) {
                self.output.push(
                    NCInstruction::Jump {
                        target: end_label.clone(),
                    }
                    .to_string(),
                );
            }

            if !is_last {
                self.output
                    .push(NCInstruction::Label { name: next_label }.to_string());
            }
        }

        self.output
            .push(NCInstruction::Label { name: end_label }.to_string());
    }

    fn generate_expr_to_reg(&mut self, expr: &Expression, dest_reg: &str) {
        match expr {
            Expression::Literal(lit) => {
                self.generate_literal_to_reg(lit, dest_reg);
            }
            Expression::Identifier(name) => {
                self.output.push(
                    NCInstruction::Load {
                        dest: dest_reg.to_string(),
                        src: format!("[{}]", name),
                    }
                    .to_string(),
                );
            }
            Expression::BinaryOp {
                left,
                operator,
                right,
            } => {
                let r1 = self.new_temp();
                let r2 = self.new_temp();
                self.generate_expr_to_reg(left, &r1);
                self.generate_expr_to_reg(right, &r2);

                let op_str = match operator {
                    BinaryOperator::Add => "ADD",
                    BinaryOperator::Sub => "SUB",
                    BinaryOperator::Mul => "MUL",
                    BinaryOperator::Div => "DIV",
                    BinaryOperator::Mod => "MOD",
                    BinaryOperator::Eq => "CMP_EQ",
                    BinaryOperator::Neq => "CMP_NE",
                    BinaryOperator::Lt => "CMP_LT",
                    BinaryOperator::Le => "CMP_LE",
                    BinaryOperator::Gt => "CMP_GT",
                    BinaryOperator::Ge => "CMP_GE",
                    BinaryOperator::And => "AND",
                    BinaryOperator::Or => "OR",
                    BinaryOperator::In => "IN",
                };

                self.output
                    .push(format!("    {} {}, {}, {}", op_str, dest_reg, r1, r2));
            }
            Expression::FunctionCall { name, args } => {
                let arg_regs: Vec<String> = args
                    .iter()
                    .map(|a| {
                        let r = self.new_temp();
                        self.generate_expr_to_reg(a, &r);
                        r
                    })
                    .collect();

                self.output.push(
                    NCInstruction::Call {
                        dest: Some(dest_reg.to_string()),
                        func: name.clone(),
                        args: arg_regs,
                    }
                    .to_string(),
                );
            }
            Expression::EnumInit {
                enum_name,
                variant_name,
                args,
            } => {
                let values = args
                    .iter()
                    .map(|argument| {
                        let register = self.new_temp();
                        self.generate_expr_to_reg(argument, &register);
                        register
                    })
                    .collect::<Vec<_>>();
                self.output.push(format!(
                    "    ENUM_NEW {}, {}::{}, [{}]",
                    dest_reg,
                    enum_name,
                    variant_name,
                    values.join(", ")
                ));
            }
            Expression::FieldAccess { object, field } => {
                if let Expression::Identifier(base) = object.as_ref() {
                    self.output.push(
                        NCInstruction::Load {
                            dest: dest_reg.to_string(),
                            src: format!("[{}.{}]", base, field),
                        }
                        .to_string(),
                    );
                } else {
                    let obj_reg = self.new_temp();
                    self.generate_expr_to_reg(object, &obj_reg);
                    self.output.push(format!(
                        "    LOAD_FIELD {}, {}, {}",
                        dest_reg, obj_reg, field
                    ));
                }
            }
            Expression::StructInit { name, fields } => {
                self.output.push(format!("    STRUCT_NEW {}", name));
                for (field, value) in fields {
                    let r = self.new_temp();
                    self.generate_expr_to_reg(value, &r);
                    self.output
                        .push(format!("    SET_FIELD {}.{}, {}", name, field, r));
                }
                self.output.push(
                    NCInstruction::LoadImm {
                        dest: dest_reg.to_string(),
                        value: format!("&{}", name),
                    }
                    .to_string(),
                );
            }
            Expression::Assign { target, value } => {
                self.generate_expr_to_reg(value, dest_reg);
                match target.as_ref() {
                    Expression::FieldAccess { object, field } => {
                        if let Expression::Identifier(base) = object.as_ref() {
                            self.output.push(
                                NCInstruction::Store {
                                    dest: format!("[{}.{}]", base, field),
                                    src: dest_reg.to_string(),
                                }
                                .to_string(),
                            );
                        } else {
                            let obj_reg = self.new_temp();
                            self.generate_expr_to_reg(object, &obj_reg);
                            self.output.push(format!(
                                "    SET_FIELD {}, {}, {}",
                                obj_reg, field, dest_reg
                            ));
                        }
                    }
                    Expression::Identifier(name) => {
                        self.output.push(
                            NCInstruction::Store {
                                dest: format!("[{}]", name),
                                src: dest_reg.to_string(),
                            }
                            .to_string(),
                        );
                    }
                    _ => {}
                }
            }
            Expression::Res => {
                self.output.push(
                    NCInstruction::Load {
                        dest: dest_reg.to_string(),
                        src: "[res]".to_string(),
                    }
                    .to_string(),
                );
            }
            Expression::UnaryOp { operator, operand } => {
                let r = self.new_temp();
                self.generate_expr_to_reg(operand, &r);
                let op = match operator {
                    UnaryOperator::Not => "NOT",
                    UnaryOperator::Neg => "NEG",
                };
                self.output.push(format!("    {} {}, {}", op, dest_reg, r));
            }
            Expression::Cast { expr, target_type } => {
                let r = self.new_temp();
                self.generate_expr_to_reg(expr, &r);
                self.output.push(format!(
                    "    CAST {}, {}, {}",
                    dest_reg,
                    r,
                    type_to_nc_string(target_type)
                ));
            }
        }
    }

    fn generate_literal_to_reg(&mut self, lit: &Literal, dest_reg: &str) {
        match lit {
            Literal::Number(n) => {
                self.output.push(
                    NCInstruction::LoadImm {
                        dest: dest_reg.to_string(),
                        value: n.clone(),
                    }
                    .to_string(),
                );
            }
            Literal::Bool(b) => {
                let val = if *b { "1" } else { "0" };
                self.output.push(
                    NCInstruction::LoadImm {
                        dest: dest_reg.to_string(),
                        value: val.to_string(),
                    }
                    .to_string(),
                );
            }
            Literal::String(s) => {
                self.output.push(
                    NCInstruction::LoadImm {
                        dest: dest_reg.to_string(),
                        value: format!("\"{}\"", s),
                    }
                    .to_string(),
                );
            }
        }
    }

    fn new_temp(&mut self) -> String {
        let reg = format!("%r{}", self.temp_counter);
        self.temp_counter += 1;
        reg
    }

    fn new_label(&mut self, base: &str) -> String {
        let label = format!("{}_{}", base, self.label_counter);
        self.label_counter += 1;
        label
    }
}

fn type_to_nc_string(t: &Type) -> String {
    match t {
        Type::I64 | Type::Int => "i64".to_string(),
        Type::U64 => "u64".to_string(),
        Type::I32 => "i32".to_string(),
        Type::U32 => "u32".to_string(),
        Type::Float => "float".to_string(),
        Type::Bool => "bool".to_string(),
        Type::String => "string".to_string(),
        Type::Custom(name) => name.clone(),
    }
}

fn expr_to_nc_simple(expr: &Expression) -> String {
    match expr {
        Expression::Res => "res".to_string(),
        Expression::Identifier(n) => n.clone(),
        Expression::Literal(Literal::Number(n)) => n.clone(),
        Expression::Literal(Literal::Bool(b)) => b.to_string(),
        Expression::Literal(Literal::String(s)) => format!("\"{}\"", s),
        Expression::BinaryOp {
            left,
            operator,
            right,
        } => {
            let op = match operator {
                BinaryOperator::Add => "+",
                BinaryOperator::Sub => "-",
                BinaryOperator::Mul => "*",
                BinaryOperator::Div => "/",
                BinaryOperator::Eq => "==",
                BinaryOperator::Neq => "!=",
                BinaryOperator::Lt => "<",
                BinaryOperator::Le => "<=",
                BinaryOperator::Gt => ">",
                BinaryOperator::Ge => ">=",
                BinaryOperator::And => "and",
                BinaryOperator::Or => "or",
                BinaryOperator::Mod => "%",
                BinaryOperator::In => "in",
            };
            format!(
                "({} {} {})",
                expr_to_nc_simple(left),
                op,
                expr_to_nc_simple(right)
            )
        }
        Expression::UnaryOp { operator, operand } => {
            let op = match operator {
                UnaryOperator::Not => "not",
                UnaryOperator::Neg => "-",
            };
            format!("({} {})", op, expr_to_nc_simple(operand))
        }
        Expression::FieldAccess { object, field } => {
            format!("{}.{}", expr_to_nc_simple(object), field)
        }
        _ => "expr".to_string(),
    }
}
