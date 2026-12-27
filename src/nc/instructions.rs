// src/nc/instructions.rs

/// Instrucciones del formato intermedio .nc
#[derive(Debug, Clone)]
pub enum NCInstruction {
    // Declaración
    Func {
        name: String,
        params: Vec<(String, String)>,
        return_type: String,
    },
    EndFunc,

    // Operaciones aritméticas y lógicas
    Add {
        dest: String,
        src1: String,
        src2: String,
    },
    Sub {
        dest: String,
        src1: String,
        src2: String,
    },
    Mul {
        dest: String,
        src1: String,
        src2: String,
    },

    // Movimiento de datos
    LoadImm {
        dest: String,
        value: String,
    },
    Store {
        dest: String,
        src: String,
    }, // dest es usualmente [var_name]
    Load {
        dest: String,
        src: String,
    }, // src es usualmente [var_name]

    // Control de flujo
    Ret {
        value: Option<String>,
    },
    Call {
        dest: Option<String>,
        func: String,
        args: Vec<String>,
    },
    Label {
        name: String,
    },
    Jump {
        target: String,
    },
    JumpIfTrue {
        cond_reg: String,
        target: String,
    },
    JumpIfFalse {
        cond_reg: String,
        target: String,
    },

    // Comparaciones (devuelven bool en dest)
    CmpEq {
        dest: String,
        src1: String,
        src2: String,
    },
    CmpNe {
        dest: String,
        src1: String,
        src2: String,
    },
    CmpLt {
        dest: String,
        src1: String,
        src2: String,
    },
    CmpLe {
        dest: String,
        src1: String,
        src2: String,
    },
    CmpGt {
        dest: String,
        src1: String,
        src2: String,
    },
    CmpGe {
        dest: String,
        src1: String,
        src2: String,
    },

    // Verificación (Contratos)
    Assert {
        condition: String,
    },
}

impl NCInstruction {
    pub fn to_string(&self) -> String {
        match self {
            NCInstruction::Func {
                name,
                params,
                return_type,
            } => {
                let params_str = params
                    .iter()
                    .map(|(n, t)| format!(".param %{} {}", n, t))
                    .collect::<Vec<_>>()
                    .join("\n    ");
                if params_str.is_empty() {
                    format!(".func @{}\n    .return {}\n", name, return_type)
                } else {
                    format!(
                        ".func @{}\n    {}\n    .return {}\n",
                        name, params_str, return_type
                    )
                }
            }
            NCInstruction::EndFunc => ".end".to_string(),
            NCInstruction::Add { dest, src1, src2 } => {
                format!("    ADD {}, {}, {}", dest, src1, src2)
            }
            NCInstruction::Sub { dest, src1, src2 } => {
                format!("    SUB {}, {}, {}", dest, src1, src2)
            }
            NCInstruction::Mul { dest, src1, src2 } => {
                format!("    MUL {}, {}, {}", dest, src1, src2)
            }
            NCInstruction::LoadImm { dest, value } => format!("    LOAD_IMM {}, {}", dest, value),
            NCInstruction::Store { dest, src } => format!("    STORE {}, {}", dest, src),
            NCInstruction::Load { dest, src } => format!("    LOAD {}, {}", dest, src),
            NCInstruction::Ret { value } => match value {
                Some(v) => format!("    RET {}", v),
                None => "    RET".to_string(),
            },
            NCInstruction::Call { dest, func, args } => {
                let args_str = args.join(", ");
                match dest {
                    Some(d) => format!("    {} = CALL @{}, {}", d, func, args_str),
                    None => format!("    CALL @{}, {}", func, args_str),
                }
            }
            NCInstruction::Label { name } => format!(".{}:", name),
            NCInstruction::Jump { target } => format!("    JUMP .{}", target),
            NCInstruction::JumpIfTrue { cond_reg, target } => {
                format!("    JUMP_IF_TRUE {}, .{}", cond_reg, target)
            }
            NCInstruction::JumpIfFalse { cond_reg, target } => {
                format!("    JUMP_IF_FALSE {}, .{}", cond_reg, target)
            }
            NCInstruction::CmpEq { dest, src1, src2 } => {
                format!("    CMP_EQ {}, {}, {}", dest, src1, src2)
            }
            NCInstruction::CmpNe { dest, src1, src2 } => {
                format!("    CMP_NE {}, {}, {}", dest, src1, src2)
            }
            NCInstruction::CmpLt { dest, src1, src2 } => {
                format!("    CMP_LT {}, {}, {}", dest, src1, src2)
            }
            NCInstruction::CmpLe { dest, src1, src2 } => {
                format!("    CMP_LE {}, {}, {}", dest, src1, src2)
            }
            NCInstruction::CmpGt { dest, src1, src2 } => {
                format!("    CMP_GT {}, {}, {}", dest, src1, src2)
            }
            NCInstruction::CmpGe { dest, src1, src2 } => {
                format!("    CMP_GE {}, {}, {}", dest, src1, src2)
            }
            NCInstruction::Assert { condition } => format!("    ASSERT {}", condition),
        }
    }
}
