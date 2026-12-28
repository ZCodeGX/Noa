// src/parser/parser.rs

use super::ast::*;
use crate::lexer::{Lexer, Token};
use std::fmt;

/// Error de parseo con su posición (línea, columna) 1-based.
#[derive(Debug, Clone)]
pub struct ParseError {
    pub message: String,
    pub line: usize,
    pub col: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl From<ParseError> for String {
    fn from(error: ParseError) -> String {
        error.message
    }
}

pub struct Parser {
    lexer: Lexer,
    current_token: Token,
    peek_token: Token,
    current_line: usize,
    current_col: usize,
    peek_line: usize,
    peek_col: usize,
}

impl Parser {
    pub fn new(lexer: Lexer) -> Self {
        let mut parser = Parser {
            lexer,
            current_token: Token::Eof,
            peek_token: Token::Eof,
            current_line: 1,
            current_col: 1,
            peek_line: 1,
            peek_col: 1,
        };
        parser.next_token();
        parser.next_token();
        parser
    }

    fn next_token(&mut self) {
        self.current_token = self.peek_token.clone();
        self.current_line = self.peek_line;
        self.current_col = self.peek_col;
        self.peek_token = self.lexer.next_token();
        let (line, col) = self.lexer.token_position();
        self.peek_line = line;
        self.peek_col = col;
    }

    /// Posición (línea, columna) 1-based del token actual.
    pub fn current_position(&self) -> (usize, usize) {
        (self.current_line, self.current_col)
    }

    fn expect(&mut self, expected: Token) -> Result<(), String> {
        if self.current_token == expected {
            self.next_token();
            Ok(())
        } else {
            Err(format!(
                "Esperaba {:?}, encontré {:?}",
                expected, self.current_token
            ))
        }
    }

    /// Parsea el programa completo; los errores incluyen la posición del
    /// token donde falló el análisis.
    pub fn parse_program(&mut self) -> Result<Program, ParseError> {
        self.parse_program_inner().map_err(|message| ParseError {
            message,
            line: self.current_line,
            col: self.current_col,
        })
    }

    fn parse_program_inner(&mut self) -> Result<Program, String> {
        let mut items = Vec::new();

        while self.current_token != Token::Eof {
            if self.current_token == Token::Semicolon {
                self.next_token();
                continue;
            }
            let item = self.parse_module_item()?;
            items.push(item);
        }

        Ok(Program { items })
    }

    fn parse_module_item(&mut self) -> Result<ModuleItem, String> {
        match &self.current_token {
            Token::Import | Token::From => {
                let import = self.parse_import()?;
                Ok(ModuleItem::Import(import))
            }
            _ => {
                let decl = self.parse_declaration()?;
                Ok(ModuleItem::Declaration(decl))
            }
        }
    }

    fn parse_import(&mut self) -> Result<ImportStmt, String> {
        match self.current_token.clone() {
            Token::Import => {
                self.next_token();
                let path = self.parse_path()?;
                self.expect(Token::Semicolon)?;
                Ok(ImportStmt::Full { path })
            }
            Token::From => {
                self.next_token();
                let path = self.parse_path()?;
                self.expect(Token::Import)?;
                let mut names = Vec::new();
                names.push(self.parse_identifier()?);
                while self.current_token == Token::Comma {
                    self.next_token();
                    names.push(self.parse_identifier()?);
                }
                self.expect(Token::Semicolon)?;
                Ok(ImportStmt::Selective { path, names })
            }
            _ => Err("Importación inválida".to_string()),
        }
    }

    fn parse_path(&mut self) -> Result<Vec<String>, String> {
        let mut path = Vec::new();
        path.push(self.parse_identifier()?);
        while self.current_token == Token::DoubleColon {
            self.next_token();
            path.push(self.parse_identifier()?);
        }
        Ok(path)
    }

