// src/nc/parse.rs
//! Parser del formato textual `.nc` (Noa Core).
//!
//! Convierte el texto emitido por `NCProgram::to_text` —o escrito a mano—
//! de vuelta a la IR `NCProgram`, para compilar `.nc` directamente
//! (`noac nc archivo.nc`).

use crate::parser::ast::{
    BinaryOperator, EnumDecl, EnumVariant, Literal, Parameter, StructDecl, StructField, Type,
    UnaryOperator,
};

use super::ir::NCFunction;
use super::{NCOp, NCProgram};

/// Error de sintaxis del texto `.nc`, con número de línea.
#[derive(Debug, Clone)]
pub struct NcParseError {
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for NcParseError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "noa.nc:{}: {}", self.line, self.message)
    }
}

impl std::error::Error for NcParseError {}

fn error(line: usize, message: impl Into<String>) -> NcParseError {
    NcParseError {
        line,
        message: message.into(),
    }
}

/// Parsea el texto completo de un archivo `.nc`.
pub fn parse_nc_text(text: &str) -> Result<NCProgram, NcParseError> {
    let mut structs = Vec::new();
    let mut enums = Vec::new();
    let mut functions = Vec::new();

    let mut lines = text.lines().enumerate();
    while let Some((index, raw)) = lines.next() {
        let line_number = index + 1;
        let line = strip_comment(raw);
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("struct ") {
            structs.push(parse_struct(rest, line_number)?);
        } else if let Some(rest) = line.strip_prefix("enum ") {
            enums.push(parse_enum(rest, line_number)?);
        } else if let Some(rest) = line.strip_prefix("func ") {
            functions.push(parse_function(rest, &mut lines, line_number)?);
        } else {
            return Err(error(
                line_number,
                "se esperaba una declaración `struct`, `enum` o `func`",
            ));
        }
    }

    Ok(NCProgram {
        structs,
        enums,
        functions,
    })
}

/// Quita comentarios (`; ...` fuera de comillas) y espacios.
fn strip_comment(raw: &str) -> &str {
    let trimmed = raw.trim();
    let mut in_string = false;
    let mut escaped = false;
    for (position, c) in trimmed.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' if in_string => escaped = true,
            '"' => in_string = !in_string,
            ';' if !in_string => return trimmed[..position].trim(),
            _ => {}
        }
    }
    trimmed
}

fn is_identifier(text: &str) -> bool {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
}

fn require_identifier<'a>(text: &'a str, line: usize, what: &str) -> Result<&'a str, NcParseError> {
    let text = text.trim();
    if is_identifier(text) {
        Ok(text)
    } else {
        Err(error(
            line,
            format!("{} inválido: '{}'", what, text),
        ))
    }
}

/// Primer token separado por espacios + resto.
fn split_first_token(text: &str) -> (&str, &str) {
    let trimmed = text.trim();
    match trimmed.find(char::is_whitespace) {
        Some(position) => (
            trimmed[..position].trim_end(),
            trimmed[position..].trim_start(),
        ),
        None => (trimmed, ""),
    }
}

fn parse_type(text: &str, line: usize) -> Result<Type, NcParseError> {
    let text = text.trim();
    match text {
        "int" => Ok(Type::Int),
        "i64" => Ok(Type::I64),
        "u64" => Ok(Type::U64),
        "i32" => Ok(Type::I32),
        "u32" => Ok(Type::U32),
        "float" => Ok(Type::Float),
        "bool" => Ok(Type::Bool),
        "string" => Ok(Type::String),
        "void" => Err(error(line, "'void' solo es válido en la cabecera de la función")),
        other if is_identifier(other) => Ok(Type::Custom(other.to_string())),
        other => Err(error(line, format!("tipo desconocido: '{}'", other))),
    }
}

fn parse_quoted(text: &str, line: usize) -> Result<String, NcParseError> {
    let text = text.trim();
    let inner = text
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .ok_or_else(|| error(line, "se esperaba texto entre comillas"))?;
    unescape_string(inner, line)
}

