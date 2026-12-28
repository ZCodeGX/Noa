use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

struct TestProject(PathBuf);

impl TestProject {
    fn new() -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("noa-url-test-{}-{id}", std::process::id()));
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
fn url_helpers_extract_decode_and_join_paths() {
    let project = TestProject::new();
    let run = project.compile_and_run(
        r#"import Lib::url;
import Lib::free;
import Lib::print;
fn main() {
    var raw: string = "/buscar?aq=wrong&q=hola%20noa&page=2&x=a%26b";
    var path: string = url.path_only(raw);
    var query: string = url.query_string(raw);
    var q: string = url.query_get(raw, "q");
    var page: string = url.query_get(raw, "page");
    var nested: string = url.query_get(raw, "x");
    var decoded: string = url.decode("%2F%3a%3F%26%3D+%252F%2B");
    var joined: string = url.join_path("/api/", "/v1");
    var joined_plain: string = url.join_path("/api", "v1");
    print(path, "|", query, "|", q, "|", page, "|", nested, "|", decoded, "|",
        joined, "|", joined_plain);
    free(path);
    free(query);
    free(q);
    free(page);
    free(nested);
    free(decoded);
    free(joined);
    free(joined_plain);
}"#,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        run.stdout,
        b"/buscar|aq=wrong&q=hola%20noa&page=2&x=a%26b|hola noa|2|a&b|/:?&= %2F+|/api/v1|/api/v1"
    );
}

#[test]
fn missing_url_query_and_empty_join_segments_return_empty_or_copy() {
    let project = TestProject::new();
    let run = project.compile_and_run(
        r#"import Lib::url;
import Lib::free;
import Lib::print;
fn main() {
    var query: string = url.query_string("/path");
    var absent: string = url.query_get("/path?a=1", "missing");
    var empty_value: string = url.query_get("/path?a=", "a");
    var empty_key: string = url.query_get("/path?=value", "");
    var path: string = url.path_only("/path");
    var joined: string = url.join_path("", "/x");
    print(query, "|", absent, "|", empty_value, "|", empty_key, "|", path, "|", joined);
    free(query);
    free(absent);
    free(empty_value);
    free(empty_key);
    free(path);
    free(joined);
}"#,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(run.stdout, b"||||/path|/x");
}