    fn parse_declaration(&mut self) -> Result<Declaration, String> {
        let is_public = if self.current_token == Token::Pub {
            self.next_token();
            true
        } else {
            false
        };

        match &self.current_token {
            Token::Fn | Token::Extern => {
                let mut function = self.parse_function_decl(is_public)?;
                function.is_public = is_public;
                Ok(Declaration::Function(function))
            }
            Token::Const => Ok(Declaration::Constant(self.parse_const_decl(is_public)?)),
            Token::Var if !is_public => Ok(Declaration::Variable(self.parse_var_decl()?)),
            Token::Struct if !is_public => Ok(Declaration::Struct(self.parse_struct_decl()?)),
            Token::Enum if !is_public => Ok(Declaration::Enum(self.parse_enum_decl()?)),
            _ => Err(format!("Declaración inválida: {:?}", self.current_token)),
        }
    }

    fn parse_function_decl(&mut self, is_public: bool) -> Result<FunctionDecl, String> {
        let mut is_extern = false;
        let mut abi: Option<String> = None;
        if self.current_token == Token::Extern {
            self.next_token();
            is_extern = true;
            if let Token::StringLiteral(s) = &self.current_token {
                abi = Some(s.clone());
                self.next_token();
            }
        }

        self.expect(Token::Fn)?;
        let (line, col) = self.current_position();
        let name = self.parse_identifier()?;

        self.expect(Token::LParen)?;
        let (params, is_variadic) = self.parse_parameter_list()?;
        self.expect(Token::RParen)?;

        let return_type = if self.current_token == Token::Arrow {
            self.next_token();
            Some(self.parse_type()?)
        } else {
            None
        };

        let contracts = self.parse_contracts()?;

        let has_body = self.current_token == Token::LBrace;
        if is_extern && has_body && (abi.as_deref() != Some("C") || !is_public) {
            return Err(
                "una definición extern con cuerpo requiere `pub extern \"C\" fn`".to_string(),
            );
        }
        let body = if is_extern && !has_body {
            self.expect(Token::Semicolon)?;
            Vec::new()
        } else {
            is_extern = false;
            self.expect(Token::LBrace)?;
            let body = self.parse_block()?;
            self.expect(Token::RBrace)?;
            body
        };

        Ok(FunctionDecl {
            name,
            params,
            return_type,
            contracts,
            body,
            is_public: false,
            is_extern,
            abi,
            is_variadic,
            line,
            col,
        })
    }

    fn parse_parameter_list(&mut self) -> Result<(Vec<Parameter>, bool), String> {
        let mut params = Vec::new();

        if self.current_token == Token::RParen {
            return Ok((params, false));
        }

        if self.current_token == Token::Ellipsis {
            self.next_token();
            return Ok((params, true));
        }

        params.push(self.parse_parameter()?);

        while self.current_token == Token::Comma {
            self.next_token();
            if self.current_token == Token::Ellipsis {
                self.next_token();
                return Ok((params, true));
            }
            params.push(self.parse_parameter()?);
        }

        Ok((params, false))
    }

    fn parse_parameter(&mut self) -> Result<Parameter, String> {
        let memory_modifier = match &self.current_token {
            Token::Own => {
                self.next_token();
                Some(MemoryModifier::Own)
            }
            Token::Borrow => {
                self.next_token();
                Some(MemoryModifier::Borrow)
            }
            Token::Bmut => {
                self.next_token();
                Some(MemoryModifier::Bmut)
            }
            _ => None,
        };

        let name = self.parse_identifier()?;
        self.expect(Token::Colon)?;
        let param_type = self.parse_type()?;

        Ok(Parameter {
            memory_modifier,
            name,
            param_type,
        })
    }

    fn parse_contracts(&mut self) -> Result<Contracts, String> {
        let mut contracts = Contracts::default();

        while self.current_token == Token::Req {
            self.next_token();
            let expr = self.parse_expression()?;
            self.expect(Token::Semicolon)?;
            contracts.requires.push(expr);
        }

        while self.current_token == Token::Post {
            self.next_token();
            let expr = self.parse_expression()?;
            self.expect(Token::Semicolon)?;
            contracts.ensures.push(expr);
        }

        Ok(contracts)
    }