/// Inverso del escaping que produce `format!("{:?}", texto)` en Rust.
fn unescape_string(text: &str, line: usize) -> Result<String, NcParseError> {
    let mut output = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            output.push(c);
            continue;
        }
        match chars.next() {
            Some('"') => output.push('"'),
            Some('\\') => output.push('\\'),
            Some('n') => output.push('\n'),
            Some('r') => output.push('\r'),
            Some('t') => output.push('\t'),
            Some('0') => output.push('\0'),
            Some('u') => {
                let mut hex = String::new();
                for c in chars.by_ref() {
                    if c == '}' {
                        break;
                    }
                    hex.push(c);
                }
                let code = u32::from_str_radix(&hex, 16)
                    .map_err(|_| error(line, format!("escape \\u{{{}}} inválido", hex)))?;
                output.push(
                    char::from_u32(code)
                        .ok_or_else(|| error(line, format!("codepoint inválido: U+{:X}", code)))?,
                );
            }
            Some(other) => return Err(error(line, format!("escape inválido: '\\{}'", other))),
            None => return Err(error(line, "escape incompleto al final del texto")),
        }
    }
    Ok(output)
}

fn parse_local(text: &str, line: usize) -> Result<(String, Type), NcParseError> {
    let (name, ty) = text
        .split_once(':')
        .ok_or_else(|| error(line, "formato: `local <nombre>: <tipo>`"))?;
    Ok((
        require_identifier(name, line, "nombre de variable local")?.to_string(),
        parse_type(ty, line)?,
    ))
}

fn parse_struct(text: &str, line: usize) -> Result<StructDecl, NcParseError> {
    let (name, inner) = split_braces(text, line, "struct")?;
    let mut fields = Vec::new();
    let inner = inner.trim();
    if !inner.is_empty() {
        for entry in inner.split(", ") {
            let (field_name, field_type) = entry.split_once(':').ok_or_else(|| {
                error(
                    line,
                    format!("campo inválido: '{}' (se espera `<nombre>: <tipo>`)", entry),
                )
            })?;
            fields.push(StructField {
                // El IR no distingue visibilidad: todos los campos son accesibles.
                public: true,
                name: require_identifier(field_name, line, "nombre de campo")?.to_string(),
                field_type: parse_type(field_type, line)?,
            });
        }
    }
    Ok(StructDecl {
        name: require_identifier(name, line, "nombre de struct")?.to_string(),
        fields,
        line,
        col: 1,
    })
}

fn parse_enum(text: &str, line: usize) -> Result<EnumDecl, NcParseError> {
    let (name, inner) = split_braces(text, line, "enum")?;
    let mut variants = Vec::new();
    let inner = inner.trim();
    if !inner.is_empty() {
        for entry in split_top_level(inner) {
            let (variant_name, fields) = match entry.split_once('(') {
                Some((prefix, suffix)) => {
                    let suffix = suffix
                        .strip_suffix(')')
                        .ok_or_else(|| error(line, format!("variante inválida: '{}'", entry)))?;
                    let field_types = if suffix.trim().is_empty() {
                        Vec::new()
                    } else {
                        suffix
                            .split(',')
                            .map(|field| parse_type(field, line))
                            .collect::<Result<Vec<_>, _>>()?
                    };
                    (prefix.trim(), field_types)
                }
                None => (entry.trim(), Vec::new()),
            };
            variants.push(EnumVariant {
                name: require_identifier(variant_name, line, "nombre de variante")?.to_string(),
                fields,
            });
        }
    }
    Ok(EnumDecl {
        name: require_identifier(name, line, "nombre de enum")?.to_string(),
        variants,
        line,
        col: 1,
    })
}

/// Divide `texto` en `Name { ... }` devolviendo (nombre, interior).
fn split_braces<'a>(
    text: &'a str,
    line: usize,
    what: &str,
) -> Result<(&'a str, &'a str), NcParseError> {
    let open = text
        .find('{')
        .ok_or_else(|| error(line, format!("se esperaba '{{' en la declaración de {}", what)))?;
    let name = text[..open].trim();
    let rest = &text[open + 1..];
    let close = rest
        .find('}')
        .ok_or_else(|| error(line, format!("falta '}}' en la declaración de {}", what)))?;
    let trailing = rest[close + 1..].trim();
    if !trailing.is_empty() {
        return Err(error(
            line,
            format!("texto inesperado tras '{{}}' en la declaración de {}", what),
        ));
    }
    Ok((name, &rest[..close]))
}

