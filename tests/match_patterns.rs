use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

struct TestProject(PathBuf);

impl TestProject {
    fn new() -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("noa-match-test-{}-{id}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn compile_and_run(&self, source: &str) -> std::process::Output {
        fs::write(self.0.join("main.noa"), source).unwrap();
        fs::write(
            self.0.join("noa.toml"),
            "[build]\ntarget_dir = \"build\"\noutput = \"build/program\"\nkeep_temps = true\n",
        )
        .unwrap();
        let build = Command::new(env!("CARGO_BIN_EXE_noa"))
            .arg("build")
            .arg(self.0.join("main.noa"))
            .arg("--config")
            .arg(self.0.join("noa.toml"))
            .output()
            .unwrap();
        assert!(
            build.status.success(),
            "{}",
            String::from_utf8_lossy(&build.stderr)
        );
        Command::new(self.0.join("build/program")).output().unwrap()
    }
}

impl Drop for TestProject {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn match_accepts_string_boolean_and_signed_numeric_patterns() {
    let project = TestProject::new();
    let run = project.compile_and_run(
        r#"import Lib::print;
fn main() {
    var method: string = "GET";
    match method {
        "POST" => print("post"),
        "GET" => print("get"),
        any => print("other")
    }
    print("|");

    var enabled: bool = true;
    match enabled {
        false => print("off"),
        true => print("on"),
        any => print("unknown")
    }
    print("|");

    var temperature: i64 = -4;
    match temperature {
        -5..-3 => print("range"),
        any => print("other")
    }
    print("|");

    var code: i64 = -2;
    match code {
        -2 => print("negative"),
        any => print("other")
    }
}"#,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(run.stdout, b"get|on|range|negative");
}