    fn parse_var_decl(&mut self) -> Result<VarDecl, String> {
        let (line, col) = self.current_position();
        self.expect(Token::Var)?;

        let mutable = if self.current_token == Token::Mut {
            self.next_token();
            true
        } else {
            false
        };

        let name = self.parse_identifier()?;

        let var_type = if self.current_token == Token::Colon {
            self.next_token();
            Some(self.parse_type()?)
        } else {
            None
        };

        let initializer = if self.current_token == Token::Equal {
            self.next_token();
            Some(self.parse_expression()?)
        } else {
            None
        };

        self.expect(Token::Semicolon)?;

        Ok(VarDecl {
            mutable,
            name,
            var_type,
            initializer,
            line,
            col,
        })
    }

    fn parse_const_decl(&mut self, is_public: bool) -> Result<ConstantDecl, String> {
        let (line, col) = self.current_position();
        self.expect(Token::Const)?;
        let name = self.parse_identifier()?;
        self.expect(Token::Colon)?;
        let const_type = self.parse_type()?;
        self.expect(Token::Equal)?;
        let value = self.parse_expression()?;
        self.expect(Token::Semicolon)?;
        Ok(ConstantDecl {
            name,
            const_type,
            value,
            is_public,
            line,
            col,
        })
    }

    fn parse_struct_decl(&mut self) -> Result<StructDecl, String> {
        let (line, col) = self.current_position();
        self.expect(Token::Struct)?;
        let name = self.parse_identifier()?;
        self.expect(Token::LBrace)?;

        let mut fields = Vec::new();
        while self.current_token != Token::RBrace {
            let public = if self.current_token == Token::Pub {
                self.next_token();
                true
            } else {
                false
            };

            let field_name = self.parse_identifier()?;
            self.expect(Token::Colon)?;
            let field_type = self.parse_type()?;

            fields.push(StructField {
                public,
                name: field_name,
                field_type,
            });

            if self.current_token == Token::Comma {
                self.next_token();
            }
        }

        self.expect(Token::RBrace)?;

        Ok(StructDecl {
            name,
            fields,
            line,
            col,
        })
    }

    fn parse_enum_decl(&mut self) -> Result<EnumDecl, String> {
        let (line, col) = self.current_position();
        self.expect(Token::Enum)?;
        let name = self.parse_identifier()?;
        self.expect(Token::LBrace)?;

        let mut variants = Vec::new();
        while self.current_token != Token::RBrace {
            let variant_name = self.parse_identifier()?;

            let fields = if self.current_token == Token::LParen {
                self.next_token();
                let mut fields = Vec::new();
                if self.current_token != Token::RParen {
                    fields.push(self.parse_type()?);
                    while self.current_token == Token::Comma {
                        self.next_token();
                        fields.push(self.parse_type()?);
                    }
                }
                self.expect(Token::RParen)?;
                fields
            } else {
                Vec::new()
            };

            variants.push(EnumVariant {
                name: variant_name,
                fields,
            });

            if self.current_token == Token::Comma {
                self.next_token();
            }
        }

        self.expect(Token::RBrace)?;

        Ok(EnumDecl {
            name,
            variants,
            line,
            col,
        })
    }

    fn parse_type(&mut self) -> Result<Type, String> {
        let type_token = self.current_token.clone();
        self.next_token();

        match type_token {
            Token::Int => Ok(Type::Int),
            Token::I64 => Ok(Type::I64),
            Token::U64 => Ok(Type::U64),
            Token::I32 => Ok(Type::I32),
            Token::U32 => Ok(Type::U32),
            Token::Float => Ok(Type::Float),
            Token::Bool => Ok(Type::Bool),
            Token::String => Ok(Type::String),
            Token::Identifier(name) => Ok(Type::Custom(name)),
            _ => Err(format!("Tipo inválido: {:?}", type_token)),
        }
    }

    fn parse_block(&mut self) -> Result<Vec<Statement>, String> {
        let mut statements = Vec::new();

        while self.current_token != Token::RBrace && self.current_token != Token::Eof {
            if self.current_token == Token::Semicolon {
                self.next_token();
                continue;
            }
            statements.push(self.parse_statement()?);
        }

        Ok(statements)
    }

