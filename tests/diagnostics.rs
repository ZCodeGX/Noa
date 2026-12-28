// tests/diagnostics.rs — formato de errores estilo rustc:
// `error[Kind]: mensaje`, `--> archivo:l:c`, snippet con caret y notas.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct DiagProject {
    dir: PathBuf,
}

impl DiagProject {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "noa_diag_{}_{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(dir.join("src")).unwrap();
        DiagProject { dir }
    }

    fn write(&self, name: &str, source: &str) -> PathBuf {
        let path = self.dir.join(name);
        fs::write(&path, source).unwrap();
        path
    }

    /// Compila `source` como `src/main.noa` y devuelve el stderr del compilador.
    fn compile_error(&self, source: &str) -> String {
        let input = self.write("src/main.noa", source);
        let output = Command::new(env!("CARGO_BIN_EXE_noa"))
            .arg("build")
            .arg(&input)
            .arg("-o")
            .arg(self.dir.join("out"))
            .output()
            .expect("debe ejecutar el compilador");
        assert!(
            !output.status.success(),
            "se esperaba un error de compilación; stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stderr).into_owned()
    }
}

impl Drop for DiagProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn assert_diagnostic(stderr: &str, kind: &str, file: &Path, line: usize, col: usize) {
    assert!(
        stderr.contains(&format!("error[{}]", kind)),
        "falta cabecera error[{}]:\n{}",
        kind,
        stderr
    );
    let expected = format!("--> {}:{}:{}", file.display(), line, col);
    assert!(
        stderr.contains(&expected),
        "falta ubicación {}:\n{}",
        expected,
        stderr
    );
    let caret = stderr
        .lines()
        .find(|l| l.contains('^'))
        .expect("debe haber una línea con caret '^'");
    let code_line = stderr
        .lines()
        .find(|l| l.contains('|') && !l.contains('^') && !l.starts_with("  |"))
        .expect("debe haber una línea con el snippet");
    // Ambas líneas usan el mismo gutter: `N | snippet` y `  | <espacios>^`.
    let snippet_start = code_line.find('|').unwrap() + 2;
    assert_eq!(
        caret.find('^'),
        Some(snippet_start + col - 1),
        "el caret debe alinearse con la columna {}:\n{}\n{}",
        col,
        code_line,
        caret
    );
    // El número de línea del gutter debe coincidir con la ubicación.
    assert!(
        code_line.trim_start().starts_with(&format!("{} |", line)),
        "gutter incorrecto:\n{}",
        code_line
    );
}

#[test]
fn type_mismatch_reports_location_snippet_and_note() {
    let project = DiagProject::new();
    let stderr = project.compile_error(
        "fn main() {\n    var x: i64 = \"hola\";\n    print(x);\n}\n",
    );
    let input = project.dir.join("src/main.noa");
    assert_diagnostic(&stderr, "ErrorType", &input, 2, 5);
    assert!(
        stderr.contains("no coincide con inicializador"),
        "falta el mensaje:\n{}",
        stderr
    );
    assert!(
        stderr.contains("= nota:"),
        "falta la nota '= nota: …':\n{}",
        stderr
    );
    assert!(
        stderr.contains("Int("),
        "la nota debería sugerir la conversión Int(...):\n{}",
        stderr
    );
}

#[test]
fn syntax_error_reports_token_position() {
    let project = DiagProject::new();
    let stderr = project.compile_error("fn main() {\n    let x = 5;\n}\n");
    let input = project.dir.join("src/main.noa");
    assert_diagnostic(&stderr, "ErrorSyntax", &input, 2, 9);
    assert!(
        stderr.contains("= nota:"),
        "falta la nota de sugerencia:\n{}",
        stderr
    );
}

#[test]
fn immutable_assignment_points_at_function_and_suggests_mut() {
    let project = DiagProject::new();
    let stderr =
        project.compile_error("fn main() {\n    var x: i64 = 1;\n    x = 2;\n}\n");
    let input = project.dir.join("src/main.noa");
    assert_diagnostic(&stderr, "ErrorType", &input, 1, 4);
    assert!(
        stderr.contains("inmutable"),
        "falta el mensaje de inmutabilidad:\n{}",
        stderr
    );
    assert!(
        stderr.contains("mut"),
        "la nota debería sugerir `mut`:\n{}",
        stderr
    );
}

#[test]
fn arithmetic_type_error_points_at_statement_and_notes_conversion() {
    let project = DiagProject::new();
    let stderr =
        project.compile_error("fn main() {\n    var y: i64 = 1;\n    var z: i64 = y + \"x\";\n}\n");
    let input = project.dir.join("src/main.noa");
    assert_diagnostic(&stderr, "ErrorType", &input, 3, 5);
    assert!(
        stderr.contains("= nota:"),
        "falta la nota de conversión:\n{}",
        stderr
    );
}