/// Divide por `, ` ignorando los separadores que están dentro de `(...)`.
fn split_top_level(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    let bytes = text.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'(' => depth += 1,
            b')' => depth = depth.saturating_sub(1),
            b',' if depth == 0 => {
                if index + 1 < bytes.len() && bytes[index + 1] == b' ' {
                    parts.push(text[start..index].trim());
                    start = index + 2;
                    index += 1;
                }
            }
            _ => {}
        }
        index += 1;
    }
    parts.push(text[start..].trim());
    parts
}

fn parse_function<'a>(
    header: &str,
    lines: &mut impl Iterator<Item = (usize, &'a str)>,
    line_number: usize,
) -> Result<NCFunction, NcParseError> {
    let (name, params, return_type, is_extern, abi, is_variadic) = parse_header(header, line_number)?;
    let body_return = return_type.clone();

    let mut locals = Vec::new();
    let mut instructions = Vec::new();

    for (index, raw) in lines {
        let body_line = index + 1;
        let line = strip_comment(raw);
        if line.is_empty() {
            continue;
        }
        if line == "end" {
            return Ok(NCFunction {
                name,
                params,
                return_type,
                is_extern,
                abi,
                is_variadic,
                locals,
                instructions,
            });
        }
        if let Some(rest) = line.strip_prefix("local ") {
            locals.push(parse_local(rest, body_line)?);
        } else {
            instructions.push(parse_instruction(line, body_line, body_return.as_ref())?);
        }
    }

    Err(error(
        line_number,
        "falta `end` al final de la función",
    ))
}

fn parse_header(
    header: &str,
    line: usize,
) -> Result<(String, Vec<Parameter>, Option<Type>, bool, Option<String>, bool), NcParseError> {
    let open = header
        .find('(')
        .ok_or_else(|| error(line, "se esperaba '(' en la cabecera de la función"))?;
    let name = require_identifier(&header[..open], line, "nombre de función")?.to_string();
    let close = header[open..]
        .find(')')
        .map(|offset| open + offset)
        .ok_or_else(|| error(line, "se esperaba ')' en la cabecera de la función"))?;
    let params_text = &header[open + 1..close];
    let rest = header[close + 1..].trim();
    let after_arrow = rest
        .strip_prefix("->")
        .map(str::trim)
        .ok_or_else(|| error(line, "se esperaba '-> <tipo>' en la cabecera"))?;
    let (ret_token, tail) = split_first_token(after_arrow);
    let return_type = if ret_token == "void" {
        None
    } else {
        Some(parse_type(ret_token, line)?)
    };

    let mut is_extern = false;
    let mut abi = None;
    if !tail.is_empty() {
        let after_extern = tail
            .strip_prefix("extern")
            .map(str::trim)
            .ok_or_else(|| {
                error(
                    line,
                    "texto inesperado tras el tipo de retorno (se esperaba `extern`)",
                )
            })?;
        is_extern = true;
        if !after_extern.is_empty() {
            abi = Some(parse_quoted(after_extern, line)?);
        }
    }

    let mut params = Vec::new();
    let mut is_variadic = false;
    if !params_text.trim().is_empty() {
        for part in params_text.split(',') {
            let part = part.trim();
            if part == "..." {
                is_variadic = true;
                continue;
            }
            let (param_name, param_type) = part.split_once(':').ok_or_else(|| {
                error(
                    line,
                    format!("parámetro inválido: '{}' (se espera `<nombre>: <tipo>`)", part),
                )
            })?;
            params.push(Parameter {
                memory_modifier: None,
                name: require_identifier(param_name, line, "nombre de parámetro")?.to_string(),
                param_type: parse_type(param_type, line)?,
            });
        }
    }

    Ok((name, params, return_type, is_extern, abi, is_variadic))
}

