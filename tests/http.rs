use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

struct TestProject(PathBuf);

impl TestProject {
    fn new() -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("noa-http-test-{}-{id}", std::process::id()));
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
fn parses_request_fields_and_builds_response_with_byte_length() {
    let project = TestProject::new();
    let run = project.compile_and_run(
        r#"import Lib::http;
import Lib::free;
import Lib::print;
fn main() {
    var raw: string = "POST /info?debug=1 HTTP/1.1\r\nHost: localhost\r\nX-Mode: Test\r\n\r\ná";
    var valid: bool = http.parse_request(raw);
    var method: string = http.method(raw);
    var path: string = http.path(raw);
    var host: string = http.header(raw, "hOsT");
    var body: string = http.body(raw);
    var response: string = http.response(201, "text/plain", body);
    print(valid, "|", method, "|", path, "|", host, "|", body, "|", response);
    free(method);
    free(path);
    free(host);
    free(body);
    free(response);
}"#,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "1|POST|/info|localhost|á|HTTP/1.1 201 Created\r\nContent-Type: text/plain\r\nContent-Length: 2\r\nConnection: close\r\n\r\ná"
    );
}

#[test]
fn rejects_malformed_request_lines_and_unknown_headers_are_empty() {
    let project = TestProject::new();
    let run = project.compile_and_run(
        r#"import Lib::http;
import Lib::free;
import Lib::print;
fn main() {
    var raw: string = "not an HTTP request";
    var valid: bool = http.parse_request(raw);
    var header: string = http.header(raw, "Host");
    print(valid, "|", http.status_text(404), "|", header);
    free(header);
}"#,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(run.stdout, b"0|Not Found|");
}

#[test]
fn rejects_response_header_line_injection_and_reports_error() {
    let project = TestProject::new();
    let run = project.compile_and_run(
        r#"import Lib::http;
import Lib::free;
import Lib::print;
fn main() {
    var response: string = http.response(200, "text/plain\r\nX-Evil: yes", "body");
    var error: string = http.last_error();
    print(error);
    free(response);
    free(error);
}"#,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(run.stdout, b"response: Content-Type contiene CR o LF");
}
