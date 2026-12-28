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

/// Ubicación en un archivo fuente (línea y columna 1-based) con el snippet
/// de la línea exacta, para mostrar el código bajo `-->`.
#[derive(Debug, Clone)]
pub struct Location {
    pub file: String,
    pub line: usize,
    pub col: usize,
    /// Ancho del subrayado `^` en caracteres (mínimo 1).
    pub len: usize,
    /// Texto exacto de la línea indicada.
    pub snippet: String,
}

impl Location {
    pub fn new(
        file: impl Into<String>,
        line: usize,
        col: usize,
        len: usize,
        snippet: impl Into<String>,
    ) -> Self {
        Self {
            file: file.into(),
            line: line.max(1),
            col: col.max(1),
            len: len.max(1),
            snippet: snippet.into(),
        }
    }
}

/// Error de nivel CLI/compilador con categoría, mensaje, ubicación opcional
/// y notas (`= nota: …`) con sugerencias de arreglo.
#[derive(Debug, Clone)]
pub struct CliError {
    pub kind: ErrorKind,
    pub message: String,
    pub location: Option<Location>,
    pub notes: Vec<String>,
}

impl CliError {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            location: None,
            notes: Vec::new(),
        }
    }

    /// Adjunta la ubicación del error (archivo, línea, columna, snippet).
    pub fn with_location(mut self, location: Location) -> Self {
        self.location = Some(location);
        self
    }

    /// Adjunta una nota `= nota: …` al error.
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    /// Añade sugerencias de arreglo generadas por [`suggest`] según el
    /// tipo y el mensaje del error.
    pub fn with_suggestions(mut self) -> Self {
        let notes = suggest(self.kind, &self.message);
        self.notes.extend(notes);
        self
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

    /// Representación para consola, con color si corresponde. Si hay
    /// ubicación, muestra el snippet con caret estilo rustc y las notas.
    pub fn render(&self) -> String {
        self.render_with(colors_enabled())
    }

    /// Renderiza con control explícito de color (para tests).
    pub fn render_with(&self, color: bool) -> String {
        let kind = self.kind.as_str();
        let head = if color {
            // error en rojo negrita, [Kind] en cian negrita
            format!(
                "\x1b[1;31merror\x1b[0m\x1b[1;36m[{}]\x1b[0m: {}",
                kind, self.message
            )
        } else {
            format!("error[{}]: {}", kind, self.message)
        };

        let mut out = head;

        if let Some(location) = &self.location {
            let gutter_pad = " ".repeat(location.line.to_string().len());
            let arrow = format!("  --> {}:{}:{}", location.file, location.line, location.col);
            let code = format!(
                "{:>width$} | {}",
                location.line,
                location.snippet,
                width = gutter_pad.len()
            );
            let caret = format!(
                "{} | {}{}",
                gutter_pad,
                " ".repeat(location.col.saturating_sub(1)),
                "^".repeat(location.len.max(1))
            );

            if color {
                out.push_str(&format!(
                    "\n\x1b[1;34m{}\x1b[0m\n\x1b[1;34m{} |\x1b[0m\n{}\n\x1b[1;31m{}\x1b[0m\n\x1b[1;34m{} |\x1b[0m",
                    arrow, gutter_pad, code, caret, gutter_pad
                ));
            } else {
                out.push_str(&format!(
                    "\n{}\n{} |\n{}\n{}\n{} |",
                    arrow, gutter_pad, code, caret, gutter_pad
                ));
            }
        }

        for note in &self.notes {
            if color {
                out.push_str(&format!("\n\x1b[1;34m  = nota:\x1b[0m {}", note));
            } else {
                out.push_str(&format!("\n  = nota: {}", note));
            }
        }

        out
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

/// Sugerencias de arreglo (`= nota: …`) para los errores más comunes.
/// Devuelve una lista vacía cuando no hay consejo aplicable.
pub fn suggest(kind: ErrorKind, message: &str) -> Vec<String> {
    let mut notes = Vec::new();

    match kind {
        ErrorKind::ErrorType => {
            if message.contains("no coincide con inicializador")
                || message.contains("Asignación incompatible")
                || message.contains("Tipos incompatibles")
                || message.contains("esperaba")
            {
                notes.push(
                    "convierte el valor con Int(...), Float(...) o Str(...) según el tipo \
                     esperado; p. ej. Int(\"hola\") para i64"
                        .to_string(),
                );
            }
            if message.contains("inmutable") {
                notes.push(
                    "declara la variable con `mut` (var mut nombre) para poder reasignarla"
                        .to_string(),
                );
            }
            if message.contains("no definida") || message.contains("no existe") {
                notes.push(
                    "revisa el nombre o importa el módulo que lo define \
                     (import Lib::… / import ruta::módulo)"
                        .to_string(),
                );
            }
            if message.contains("argumento") || message.contains("Argumento") {
                notes.push(
                    "ajusta los argumentos de la llamada a la firma declarada (tipos y orden)"
                        .to_string(),
                );
            }
        }
        ErrorKind::ErrorSyntax => {
            notes.push(
                "revisa la línea marcada: suele faltar `;`, `}` o un token esperado en esa \
                 posición"
                    .to_string(),
            );
        }
        ErrorKind::ErrorOwnership => {
            notes.push(
                "revisa la propiedad: usa `own` para transferir, `borrow`/`bmut` para acceder \
                 sin mover"
                    .to_string(),
            );
        }
        ErrorKind::ErrorModule => {
            notes.push(
                "verifica la ruta del import: solo `import Lib::segmentos;` (full) o \
                 `import ruta::módulo;`"
                    .to_string(),
            );
        }
        _ => {}
    }

    notes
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_without_location_is_single_line() {
        let error = CliError::config("algo malo");
        assert_eq!(error.render_with(false), "error[ErrorConfig]: algo malo");
    }

    #[test]
    fn render_with_location_shows_snippet_caret_and_note() {
        let error = CliError::ty("tipo incompatible en asignación")
            .with_location(Location::new(
                "src/main.noa",
                10,
                5,
                1,
                "var x: i64 = \"hola\";",
            ))
            .with_note("esperaba 'i64', encontró 'string'. Usa Int(\"hola\") para convertir.");
        let text = error.render_with(false);

        assert!(text.starts_with("error[ErrorType]: tipo incompatible en asignación"));
        assert!(text.contains("--> src/main.noa:10:5"));
        assert!(text.contains("10 | var x: i64 = \"hola\";"));
        // caret alineado bajo la 'x' (columna 5)
        let caret_line = text
            .lines()
            .find(|line| line.contains('^'))
            .expect("debe haber línea de caret");
        let code_line = text
            .lines()
            .find(|line| line.contains("10 |"))
            .expect("línea de código");
        assert_eq!(
            caret_line.find('^'),
            code_line.find('x'),
            "caret debe alinearse con la columna del error"
        );
        assert!(text.contains("= nota: esperaba 'i64', encontró 'string'"));
    }

    #[test]
    fn suggest_type_mismatch_mentions_conversion() {
        let notes = suggest(
            ErrorKind::ErrorType,
            "Variable 'x': tipo declarado I64 no coincide con inicializador String",
        );
        assert!(!notes.is_empty());
        assert!(notes[0].contains("Int("));
    }

    #[test]
    fn suggest_immutable_variable_recommends_mut() {
        let notes = suggest(
            ErrorKind::ErrorType,
            "No se puede asignar a variable inmutable 'x'",
        );
        assert!(notes.iter().any(|note| note.contains("mut")));
    }

    #[test]
    fn with_suggestions_attaches_notes() {
        let error = CliError::ty("Asignación incompatible: I64 = String").with_suggestions();
        assert!(!error.notes.is_empty());
    }
}