fn parse_instruction(
    line: &str,
    line_number: usize,
    function_return: Option<&Type>,
) -> Result<NCOp, NcParseError> {
    if let Some(rest) = line.strip_prefix("store ") {
        let (variable, src) = rest.split_once(", ").ok_or_else(|| {
            error(
                line_number,
                "formato: `store <variable>, <registro>`",
            )
        })?;
        return Ok(NCOp::Store {
            variable: require_identifier(variable, line_number, "variable")?.to_string(),
            src: require_identifier(src, line_number, "registro")?.to_string(),
        });
    }
    if let Some(rest) = line.strip_prefix("set_field ") {
        return parse_set_field(rest, line_number);
    }
    if let Some(rest) = line.strip_prefix("jump ") {
        return Ok(NCOp::Jump(
            require_identifier(rest, line_number, "etiqueta de salto")?.to_string(),
        ));
    }
    if let Some(rest) = line.strip_prefix("call ") {
        // Llamada sin destino (retorno void) escrita fuera de forma de asignación.
        return parse_call(None, None, rest, line_number);
    }
    if let Some(rest) = line.strip_prefix("branch ") {
        let parts: Vec<&str> = rest.split(", ").collect();
        if parts.len() != 3 {
            return Err(error(
                line_number,
                "formato: `branch <cond>, <etiqueta_verdadera>, <etiqueta_falsa>`",
            ));
        }
        return Ok(NCOp::Branch {
            condition: require_identifier(parts[0], line_number, "registro")?.to_string(),
            when_true: require_identifier(parts[1], line_number, "etiqueta")?.to_string(),
            when_false: require_identifier(parts[2], line_number, "etiqueta")?.to_string(),
        });
    }
    if line == "return" {
        return Ok(NCOp::Return {
            value: None,
            return_type: function_return.cloned(),
        });
    }
    if let Some(rest) = line.strip_prefix("return ") {
        return Ok(NCOp::Return {
            value: Some(
                require_identifier(rest, line_number, "registro")?.to_string(),
            ),
            return_type: function_return.cloned(),
        });
    }
    if let Some(rest) = line.strip_prefix("assert ") {
        return Ok(NCOp::Assert {
            condition: require_identifier(rest, line_number, "registro")?.to_string(),
        });
    }
    if let Some(rest) = line.strip_prefix("panic ") {
        return Ok(NCOp::Panic {
            message: require_identifier(rest, line_number, "registro")?.to_string(),
        });
    }
    if let Some(label) = line.strip_suffix(':') {
        if !label.is_empty() {
            return Ok(NCOp::Label(
                require_identifier(label, line_number, "etiqueta")?.to_string(),
            ));
        }
    }
    if let Some((lhs, rhs)) = line.split_once(" = ") {
        return parse_assignment(lhs, rhs, line_number);
    }
    Err(error(
        line_number,
        format!("instrucción no reconocida: '{}'", line),
    ))
}

