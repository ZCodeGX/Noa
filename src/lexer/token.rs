#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // --- Palabras Reservadas (40) ---
    // Declaraciones
    Fn,
    Var,
    Const,
    Struct,
    Enum,
    // Control de flujo
    If,
    Elif,
    Else,
    While,
    For,
    Match,
    Return,
    Break,
    Continue,
    // Contratos formales
    Req,
    Post,
    Res,
    // Lógica
    And,
    Or,
    Not,
    In,
    // Tipos
    Int,
    I64,
    U64,
    I32,
    U32,
    Float,
    Bool,
    String,
    // Literales
    True,
    False,
    // Conversión y Módulos
    As,
    Import,
    From,
    Extern,
    Pub,
    // noaDO (Memoria)
    Mut,
    Own,
    Borrow,
    Bmut,
    // Match y Compilador
    Any,
    Assert,
    Panic,

    // --- Identificadores y Literales ---
    Identifier(String),
    Number(String),
    StringLiteral(String),
    FormatStringLiteral(String),

    // --- Símbolos ---
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Equal,
    DoubleEqual,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    LParen,
    RParen,
    LBrace,
    RBrace,
    Colon,
    DoubleColon,
    Comma,
    Semicolon,
    Arrow,    // ->
    FatArrow, // =>
    Dot,      // .
    DotDot,   // ..
    Ellipsis, // ...

    // --- Especiales ---
    Illegal(String), // Carácter no reconocido
    Eof,             // Fin de archivo
}

impl Token {
    pub fn lookup_keyword(ident: &str) -> Token {
        match ident {
            "fn" => Token::Fn,
            "var" => Token::Var,
            "const" => Token::Const,
            "struct" => Token::Struct,
            "enum" => Token::Enum,
            "if" => Token::If,
            "elif" => Token::Elif,
            "else" => Token::Else,
            "while" => Token::While,
            "for" => Token::For,
            "match" => Token::Match,
            "return" => Token::Return,
            "break" => Token::Break,
            "continue" => Token::Continue,
            "req" => Token::Req,
            "post" => Token::Post,
            "res" => Token::Res,
            "and" => Token::And,
            "or" => Token::Or,
            "not" => Token::Not,
            "in" => Token::In,
            "int" => Token::Int,
            "i64" => Token::I64,
            "u64" => Token::U64,
            "i32" => Token::I32,
            "u32" => Token::U32,
            "float" => Token::Float,
            "bool" => Token::Bool,
            "string" => Token::String,
            "true" => Token::True,
            "false" => Token::False,
            "as" => Token::As,
            "import" => Token::Import,
            "from" => Token::From,
            "extern" => Token::Extern,
            "pub" => Token::Pub,
            "mut" => Token::Mut,
            "own" => Token::Own,
            "borrow" => Token::Borrow,
            "bmut" => Token::Bmut,
            "any" => Token::Any,
            "assert" => Token::Assert,
            "panic" => Token::Panic,
            _ => Token::Identifier(ident.to_string()),
        }
    }
}