    fn parse_statement(&mut self) -> Result<Statement, String> {
        match &self.current_token {
            Token::Var => Ok(Statement::VarDecl(self.parse_var_decl()?)),
            Token::If => Ok(Statement::If(self.parse_if_stmt()?)),
            Token::While => Ok(Statement::While(self.parse_while_stmt()?)),
            Token::For => Ok(Statement::For(self.parse_for_stmt()?)),
            Token::Match => Ok(Statement::Match(self.parse_match_stmt()?)),
            Token::Return => {
                self.next_token();
                let expr = if self.current_token != Token::Semicolon {
                    Some(self.parse_expression()?)
                } else {
                    None
                };
                self.expect(Token::Semicolon)?;
                Ok(Statement::Return(expr))
            }
            Token::Break => {
                self.next_token();
                self.expect(Token::Semicolon)?;
                Ok(Statement::Break)
            }
            Token::Continue => {
                self.next_token();
                self.expect(Token::Semicolon)?;
                Ok(Statement::Continue)
            }
            Token::Assert => {
                self.next_token();
                let expr = self.parse_expression()?;
                self.expect(Token::Semicolon)?;
                Ok(Statement::Assert(expr))
            }
            Token::Panic => {
                self.next_token();
                let expr = self.parse_expression()?;
                self.expect(Token::Semicolon)?;
                Ok(Statement::Panic(expr))
            }
            Token::Identifier(_) => {
                let (line, col) = self.current_position();
                let expr = self.parse_expression()?;

                // Verificar si es asignación
                if self.current_token == Token::Equal {
                    self.next_token();
                    let value = self.parse_expression()?;
                    self.expect(Token::Semicolon)?;

                    if let Expression::Identifier(name) = expr {
                        Ok(Statement::Assignment {
                            target: name,
                            value,
                            line,
                            col,
                        })
                    } else {
                        Err("Lado izquierdo de asignación debe ser un identificador".to_string())
                    }
                } else {
                    self.expect(Token::Semicolon)?;
                    Ok(Statement::Expression(expr))
                }
            }
            _ => {
                let expr = self.parse_expression()?;
                self.expect(Token::Semicolon)?;
                Ok(Statement::Expression(expr))
            }
        }
    }

    fn parse_if_stmt(&mut self) -> Result<IfStmt, String> {
        let (line, col) = self.current_position();
        self.expect(Token::If)?;
        let condition = self.parse_expression()?;
        self.expect(Token::LBrace)?;
        let then_block = self.parse_block()?;
        self.expect(Token::RBrace)?;

        let mut elif_blocks = Vec::new();
        while self.current_token == Token::Elif {
            self.next_token();
            let elif_cond = self.parse_expression()?;
            self.expect(Token::LBrace)?;
            let elif_block = self.parse_block()?;
            self.expect(Token::RBrace)?;
            elif_blocks.push((elif_cond, elif_block));
        }

        let else_block = if self.current_token == Token::Else {
            self.next_token();
            self.expect(Token::LBrace)?;
            let block = self.parse_block()?;
            self.expect(Token::RBrace)?;
            Some(block)
        } else {
            None
        };

        Ok(IfStmt {
            condition,
            then_block,
            elif_blocks,
            else_block,
            line,
            col,
        })
    }

    fn parse_while_stmt(&mut self) -> Result<WhileStmt, String> {
        let (line, col) = self.current_position();
        self.expect(Token::While)?;
        let condition = self.parse_expression()?;
        self.expect(Token::LBrace)?;
        let body = self.parse_block()?;
        self.expect(Token::RBrace)?;

        Ok(WhileStmt {
            condition,
            body,
            line,
            col,
        })
    }

    fn parse_for_stmt(&mut self) -> Result<ForStmt, String> {
        let (line, col) = self.current_position();
        self.expect(Token::For)?;
        let variable = self.parse_identifier()?;
        self.expect(Token::In)?;
        let iterator = self.parse_expression()?;
        let range_end = if self.current_token == Token::DotDot {
            self.next_token();
            Some(self.parse_expression()?)
        } else {
            None
        };
        self.expect(Token::LBrace)?;
        let body = self.parse_block()?;
        self.expect(Token::RBrace)?;

        Ok(ForStmt {
            variable,
            iterator,
            range_end,
            body,
            line,
            col,
        })
    }

