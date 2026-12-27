//! Sistema de errores del compilador noa.
//!
//! Cada error lleva un `ErrorKind` con nombre (`ErrorSyntax`, `ErrorType`, …),
//! nunca códigos numéricos tipo `E042`. La salida a consola se colorea cuando
//! stderr es un TTY (respeta `NO_COLOR`).

use std::fmt;
use std::io::IsTerminal;

/// Categoría con nombre de un error. Sin códigos numéricos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// Lexer y parser: la forma del programa no es válida.
    ErrorSyntax,
    /// Análisis semántico y de tipos.
    ErrorType,
    /// Resolución de imports y reglas de la biblioteca `Lib::`.
    ErrorModule,
    /// Análisis de propiedad / préstamos (noaDO).
    ErrorOwnership,
    /// Verificador matemático (contratos, terminación).
    ErrorVerify,
    /// Restricciones del backend LLVM (`validate_supported`).
    ErrorBackend,
    /// Enlace con `clang` y bibliotecas nativas.
    ErrorLink,
    /// CLI, `noa.toml` y opciones de configuración.
    ErrorConfig,
    /// Sistema de archivos y ejecución de procesos.
    ErrorIO,
    /// Uso incorrecto del compilador (argumentos, programa).
    ErrorCli,
}

impl ErrorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorKind::ErrorSyntax => "ErrorSyntax",
            ErrorKind::ErrorType => "ErrorType",
            ErrorKind::ErrorModule => "ErrorModule",
            ErrorKind::ErrorOwnership => "ErrorOwnership",
            ErrorKind::ErrorVerify => "ErrorVerify",
            ErrorKind::ErrorBackend => "ErrorBackend",
            ErrorKind::ErrorLink => "ErrorLink",
            ErrorKind::ErrorConfig => "ErrorConfig",
            ErrorKind::ErrorIO => "ErrorIO",
            ErrorKind::ErrorCli => "ErrorCli",
        }
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Error de nivel CLI/compilador con categoría y mensaje.
#[derive(Debug, Clone)]
pub struct CliError {
    pub kind: ErrorKind,
    pub message: String,
}

impl CliError {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn syntax(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::ErrorSyntax, message)
    }

    pub fn ty(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::ErrorType, message)
    }

    pub fn module(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::ErrorModule, message)
    }

    pub fn ownership(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::ErrorOwnership, message)
    }

    pub fn verify(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::ErrorVerify, message)
    }

    pub fn backend(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::ErrorBackend, message)
    }

    pub fn link(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::ErrorLink, message)
    }

    pub fn config(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::ErrorConfig, message)
    }

    pub fn io(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::ErrorIO, message)
    }

    pub fn cli(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::ErrorCli, message)
    }

    /// Representación para consola, con color si corresponde.
    pub fn render(&self) -> String {
        let kind = self.kind.as_str();
        if colors_enabled() {
            // error en rojo negrita, [Kind] en cian negrita
            format!(
                "\x1b[1;31merror\x1b[0m\x1b[1;36m[{}]\x1b[0m: {}",
                kind, self.message
            )
        } else {
            format!("error[{}]: {}", kind, self.message)
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render())
    }
}

impl std::error::Error for CliError {}

/// true si la salida de error debe llevar colores ANSI.
pub fn colors_enabled() -> bool {
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    std::io::stderr().is_terminal()
}

fn paint(bold_color: &str, text: &str) -> String {
    if colors_enabled() {
        format!("\x1b[{}m{}\x1b[0m", bold_color, text)
    } else {
        text.to_string()
    }
}

/// Aviso no fatal (`[warn] …`), en amarillo en TTY.
pub fn print_warning(message: &str) {
    eprintln!("{}", paint("33", &format!("[warn] {}", message)));
}

/// Aviso de modo `--force` (`[force] …`), en magenta en TTY.
pub fn print_force(message: &str) {
    eprintln!("{}", paint("35", &format!("[force] {}", message)));
}

/// Mensaje de éxito, en verde en TTY.
pub fn print_success(message: &str) {
    if colors_enabled() {
        println!("\x1b[32m{}\x1b[0m", message);
    } else {
        println!("{}", message);
    }
}
