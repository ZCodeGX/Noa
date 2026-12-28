use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

struct TestProject(PathBuf);

impl TestProject {
    fn new() -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("noa-env-test-{}-{id}", std::process::id()));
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
fn env_load_text_parses_quotes_comments_crlf_and_duplicate_keys() {
    let project = TestProject::new();
    let run = project.compile_and_run(
        r##"import Lib::env;
import Lib::dict;
import Lib::free;
import Lib::print;
fn main() {
    var content: string = "# comment\r\nHOST=localhost\r\nPORT=\"8080\"\r\nTOKEN=a=b # tail\r\nEMPTY=\r\nSPACE='has spaces'\r\nHOST=example.org\r\nNO_EQUALS\r\n=ignored\r\nFINAL=last";
    var table: string = env.load_text(content);
    var host: string = env.get_or(table, "HOST", "fallback");
    var port: string = env.get_or(table, "PORT", "fallback");
    var token: string = env.get_or(table, "TOKEN", "fallback");
    var empty: string = env.get_or(table, "EMPTY", "default");
    var space: string = env.get_or(table, "SPACE", "fallback");
    var missing: string = env.get_or(table, "MISSING", "fallback");
    var final_value: string = env.get_or(table, "FINAL", "fallback");
    print(host, "|", port, "|", token, "|", empty, "|", space, "|", missing,
        "|", final_value);
    free(host);
    free(port);
    free(token);
    free(empty);
    free(space);
    free(missing);
    free(final_value);
    dict.destroy(table);
}"##,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        run.stdout,
        b"example.org|8080|a=b # tail|default|has spaces|fallback|last"
    );
}

#[test]
fn env_load_file_reads_a_file_through_lib_io() {
    let project = TestProject::new();
    let env_file = project.0.join(".env");
    fs::write(&env_file, "HOST=localhost\nPORT='8081'").unwrap();
    let path = env_file.to_str().unwrap();
    let run = project.compile_and_run(&format!(
        r#"import Lib::env;
import Lib::dict;
import Lib::free;
import Lib::print;
fn main() {{
    var table: string = env.load_file("{path}");
    var host: string = env.get_or(table, "HOST", "fallback");
    var port: string = env.get_or(table, "PORT", "fallback");
    print(host, ":", port);
    free(host);
    free(port);
    dict.destroy(table);
}}"#
    ));
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(run.stdout, b"localhost:8081");
}