fn parse_assignment(
    lhs: &str,
    rhs: &str,
    line_number: usize,
) -> Result<NCOp, NcParseError> {
    let (dst, dst_type) = match lhs.split_once(':') {
        Some((dst, ty)) => (
            require_identifier(dst, line_number, "registro destino")?.to_string(),
            Some(parse_type(ty, line_number)?),
        ),
        None => (
            require_identifier(lhs, line_number, "registro destino")?.to_string(),
            None,
        ),
    };
    let need_type = |what: &str| {
        error(
            line_number,
            format!(
                "{} necesita tipo en el destino (p. ej. `r0:i64 = {} ...`)",
                what, what
            ),
        )
    };

    if let Some(rest) = rhs.strip_prefix("const ") {
        let ty = dst_type.ok_or_else(|| need_type("const"))?;
        let value = parse_literal(rest.trim(), &ty, line_number)?;
        return Ok(NCOp::Constant { dst, ty, value });
    }
    if let Some(rest) = rhs.strip_prefix("load ") {
        let ty = dst_type.ok_or_else(|| need_type("load"))?;
        return Ok(NCOp::Load {
            dst,
            variable: require_identifier(rest, line_number, "variable")?.to_string(),
            ty,
        });
    }
    if let Some(rest) = rhs.strip_prefix("call ") {
        return parse_call(Some(dst), dst_type, rest, line_number);
    }
    if let Some(rest) = rhs.strip_prefix("cast ") {
        // Formato: `<dst>:<tipo_destino> = cast <tipo_origen> <registro>`
        let target_type = dst_type.ok_or_else(|| need_type("cast"))?;
        let (source, operand) = split_first_token(rest);
        return Ok(NCOp::Cast {
            dst,
            source_type: parse_type(source, line_number)?,
            target_type,
            operand: require_identifier(operand, line_number, "registro")?.to_string(),
        });
    }
    if let Some(rest) = rhs.strip_prefix("struct ") {
        let (struct_name, inner) = split_braces(rest, line_number, "struct init")?;
        let mut fields = Vec::new();
        let inner = inner.trim();
        if !inner.is_empty() {
            for entry in inner.split(", ") {
                let parts: Vec<&str> = entry.split(':').collect();
                if parts.len() != 3 {
                    return Err(error(
                        line_number,
                        format!(
                            "campo inválido: '{}' (se espera `<índice>:<registro>:<tipo>`)",
                            entry
                        ),
                    ));
                }
                let index = parts[0].parse::<usize>().map_err(|_| {
                    error(
                        line_number,
                        format!("índice de campo inválido: '{}'", parts[0]),
                    )
                })?;
                fields.push((
                    index,
                    require_identifier(parts[1], line_number, "registro")?.to_string(),
                    parse_type(parts[2], line_number)?,
                ));
            }
        }
        return Ok(NCOp::StructInit {
            dst,
            ty: require_identifier(struct_name, line_number, "nombre de struct")?.to_string(),
            fields,
        });
    }
    if let Some(rest) = rhs.strip_prefix("field ") {
        let field_type = dst_type.ok_or_else(|| need_type("field"))?;
        let mut tokens = rest.split_whitespace();
        let object_type = tokens
            .next()
            .ok_or_else(|| error(line_number, "formato: `field <Tipo> <objeto> <índice>`"))?;
        let object = tokens
            .next()
            .ok_or_else(|| error(line_number, "formato: `field <Tipo> <objeto> <índice>`"))?;
        let index = tokens
            .next()
            .ok_or_else(|| error(line_number, "formato: `field <Tipo> <objeto> <índice>`"))?;
        if tokens.next().is_some() {
            return Err(error(line_number, "texto inesperado tras `field`"));
        }
        let field_index = index.parse::<usize>().map_err(|_| {
            error(
                line_number,
                format!("índice de campo inválido: '{}'", index),
            )
        })?;
        return Ok(NCOp::FieldAccess {
            dst,
            object: require_identifier(object, line_number, "registro")?.to_string(),
            object_type: require_identifier(object_type, line_number, "tipo")?.to_string(),
            field_index,
            field_type,
        });
    }
    if let Some(rest) = rhs.strip_prefix("enum_tag ") {
        // Formato: `<dst> = enum_tag <Enum> <registro>`
        let mut tokens = rest.split_whitespace();
        let enum_type = tokens
            .next()
            .ok_or_else(|| error(line_number, "formato: `enum_tag <Enum> <objeto>`"))?;
        let object = tokens
            .next()
            .ok_or_else(|| error(line_number, "formato: `enum_tag <Enum> <objeto>`"))?;
        if tokens.next().is_some() {
            return Err(error(line_number, "texto inesperado tras `enum_tag`"));
        }
        return Ok(NCOp::EnumTag {
            dst,
            object: require_identifier(object, line_number, "registro")?.to_string(),
            enum_type: require_identifier(enum_type, line_number, "nombre de enum")?.to_string(),
        });
    }
    if let Some(rest) = rhs.strip_prefix("enum_payload ") {
        let payload_type = dst_type.ok_or_else(|| need_type("enum_payload"))?;
        let mut tokens = rest.split_whitespace();
        let object = tokens.next().ok_or_else(|| {
            error(
                line_number,
                "formato: `enum_payload <objeto> <Enum> <índice>`",
            )
        })?;
        let enum_type = tokens.next().ok_or_else(|| {
            error(
                line_number,
                "formato: `enum_payload <objeto> <Enum> <índice>`",
            )
        })?;
        let index = tokens.next().ok_or_else(|| {
            error(
                line_number,
                "formato: `enum_payload <objeto> <Enum> <índice>`",
            )
        })?;
        if tokens.next().is_some() {
            return Err(error(line_number, "texto inesperado tras `enum_payload`"));
        }
        let payload_index = index.parse::<usize>().map_err(|_| {
            error(
                line_number,
                format!("índice de payload inválido: '{}'", index),
            )
        })?;
        return Ok(NCOp::EnumPayload {
            dst,
            object: require_identifier(object, line_number, "registro")?.to_string(),
            enum_type: require_identifier(enum_type, line_number, "nombre de enum")?.to_string(),
            payload_index,
            payload_type,
        });
    }
    if let Some(rest) = rhs.strip_prefix("enum ") {
        let (enum_name, tail) = rest
            .split_once("::")
            .ok_or_else(|| error(line_number, "formato: `enum <Enum>::<índice> {...}`"))?;
        let (index, inner) = split_braces(tail, line_number, "enum init")?;
        let variant_index = index.trim().parse::<usize>().map_err(|_| {
            error(
                line_number,
                format!("índice de variante inválido: '{}'", index.trim()),
            )
        })?;
        let mut values = Vec::new();
        let inner = inner.trim();
        if !inner.is_empty() {
            for entry in inner.split(", ") {
                let (register, value_type) = entry.split_once(':').ok_or_else(|| {
                    error(
                        line_number,
                        format!(
                            "valor inválido: '{}' (se espera `<registro>:<tipo>`)",
                            entry
                        ),
                    )
                })?;
                values.push((
                    require_identifier(register, line_number, "registro")?.to_string(),
                    parse_type(value_type, line_number)?,
                ));
            }
        }
        return Ok(NCOp::EnumInit {
            dst,
            enum_type: require_identifier(enum_name, line_number, "nombre de enum")?.to_string(),
            variant_index,
            values,
        });
    }

    // Binario (`Op izq, der`) o unario (`Op operando`).
    let (operator_token, tail) = split_first_token(rhs);
    if let Some(operator) = parse_unary_operator(operator_token) {
        if tail.contains(", ") {
            return Err(error(
                line_number,
                format!("formato unario: `{} <registro>`", operator_token),
            ));
        }
        let ty = dst_type.ok_or_else(|| need_type(operator_token))?;
        return Ok(NCOp::Unary {
            dst,
            operator,
            ty,
            operand: require_identifier(tail, line_number, "registro")?.to_string(),
        });
    }
    let operator = parse_binary_operator(operator_token).ok_or_else(|| {
        error(
            line_number,
            format!("operador no reconocido: '{}'", operator_token),
        )
    })?;
    let (left, right) = tail.split_once(", ").ok_or_else(|| {
        error(
            line_number,
            format!("formato binario: `{} <izquierdo>, <derecho>`", operator_token),
        )
    })?;
    let ty = dst_type.ok_or_else(|| need_type(operator_token))?;
    Ok(NCOp::Binary {
        dst,
        operator,
        ty,
        left: require_identifier(left, line_number, "registro")?.to_string(),
        right: require_identifier(right, line_number, "registro")?.to_string(),
    })
}

