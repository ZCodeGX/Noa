// src/parser/ast.rs

#![allow(dead_code)]

/// Programa completo
#[derive(Debug, Clone)]
pub struct Program {
    pub items: Vec<ModuleItem>,
}

/// Elemento de módulo (declaración o importación)
#[derive(Debug, Clone)]
pub enum ModuleItem {
    Declaration(Declaration),
    Import(ImportStmt),
}

/// Declaraciones
#[derive(Debug, Clone)]
pub enum Declaration {
    Function(FunctionDecl),
    Variable(VarDecl),
    Struct(StructDecl),
    Enum(EnumDecl),
}

/// Declaración de función
#[derive(Debug, Clone)]
pub struct FunctionDecl {
    pub name: String,
    pub params: Vec<Parameter>,
    pub return_type: Option<Type>,
    pub contracts: Contracts,
    pub body: Vec<Statement>,
    pub is_public: bool,
    pub is_extern: bool,
    pub abi: Option<String>,
    pub is_variadic: bool,
}

/// Parámetro de función
#[derive(Debug, Clone)]
pub struct Parameter {
    pub memory_modifier: Option<MemoryModifier>,
    pub name: String,
    pub param_type: Type,
}

/// Modificador de memoria (noaDO)
#[derive(Debug, Clone, PartialEq)]
pub enum MemoryModifier {
    Own,
    Borrow,
    Bmut,
}

/// Contratos formales
#[derive(Debug, Clone, Default)]
pub struct Contracts {
    pub requires: Vec<Expression>,
    pub ensures: Vec<Expression>,
}

/// Declaración de variable
#[derive(Debug, Clone)]
pub struct VarDecl {
    pub mutable: bool,
    pub name: String,
    pub var_type: Option<Type>,
    pub initializer: Option<Expression>,
}

/// Declaración de struct
#[derive(Debug, Clone)]
pub struct StructDecl {
    pub name: String,
    pub fields: Vec<StructField>,
}

/// Campo de struct
#[derive(Debug, Clone)]
pub struct StructField {
    pub public: bool,
    pub name: String,
    pub field_type: Type,
}

/// Declaración de enum
#[derive(Debug, Clone)]
pub struct EnumDecl {
    pub name: String,
    pub variants: Vec<EnumVariant>,
}

/// Variante de enum
#[derive(Debug, Clone)]
pub struct EnumVariant {
    pub name: String,
    pub fields: Vec<Type>,
}

/// Importación
#[derive(Debug, Clone)]
pub enum ImportStmt {
    Full {
        path: Vec<String>,
    },
    Selective {
        path: Vec<String>,
        names: Vec<String>,
    },
}

/// Tipos
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    I64,
    U64,
    I32,
    U32,
    Float,
    Bool,
    String,
    Custom(String),
}

/// Sentencias (statements)
#[derive(Debug, Clone)]
pub enum Statement {
    VarDecl(VarDecl),
    Assignment { target: String, value: Expression },
    Expression(Expression),
    If(IfStmt),
    While(WhileStmt),
    For(ForStmt),
    Match(MatchStmt),
    Return(Option<Expression>),
    Break,
    Continue,
    Assert(Expression),
    Panic(Expression),
}

/// If statement
#[derive(Debug, Clone)]
pub struct IfStmt {
    pub condition: Expression,
    pub then_block: Vec<Statement>,
    pub elif_blocks: Vec<(Expression, Vec<Statement>)>,
    pub else_block: Option<Vec<Statement>>,
}

/// While statement
#[derive(Debug, Clone)]
pub struct WhileStmt {
    pub condition: Expression,
    pub body: Vec<Statement>,
}

/// For statement
#[derive(Debug, Clone)]
pub struct ForStmt {
    pub variable: String,
    pub iterator: Expression,
    pub range_end: Option<Expression>,
    pub body: Vec<Statement>,
}

/// Match statement
#[derive(Debug, Clone)]
pub struct MatchStmt {
    pub subject: Expression,
    pub arms: Vec<MatchArm>,
}

/// Brazo de match
#[derive(Debug, Clone)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub body: Expression,
}

/// Patrones de match
#[derive(Debug, Clone)]
pub enum Pattern {
    Literal(Literal),
    Identifier(String),
    Variant {
        enum_name: String,
        name: String,
        bindings: Vec<String>,
    },
    Range(Literal, Literal),
    Guard(String, Expression),
    Any,
}

/// Expresiones
#[derive(Debug, Clone)]
pub enum Expression {
    Literal(Literal),
    Identifier(String),
    Res, // referencia al valor de retorno en `post`
    BinaryOp {
        left: Box<Expression>,
        operator: BinaryOperator,
        right: Box<Expression>,
    },
    UnaryOp {
        operator: UnaryOperator,
        operand: Box<Expression>,
    },
    FunctionCall {
        name: String,
        args: Vec<Expression>,
    },
    EnumInit {
        enum_name: String,
        variant_name: String,
        args: Vec<Expression>,
    },
    StructInit {
        name: String,
        fields: Vec<(String, Expression)>,
    },
    FieldAccess {
        object: Box<Expression>,
        field: String,
    },
    Cast {
        expr: Box<Expression>,
        target_type: Type,
    },
    Assign {
        target: Box<Expression>,
        value: Box<Expression>,
    },
}

/// Literales
#[derive(Debug, Clone)]
pub enum Literal {
    Number(String),
    String(String),
    Bool(bool),
}

/// Operadores binarios
#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOperator {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Neq,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    In,
}

/// Operadores unarios
#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOperator {
    Not,
    Neg,
}
