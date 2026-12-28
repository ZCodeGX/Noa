use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TestDirectory {
    path: PathBuf,
}

impl TestDirectory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "noa-new-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn run_new(&self) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_noa"))
            .arg("new")
            .current_dir(&self.path)
            .output()
            .expect("debe ejecutar `noa new`")
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn new_creates_config_and_runnable_hello_world_in_current_directory() {
    let project = TestDirectory::new();
    let output = project.run_new();
    assert!(
        output.status.success(),
        "noa new falló: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let config = fs::read_to_string(project.path.join("noa.toml")).unwrap();
    assert!(config.contains("[package]"));
    assert!(config.contains("[[bin]]"));
    assert!(config.contains("path = \"src/main.noa\""));
    assert!(config.contains("output_dir = \"target\""));

    let source = fs::read_to_string(project.path.join("src/main.noa")).unwrap();
    assert!(source.contains("import Lib::print;"));
    assert!(source.contains("Hola, mundo!"));

    let run = Command::new(env!("CARGO_BIN_EXE_noa"))
        .arg("run")
        .current_dir(&project.path)
        .output()
        .expect("debe ejecutar el programa de ejemplo");
    assert!(
        run.status.success(),
        "el ejemplo generado no compiló/ejecutó: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(
        String::from_utf8_lossy(&run.stdout).contains("Hola, mundo!"),
        "salida inesperada: {}",
        String::from_utf8_lossy(&run.stdout)
    );
}

#[test]
fn new_refuses_to_overwrite_an_existing_manifest() {
    let project = TestDirectory::new();
    let manifest = project.path.join("noa.toml");
    fs::write(&manifest, "preservar = true\n").unwrap();

    let output = project.run_new();
    assert!(!output.status.success());
    assert_eq!(fs::read_to_string(manifest).unwrap(), "preservar = true\n");
    assert!(!project.path.join("src").exists());
}

#[test]
fn new_refuses_to_overwrite_an_existing_main_source() {
    let project = TestDirectory::new();
    let source = project.path.join("src/main.noa");
    fs::create_dir_all(source.parent().unwrap()).unwrap();
    fs::write(&source, "fn keep() {}\n").unwrap();

    let output = project.run_new();
    assert!(!output.status.success());
    assert_eq!(fs::read_to_string(source).unwrap(), "fn keep() {}\n");
    assert!(!project.path.join("noa.toml").exists());
}
