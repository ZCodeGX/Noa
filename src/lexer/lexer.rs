use crate::lexer::token::Token;

pub struct Lexer {
    input: Vec<char>,
    position: usize,
    read_position: usize,
    ch: char,
    /// Línea (1-based) del carácter actual `ch`.
    line: usize,
    /// Columna (1-based) del carácter actual `ch`.
    column: usize,
    /// Línea/columna (1-based) donde comenzó el último token devuelto.
    token_line: usize,
    token_column: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        let mut lexer = Lexer {
            input: input.chars().collect(),
            position: 0,
            read_position: 0,
            ch: '\0',
            line: 1,
            column: 0,
            token_line: 1,
            token_column: 1,
        };
        lexer.read_char();
        lexer
    }

    /// Posición (línea, columna) 1-based del inicio del último token devuelto.
    pub fn token_position(&self) -> (usize, usize) {
        (self.token_line, self.token_column)
    }

    fn read_char(&mut self) {
        // Al salir del carácter actual, actualiza la posición del siguiente.
        if self.ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        if self.read_position >= self.input.len() {
            self.ch = '\0';
        } else {
            self.ch = self.input[self.read_position];
        }
        self.position = self.read_position;
        self.read_position += 1;
    }

    fn peek_char(&self) -> char {
        if self.read_position >= self.input.len() {
            '\0'
        } else {
            self.input[self.read_position]
        }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace_and_comments();
        // Posición de inicio del token que va a producirse.
        self.token_line = self.line;
        self.token_column = self.column;

        let tok = match self.ch {
            // === UNIFICADO: maneja =, ==, => ===
            '=' => {
                if self.peek_char() == '=' {
                    self.read_char();
                    Token::DoubleEqual
                } else if self.peek_char() == '>' {
                    self.read_char();
                    Token::FatArrow
                } else {
                    Token::Equal
                }
            }
            '+' => Token::Plus,
            '-' => {
                if self.peek_char() == '>' {
                    self.read_char();
                    Token::Arrow
                } else {
                    Token::Minus
                }
            }
            '*' => Token::Star,
            '/' => Token::Slash,
            '%' => Token::Percent,
            '!' => {
                if self.peek_char() == '=' {
                    self.read_char();
                    Token::NotEqual
                } else {
                    Token::Illegal(self.ch.to_string())
                }
            }
            '<' => {
                if self.peek_char() == '=' {
                    self.read_char();
                    Token::LessEqual
                } else {
                    Token::Less
                }
            }
            '>' => {
                if self.peek_char() == '=' {
                    self.read_char();
                    Token::GreaterEqual
                } else {
                    Token::Greater
                }
            }
            '(' => Token::LParen,
            ')' => Token::RParen,
            '{' => Token::LBrace,
            '}' => Token::RBrace,
            ':' => {
                if self.peek_char() == ':' {
                    self.read_char();
                    Token::DoubleColon
                } else {
                    Token::Colon
                }
            }
            // === NUEVO: maneja . y .. ===
            '.' => {
                if self.peek_char() == '.' {
                    self.read_char();
                    if self.peek_char() == '.' {
                        self.read_char();
                        Token::Ellipsis
                    } else {
                        Token::DotDot
                    }
                } else {
                    Token::Dot
                }
            }
            ',' => Token::Comma,
            ';' => Token::Semicolon,
            'f' if self.peek_char() == '"' => return self.read_format_string(),
            'a'..='z' | 'A'..='Z' | '_' => return self.read_identifier(),
            '0'..='9' => return self.read_number(),
            '"' => return self.read_string(),
            '\0' => Token::Eof,
            _ => Token::Illegal(self.ch.to_string()),
        };

        self.read_char();
        tok
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            match self.ch {
                ' ' | '\t' | '\n' | '\r' => self.read_char(),
                '/' => {
                    if self.peek_char() == '/' {
                        // Comentario de una línea: //
                        self.read_char(); // consume '/'
                        self.read_char(); // consume '/'
                        while self.ch != '\0' && self.ch != '\n' {
                            self.read_char();
                        }
                    } else if self.peek_char() == '*' {
                        // Comentario multilínea: /* */
                        self.read_char(); // consume '/'
                        self.read_char(); // consume '*'
                        loop {
                            if self.ch == '\0' {
                                break; // EOF inesperado en comentario
                            }
                            if self.ch == '*' && self.peek_char() == '/' {
                                self.read_char(); // consume '*'
                                self.read_char(); // consume '/'
                                break;
                            }
                            self.read_char();
                        }
                    } else {
                        break; // Es solo un slash '/'
                    }
                }
                _ => break,
            }
        }
    }

    fn read_identifier(&mut self) -> Token {
        let position = self.position;
        while matches!(self.ch, 'a'..='z' | 'A'..='Z' | '0'..='9' | '_') {
            self.read_char();
        }
        let ident: String = self.input[position..self.position].iter().collect();
        Token::lookup_keyword(&ident)
    }

    fn read_number(&mut self) -> Token {
        let position = self.position;
        while self.ch.is_ascii_digit() {
            self.read_char();
        }
        if self.ch == '.' && self.peek_char() != '.' {
            self.read_char();
            while self.ch.is_ascii_digit() {
                self.read_char();
            }
        }
        let number: String = self.input[position..self.position].iter().collect();
        Token::Number(number)
    }

    fn read_string(&mut self) -> Token {
        self.read_char(); // consume '"' inicial
        let mut string_val = String::new();
        while self.ch != '"' && self.ch != '\0' {
            if self.ch == '\\' {
                self.read_char();
                let escaped = match self.ch {
                    '"' => '"',
                    '\\' => '\\',
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'b' => '\u{0008}',
                    'f' => '\u{000c}',
                    _ => return Token::Illegal(format!("escape inválido: \\{}", self.ch)),
                };
                string_val.push(escaped);
            } else {
                string_val.push(self.ch);
            }
            self.read_char();
        }
        if self.ch == '"' {
            self.read_char(); // consume '"' final
            Token::StringLiteral(string_val)
        } else {
            Token::Illegal("cadena sin cerrar".to_string())
        }
    }

    fn read_format_string(&mut self) -> Token {
        self.read_char(); // consume f
        self.read_char(); // consume opening quote
        let mut value = String::new();
        while self.ch != '"' && self.ch != '\0' {
            if self.ch == '\\' {
                self.read_char();
                let escaped = match self.ch {
                    '"' => '"',
                    '\\' => '\\',
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    _ => return Token::Illegal(format!("escape inválido: \\{}", self.ch)),
                };
                value.push(escaped);
            } else {
                value.push(self.ch);
            }
            self.read_char();
        }
        if self.ch == '"' {
            self.read_char();
            Token::FormatStringLiteral(value)
        } else {
            Token::Illegal("cadena f sin cerrar".to_string())
        }
    }
}