    fn parse_match_stmt(&mut self) -> Result<MatchStmt, String> {
        let (line, col) = self.current_position();
        self.expect(Token::Match)?;
        let subject = self.parse_expression()?;
        self.expect(Token::LBrace)?;

        let mut arms = Vec::new();
        while self.current_token != Token::RBrace {
            let pattern = self.parse_pattern()?;
            self.expect(Token::FatArrow)?;
            let body = self.parse_expression()?;

            arms.push(MatchArm { pattern, body });

            if self.current_token == Token::Comma {
                self.next_token();
            }
        }

        self.expect(Token::RBrace)?;
        Ok(MatchStmt {
            subject,
            arms,
            line,
            col,
        })
    }

    fn parse_pattern(&mut self) -> Result<Pattern, String> {
        match &self.current_token {
            Token::Any => {
                self.next_token();
                Ok(Pattern::Any)
            }
            Token::Number(_) | Token::Minus => self.parse_numeric_pattern(),
            Token::StringLiteral(value) => {
                let literal = Literal::String(value.clone());
                self.next_token();
                Ok(Pattern::Literal(literal))
            }
            Token::True | Token::False => {
                let literal = Literal::Bool(self.current_token == Token::True);
                self.next_token();
                Ok(Pattern::Literal(literal))
            }
            Token::Identifier(name) => {
                let name = name.clone();
                self.next_token();

                if self.current_token == Token::DoubleColon {
                    self.next_token();
                    let variant = self.parse_identifier()?;
                    let mut bindings = Vec::new();
                    if self.current_token == Token::LParen {
                        self.next_token();
                        if self.current_token != Token::RParen {
                            bindings.push(self.parse_identifier()?);
                            while self.current_token == Token::Comma {
                                self.next_token();
                                bindings.push(self.parse_identifier()?);
                            }
                        }
                        self.expect(Token::RParen)?;
                    }
                    return Ok(Pattern::Variant {
                        enum_name: name,
                        name: variant,
                        bindings,
                    });
                }

                if self.current_token == Token::If {
                    self.next_token();
                    let guard = self.parse_expression()?;
                    Ok(Pattern::Guard(name, guard))
                } else {
                    Ok(Pattern::Identifier(name))
                }
            }
            _ => Err(format!("Patrón inválido: {:?}", self.current_token)),
        }
    }

    fn parse_numeric_pattern(&mut self) -> Result<Pattern, String> {
        let start = self.parse_pattern_number()?;
        if self.current_token != Token::DotDot {
            return Ok(Pattern::Literal(start));
        }

        self.next_token();
        let end = self
            .parse_pattern_number()
            .map_err(|_| "Rango inválido".to_string())?;
        Ok(Pattern::Range(start, end))
    }

    fn parse_pattern_number(&mut self) -> Result<Literal, String> {
        let negative = self.current_token == Token::Minus;
        if negative {
            self.next_token();
        }
        if let Token::Number(number) = &self.current_token {
            let value = if negative {
                format!("-{number}")
            } else {
                number.clone()
            };
            self.next_token();
            Ok(Literal::Number(value))
        } else {
            Err("se esperaba un número en el patrón".to_string())
        }
    }

    fn parse_expression(&mut self) -> Result<Expression, String> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Result<Expression, String> {
        let left = self.parse_logical_or()?;
        if self.current_token == Token::Equal {
            self.next_token();
            let right = self.parse_assignment()?;
            Ok(Expression::Assign {
                target: Box::new(left),
                value: Box::new(right),
            })
        } else {
            Ok(left)
        }
    }