fn parse_call(
    dst: Option<String>,
    dst_type: Option<Type>,
    rest: &str,
    line_number: usize,
) -> Result<NCOp, NcParseError> {
    let open = rest
        .find('(')
        .ok_or_else(|| error(line_number, "formato de llamada: `call <nombre>(<argumentos>)`"))?;
    let name = require_identifier(&rest[..open], line_number, "nombre de función")?.to_string();
    let close = rest[open..]
        .find(')')
        .map(|offset| open + offset)
        .ok_or_else(|| error(line_number, "falta ')' en la llamada"))?;
    let tail = rest[close + 1..].trim();
    if !tail.is_empty() {
        return Err(error(
            line_number,
            "texto inesperado tras la llamada",
        ));
    }
    let args_text = &rest[open + 1..close];
    let mut args = Vec::new();
    if !args_text.trim().is_empty() {
        for part in args_text.split(',') {
            let (register, arg_type) = part.split_once(':').ok_or_else(|| {
                error(
                    line_number,
                    format!(
                        "argumento inválido: '{}' (se espera `<registro>:<tipo>`)",
                        part.trim()
                    ),
                )
            })?;
            args.push((
                require_identifier(register, line_number, "registro")?.to_string(),
                parse_type(arg_type, line_number)?,
            ));
        }
    }
    let return_type = match (&dst, &dst_type) {
        (Some(_), Some(ty)) => Some(ty.clone()),
        (Some(_), None) => {
            return Err(error(
                line_number,
                "la llamada con destino necesita tipo: `<reg>:<tipo> = call ...`",
            ))
        }
        (None, _) => None,
    };
    Ok(NCOp::Call {
        dst,
        name,
        args,
        return_type,
    })
}

