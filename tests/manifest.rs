use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TestProject {
    path: PathBuf,
}

impl TestProject {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "noa-manifest-{name}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.path.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn noa(&self, args: &[&str]) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_noa"))
            .args(args)
            .current_dir(&self.path)
            .output()
            .expect("debe ejecutar noa")
    }
}

impl Drop for TestProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn manifest_build_links_native_library_and_run_uses_project_bin() {
    let project = TestProject::new("native");
    project.write(
        "noa.toml",
        r#"[package]
name = "native-test"
version = "0.1.0"

[lib]
name = "maths"
path = "src/math.noa"

[[bin]]
name = "app"
path = "src/main.noa"
"#,
    );
    project.write(
        "src/math.noa",
        "fn helper(n: i64) -> i64 { return n + n; }\npub extern \"C\" fn twice(n: i64) -> i64 { return helper(n); }\n",
    );
    project.write(
        "src/main.noa",
        r#"import Lib::Str;
import Lib::print;
extern "C" fn twice(n: i64) -> i64;
fn main() { print(Str(twice(21))); }
"#,
    );

    let build = project.noa(&["build"]);
    assert!(
        build.status.success(),
        "noa build falló: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(project.path.join("target/lib/libmaths.a").is_file());
    let shared_library = project.path.join("target/lib/libmaths.so");
    assert!(shared_library.is_file());
    assert!(project.path.join("target/bin/app").is_file());
    let symbols = Command::new("nm")
        .args(["-D", "--defined-only"])
        .arg(&shared_library)
        .output()
        .expect("debe ejecutar nm");
    assert!(symbols.status.success());
    let symbols = String::from_utf8_lossy(&symbols.stdout);
    assert!(symbols.contains(" twice"), "no se exportó twice: {symbols}");
    assert!(
        !symbols.contains(" helper") && !symbols.contains(" noa_panic"),
        "se exportaron funciones internas: {symbols}"
    );

    fs::remove_file(project.path.join("target/bin/app")).unwrap();
    let run = project.noa(&[
        "run",
        "--",
        "--config",
        "missing.toml",
        "-o",
        "not-an-output",
    ]);
    assert!(
        run.status.success(),
        "noa run falló: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(project.path.join("target/bin/app").is_file());
    assert!(
        String::from_utf8_lossy(&run.stdout).contains("42"),
        "salida inesperada: {}",
        String::from_utf8_lossy(&run.stdout)
    );
}

#[test]
fn manifest_build_resolves_fstrings_in_local_modules() {
    let project = TestProject::new("fstring");
    project.write(
        "noa.toml",
        r#"[package]
name = "hola"
version = "0.1.0"

[[bin]]
name = "hola"
path = "src/main.noa"
"#,
    );
    project.write(
        "src/main.noa",
        "import Lib::print;\nimport saludo;\nfn main() { saludo(\"mundo\"); print(\"Hola, mundo!\\n\"); }\n",
    );
    project.write(
        "src/saludo.noa",
        "import Lib::print;\npub fn saludo(message: string) { print(f\"Hola {message} {42}\\n\"); }\n",
    );

    let build = project.noa(&["build"]);
    assert!(
        build.status.success(),
        "noa build falló: {}",
        String::from_utf8_lossy(&build.stderr)
    );

    let run = Command::new(project.path.join("target/bin/hola"))
        .output()
        .expect("debe ejecutar el binario compilado");
    assert!(run.status.success());
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "Hola mundo 42\nHola, mundo!\n",
        "salida inesperada (incluidos espacios)"
    );
}

#[test]
fn manifest_build_links_bool_string_conversion_with_prelude_strcmp() {
    let project = TestProject::new("bool-conversion");
    project.write(
        "noa.toml",
        r#"[package]
name = "bool-conversion"
version = "0.1.0"

[[bin]]
name = "bool-conversion"
path = "src/main.noa"
"#,
    );
    project.write(
        "src/main.noa",
        "import Lib::Bool;\nimport Lib::print;\nfn main() { if Bool(\"true\") { print(\"true\\n\"); } else { print(\"false\\n\"); } }\n",
    );

    let build = project.noa(&["build"]);
    assert!(
        build.status.success(),
        "noa build falló: {}",
        String::from_utf8_lossy(&build.stderr)
    );

    let run = Command::new(project.path.join("target/bin/bool-conversion"))
        .output()
        .expect("debe ejecutar el binario compilado");
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout), "true\n");
}

#[test]
fn manifest_builds_all_bins_and_run_requires_selection_when_ambiguous() {
    let project = TestProject::new("multiple");
    project.write(
        "noa.toml",
        r#"[package]
name = "multi"
version = "0.1.0"

[build]
output_dir = "out"
opt = 1

[[bin]]
name = "first"
path = "src/first.noa"
output = "dist/first"

[[bin]]
name = "second"
path = "src/second.noa"
opt = 0

[[bin]]
name = "native"
path = "src/native.nc"
"#,
    );
    project.write("src/first.noa", "fn main() {}\n");
    project.write("src/second.noa", "fn main() {}\n");
    project.write(
        "src/native.nc",
        "func main() -> i32\n  r0:i32 = const 0\n  return r0\nend\n",
    );

    let run_without_selection = project.noa(&["run"]);
    assert!(!run_without_selection.status.success());
    assert!(String::from_utf8_lossy(&run_without_selection.stderr).contains("--bin"));

    let build = project.noa(&["build"]);
    assert!(
        build.status.success(),
        "noa build falló: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(project.path.join("dist/first").is_file());
    assert!(project.path.join("out/bin/second").is_file());
    assert!(project.path.join("out/bin/native").is_file());

    let run_selected = project.noa(&["run", "--bin", "second"]);
    assert!(
        run_selected.status.success(),
        "noa run --bin falló: {}",
        String::from_utf8_lossy(&run_selected.stderr)
    );

    let run_ll_only = project.noa(&["run", "--bin", "second", "--ll-only"]);
    assert!(!run_ll_only.status.success());
    assert!(String::from_utf8_lossy(&run_ll_only.stderr).contains("--ll-only"));
}