    fn parse_logical_or(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_logical_and()?;

        while self.current_token == Token::Or {
            self.next_token();
            let right = self.parse_logical_and()?;
            left = Expression::BinaryOp {
                left: Box::new(left),
                operator: BinaryOperator::Or,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_logical_and(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_equality()?;

        while self.current_token == Token::And {
            self.next_token();
            let right = self.parse_equality()?;
            left = Expression::BinaryOp {
                left: Box::new(left),
                operator: BinaryOperator::And,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_relational()?;

        loop {
            let op = match &self.current_token {
                Token::DoubleEqual => BinaryOperator::Eq,
                Token::NotEqual => BinaryOperator::Neq,
                _ => break,
            };
            self.next_token();
            let right = self.parse_relational()?;
            left = Expression::BinaryOp {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_relational(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_additive()?;

        loop {
            let op = match &self.current_token {
                Token::Less => BinaryOperator::Lt,
                Token::LessEqual => BinaryOperator::Le,
                Token::Greater => BinaryOperator::Gt,
                Token::GreaterEqual => BinaryOperator::Ge,
                Token::In => BinaryOperator::In,
                _ => break,
            };
            self.next_token();
            let right = self.parse_additive()?;
            left = Expression::BinaryOp {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_multiplicative()?;

        loop {
            let op = match &self.current_token {
                Token::Plus => BinaryOperator::Add,
                Token::Minus => BinaryOperator::Sub,
                _ => break,
            };
            self.next_token();
            let right = self.parse_multiplicative()?;
            left = Expression::BinaryOp {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expression, String> {
        let mut left = self.parse_unary()?;

        loop {
            let op = match &self.current_token {
                Token::Star => BinaryOperator::Mul,
                Token::Slash => BinaryOperator::Div,
                Token::Percent => BinaryOperator::Mod,
                _ => break,
            };
            self.next_token();
            let right = self.parse_unary()?;
            left = Expression::BinaryOp {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expression, String> {
        match &self.current_token {
            Token::Not => {
                self.next_token();
                let operand = self.parse_unary()?;
                Ok(Expression::UnaryOp {
                    operator: UnaryOperator::Not,
                    operand: Box::new(operand),
                })
            }
            Token::Minus => {
                self.next_token();
                let operand = self.parse_unary()?;
                Ok(Expression::UnaryOp {
                    operator: UnaryOperator::Neg,
                    operand: Box::new(operand),
                })
            }
            _ => self.parse_postfix(),
        }
    }

    fn expression_name_path(expression: &Expression) -> Option<String> {
        match expression {
            Expression::Identifier(name) => Some(name.clone()),
            Expression::FieldAccess { object, field } => {
                Some(format!("{}.{}", Self::expression_name_path(object)?, field))
            }
            _ => None,
        }
    }

    fn parse_postfix(&mut self) -> Result<Expression, String> {
        let mut expr = self.parse_primary()?;

        loop {
            match &self.current_token {
                Token::DoubleColon => {
                    let enum_name = match &expr {
                        Expression::Identifier(name) => name.clone(),
                        _ => break,
                    };
                    self.next_token();
                    let variant_name = self.parse_identifier()?;
                    let args = if self.current_token == Token::LParen {
                        self.next_token();
                        let args = self.parse_argument_list()?;
                        self.expect(Token::RParen)?;
                        args
                    } else {
                        Vec::new()
                    };
                    expr = Expression::EnumInit {
                        enum_name,
                        variant_name,
                        args,
                    };
                }
                Token::Dot => {
                    self.next_token();
                    let field = self.parse_identifier()?;
                    expr = Expression::FieldAccess {
                        object: Box::new(expr),
                        field,
                    };
                }
                Token::LParen => {
                    let name = match &expr {
                        Expression::Identifier(_) | Expression::FieldAccess { .. } => {
                            Self::expression_name_path(&expr)
                        }
                        _ => None,
                    };
                    if let Some(name) = name {
                        self.next_token();
                        let args = self.parse_argument_list()?;
                        self.expect(Token::RParen)?;
                        expr = Expression::FunctionCall { name, args };
                    } else {
                        break;
                    }
                }
                Token::As => {
                    self.next_token();
                    let target_type = self.parse_type()?;
                    expr = Expression::Cast {
                        expr: Box::new(expr),
                        target_type,
                    };
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expression, String> {
        match &self.current_token {
            Token::Res => {
                self.next_token();
                Ok(Expression::Res)
            }
            Token::Number(n) => {
                let lit = Literal::Number(n.clone());
                self.next_token();
                Ok(Expression::Literal(lit))
            }
            Token::StringLiteral(s) => {
                let lit = Literal::String(s.clone());
                self.next_token();
                Ok(Expression::Literal(lit))
            }
            Token::FormatStringLiteral(template) => {
                let template = template.clone();
                self.next_token();
                self.parse_format_string(&template)
            }
            Token::True => {
                self.next_token();
                Ok(Expression::Literal(Literal::Bool(true)))
            }
            Token::False => {
                self.next_token();
                Ok(Expression::Literal(Literal::Bool(false)))
            }
            Token::Identifier(name) => {
                let name = name.clone();
                self.next_token();

                // Struct init solo si parece literal: `Tipo { ... }` o `Tipo {}`
                let is_struct_init = if self.current_token == Token::LBrace {
                    let starts_upper = name
                        .chars()
                        .next()
                        .map(|c| c.is_uppercase())
                        .unwrap_or(false);
                    let brace_content_ok =
                        matches!(self.peek_token, Token::RBrace | Token::Identifier(_));
                    starts_upper && brace_content_ok
                } else {
                    false
                };

                if is_struct_init {
                    self.next_token();
                    let mut fields = Vec::new();

                    while self.current_token != Token::RBrace {
                        let field_name = self.parse_identifier()?;
                        self.expect(Token::Colon)?;
                        let value = self.parse_expression()?;
                        fields.push((field_name, value));

                        if self.current_token == Token::Comma {
                            self.next_token();
                        }
                    }
                    self.expect(Token::RBrace)?;

                    Ok(Expression::StructInit { name, fields })
                } else {
                    Ok(Expression::Identifier(name))
                }
            }
            Token::LParen => {
                self.next_token();
                let expr = self.parse_expression()?;
                self.expect(Token::RParen)?;
                Ok(expr)
            }
            _ => Err(format!("Expresión inválida: {:?}", self.current_token)),
        }
    }

    fn parse_format_string(&self, template: &str) -> Result<Expression, String> {
        let mut parts = Vec::new();
        let mut text = String::new();
        let mut chars = template.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '{' {
                if chars.peek() == Some(&'{') {
                    chars.next();
                    text.push('{');
                    continue;
                }
                if !text.is_empty() {
                    parts.push(Expression::Literal(Literal::String(std::mem::take(
                        &mut text,
                    ))));
                }
                let mut expression_text = String::new();
                let mut depth = 1usize;
                while let Some(inner) = chars.next() {
                    if inner == '{' {
                        depth += 1;
                    }
                    if inner == '}' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    expression_text.push(inner);
                }
                if depth != 0 {
                    return Err("f-string: falta '}'".to_string());
                }
                let mut parser = Parser::new(Lexer::new(&expression_text));
                let value = parser.parse_expression()?;
                if parser.current_token != Token::Eof {
                    return Err("expresión sobrante en f-string".to_string());
                }
                parts.push(Expression::FunctionCall {
                    name: "utils.stringify".to_string(),
                    args: vec![value],
                });
            } else if ch == '}' && chars.peek() == Some(&'}') {
                chars.next();
                text.push('}');
            } else {
                text.push(ch);
            }
        }
        if !text.is_empty() || parts.is_empty() {
            parts.push(Expression::Literal(Literal::String(text)));
        }
        let mut result = parts.remove(0);
        for part in parts {
            result = Expression::FunctionCall {
                name: "core.str_concat".to_string(),
                args: vec![result, part],
            };
        }
        Ok(result)
    }

    fn parse_argument_list(&mut self) -> Result<Vec<Expression>, String> {
        let mut args = Vec::new();

        if self.current_token == Token::RParen {
            return Ok(args);
        }

        args.push(self.parse_expression()?);

        while self.current_token == Token::Comma {
            self.next_token();
            args.push(self.parse_expression()?);
        }

        Ok(args)
    }

    fn parse_identifier(&mut self) -> Result<String, String> {
        if let Token::Identifier(name) = &self.current_token {
            let name = name.clone();
            self.next_token();
            Ok(name)
        } else {
            Err(format!(
                "Esperaba identificador, encontré {:?}",
                self.current_token
            ))
        }
    }
}