fn parse_set_field(text: &str, line_number: usize) -> Result<NCOp, NcParseError> {
    // <variable> <Tipo> {<Tipo_dueño>:<índice>:<tipo>, ...} <registro>
    let open = text
        .find('{')
        .ok_or_else(|| {
            error(
                line_number,
                "formato: `set_field <variable> <Tipo> {<ruta>} <registro>`",
            )
        })?;
    let before = text[..open].trim();
    let rest = &text[open + 1..];
    let close = rest.find('}').ok_or_else(|| {
        error(
            line_number,
            "falta '}' en la ruta de `set_field`",
        )
    })?;
    let path_text = &rest[..close];
    let value = rest[close + 1..].trim();

    let mut tokens = before.split_whitespace();
    let object_variable = tokens
        .next()
        .ok_or_else(|| error(line_number, "falta la variable en `set_field`"))?;
    let object_type = tokens
        .next()
        .ok_or_else(|| error(line_number, "falta el tipo en `set_field`"))?;
    if tokens.next().is_some() {
        return Err(error(
            line_number,
            "texto inesperado antes de '{' en `set_field`",
        ));
    }

    let mut path = Vec::new();
    let path_text = path_text.trim();
    if !path_text.is_empty() {
        for entry in path_text.split(", ") {
            let parts: Vec<&str> = entry.split(':').collect();
            if parts.len() != 3 {
                return Err(error(
                    line_number,
                    format!(
                        "entrada de ruta inválida: '{}' (se espera `<Tipo>:<índice>:<tipo>`)",
                        entry
                    ),
                ));
            }
            let index = parts[1].parse::<usize>().map_err(|_| {
                error(
                    line_number,
                    format!("índice de ruta inválido: '{}'", parts[1]),
                )
            })?;
            path.push((
                require_identifier(parts[0], line_number, "tipo")?.to_string(),
                index,
                parse_type(parts[2], line_number)?,
            ));
        }
    }
    let field_type = path
        .last()
        .map(|(_, _, ty)| ty.clone())
        .ok_or_else(|| error(line_number, "`set_field` necesita una ruta no vacía"))?;

    Ok(NCOp::SetField {
        object_variable: require_identifier(object_variable, line_number, "variable")?.to_string(),
        object_type: require_identifier(object_type, line_number, "tipo")?.to_string(),
        path,
        value: require_identifier(value, line_number, "registro")?.to_string(),
        field_type,
    })
}

fn parse_literal(text: &str, ty: &Type, line_number: usize) -> Result<Literal, NcParseError> {
    match ty {
        Type::String => Ok(Literal::String(parse_quoted(text, line_number)?)),
        Type::Bool => match text {
            "true" => Ok(Literal::Bool(true)),
            "false" => Ok(Literal::Bool(false)),
            _ => Err(error(
                line_number,
                "const de tipo bool debe ser `true` o `false`",
            )),
        },
        _ => {
            if text.is_empty() || text.contains(char::is_whitespace) || text.starts_with('"') {
                return Err(error(
                    line_number,
                    format!("literal numérico inválido: '{}'", text),
                ));
            }
            Ok(Literal::Number(text.to_string()))
        }
    }
}

fn parse_binary_operator(token: &str) -> Option<BinaryOperator> {
    match token {
        "Add" => Some(BinaryOperator::Add),
        "Sub" => Some(BinaryOperator::Sub),
        "Mul" => Some(BinaryOperator::Mul),
        "Div" => Some(BinaryOperator::Div),
        "Mod" => Some(BinaryOperator::Mod),
        "Eq" => Some(BinaryOperator::Eq),
        "Neq" => Some(BinaryOperator::Neq),
        "Lt" => Some(BinaryOperator::Lt),
        "Le" => Some(BinaryOperator::Le),
        "Gt" => Some(BinaryOperator::Gt),
        "Ge" => Some(BinaryOperator::Ge),
        "And" => Some(BinaryOperator::And),
        "Or" => Some(BinaryOperator::Or),
        "In" => Some(BinaryOperator::In),
        _ => None,
    }
}

fn parse_unary_operator(token: &str) -> Option<UnaryOperator> {
    match token {
        "Not" => Some(UnaryOperator::Not),
        "Neg" => Some(UnaryOperator::Neg),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::parse_nc_text;
    use crate::lexer::Lexer;
    use crate::llvm::LLVMGenerator;
    use crate::nc::NCLowerer;
    use crate::parser::Parser;

    fn lower(source: &str) -> crate::nc::NCProgram {
        let program = Parser::new(Lexer::new(source))
            .parse_program()
            .expect("el programa Noa debe parsearse");
        NCLowerer::lower(&program)
    }

    fn generate(program: &crate::nc::NCProgram) -> String {
        let mut generator = LLVMGenerator::new();
        generator.generate_nc(program)
    }

    #[test]
    fn nc_text_roundtrip_preserves_llvm_output() {
        let source = r#"
import Lib::print;
import Lib::Str;
struct Inner { value: i64 }
struct Outer { inner: Inner }
enum Valor { Numero(i64), Vacio }
extern "C" fn putchar(c: i32) -> i32;
extern "C" fn printf(format: string, ...) -> i32;
fn doble(v: i64) -> i64 { return v * 2; }
fn fallo() { panic("algo fallo"); }
fn main() {
    var mut outer: Outer = Outer { inner: Inner { value: 3 } };
    outer.inner.value = 42;
    var suma: i64 = outer.inner.value + 1;
    var resultado: i64 = doble(suma);
    var negativo: i64 = -5;
    var flotante: float = 2.5;
    var entero: i64 = flotante as i64;
    var mut i: i64 = 0;
    while i < 3 { i = i + 1; }
    var valor: Valor = Valor::Numero(resultado);
    match valor {
        Valor::Numero(n) => print(Str(n)),
        Valor::Vacio => print("vacio")
    }
    if entero > 4 { print("grande"); } else { print("pequeno"); }
}
"#;
        let original = lower(source);
        let text = original.to_text();
        let parsed = parse_nc_text(&text)
            .unwrap_or_else(|error| panic!("el texto .nc debe volver a parsearse: {}", error));
        assert_eq!(
            generate(&original),
            generate(&parsed),
            "el .nc reparseado debe producir el mismo LLVM IR"
        );
    }

    #[test]
    fn parses_handwritten_nc_and_generates_llvm() {
        let text = r#"
; comentario de ejemplo
struct Punto { x: i64, y: i64 }
func suma(a: i64, b: i64) -> i64
  r0:i64 = Add a, b
  return r0
end
func main() -> i32
  local p: Punto
  r0:i64 = const 2
  r1:i64 = const 3
  r2:i64 = call suma(r0:i64, r1:i64)
  r3:Punto = struct Punto {0:r0:i64, 1:r1:i64}
  store p, r3
  r4:i32 = const 0
  return r4
end
"#;
        let program = parse_nc_text(text).expect("el NC escrito a mano debe parsearse");
        assert_eq!(program.structs.len(), 1);
        assert_eq!(program.functions.len(), 2);
        let llvm = generate(&program);
        assert!(llvm.contains("define i64 @suma(i64 %a, i64 %b)"));
        assert!(llvm.contains("define i32 @main()"));
        assert!(llvm.contains("call i64 @suma("));
    }

    #[test]
    fn malformed_instruction_reports_line_number() {
        let error = parse_nc_text("func main() -> void\n  r0:i64 = const \nend")
            .expect_err("una instrucción incompleta debe fallar");
        assert_eq!(error.line, 2);
        assert!(error.to_string().contains("noa.nc:2"));
    }

    #[test]
    fn missing_end_reports_error() {
        let error = parse_nc_text("func main() -> void\n  return")
            .expect_err("falta `end`");
        assert!(error.message.contains("end"));
    }

    #[test]
    fn call_without_destination_type_is_rejected() {
        let error = parse_nc_text("func main() -> void\n  r0 = call f()\nend")
            .expect_err("una llamada con destino sin tipo debe fallar");
        assert!(error.message.contains("tipo"));
    }

    #[test]
    fn string_with_semicolon_is_not_truncated_as_comment() {
        let program = parse_nc_text(r#"func main() -> void
  r0:string = const "a;b"
end"#)
        .expect("el punto y coma dentro de comillas no es comentario");
        match &program.functions[0].instructions[0] {
            crate::nc::NCOp::Constant {
                value: crate::parser::ast::Literal::String(text),
                ..
            } => assert_eq!(text, "a;b"),
            other => panic!("se esperaba una constante, se obtuvo {:?}", other),
        }
    }
}
