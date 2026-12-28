use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

struct TestProject(PathBuf);

impl TestProject {
    fn new() -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("noa-net-test-{}-{id}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn compile(&self, source: &str) -> PathBuf {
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
        self.0.join("build/program")
    }
}

impl Drop for TestProject {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn server_listens_accepts_reads_writes_and_closes() {
    let reservation = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = reservation.local_addr().unwrap().port();
    drop(reservation);

    let project = TestProject::new();
    let binary = project.compile(&format!(
        r#"import Lib::net;
import Lib::free;
fn main() {{
    var server: i64 = net.listen({port});
    if server < 0 {{
        return;
    }}
    var client: i64 = net.accept(server);
    if client >= 0 {{
        var request: string = net.read(client, 1);
        net.write(client, request);
        free(request);
        net.close(client);
    }}
    net.close(server);
}}"#
    ));
    let mut child = Command::new(binary)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    let mut stream = None;
    while std::time::Instant::now() < deadline {
        if let Some(status) = child.try_wait().unwrap() {
            let mut stderr = String::new();
            child
                .stderr
                .take()
                .unwrap()
                .read_to_string(&mut stderr)
                .unwrap();
            panic!("el servidor terminó antes de aceptar: {status}; {stderr}");
        }
        if let Ok(connected) = TcpStream::connect(("127.0.0.1", port)) {
            stream = Some(connected);
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }

    let Some(mut stream) = stream else {
        child.kill().unwrap();
        let _ = child.wait();
        panic!("el servidor Noa no abrió el puerto local");
    };
    stream.write_all(b"x").unwrap();
    let mut response = [0];
    stream.read_exact(&mut response).unwrap();
    assert_eq!(&response, b"x");
    drop(stream);

    let status = child.wait().unwrap();
    assert!(status.success(), "servidor Noa terminó con {status}");
}

#[test]
fn client_connects_reads_and_reports_invalid_ports() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    listener.set_nonblocking(true).unwrap();
    let project = TestProject::new();
    let binary = project.compile(&format!(
        r#"import Lib::net;
import Lib::free;
import Lib::print;
fn main() {{
    var fd: i64 = net.connect("127.0.0.1", {port});
    if fd >= 0 {{
        net.write(fd, "x");
        var response: string = net.read(fd, 1);
        print(response);
        free(response);
        net.close(fd);
    }}
}}"#
    ));
    let server = thread::spawn(move || {
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        let (mut stream, _) = loop {
            match listener.accept() {
                Ok(connection) => break connection,
                Err(error)
                    if error.kind() == std::io::ErrorKind::WouldBlock
                        && std::time::Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(10));
                }
                Err(error) => panic!("Noa no conectó al servidor de prueba: {error}"),
            }
        };
        let mut request = [0];
        stream.read_exact(&mut request).unwrap();
        assert_eq!(&request, b"x");
        stream.write_all(b"y").unwrap();
    });

    let run = Command::new(binary).output().unwrap();
    server.join().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(run.stdout, b"y");

    let error_project = TestProject::new();
    let error_binary = error_project.compile(
        r#"import Lib::net;
import Lib::free;
import Lib::print;
fn main() {
    var fd: i64 = net.listen(0);
    print(fd, ":");
    var error: string = net.last_error();
    print(error);
    free(error);
}"#,
    );
    let error_run = Command::new(error_binary).output().unwrap();
    assert!(error_run.status.success());
    let output = String::from_utf8_lossy(&error_run.stdout);
    assert!(output.starts_with("-1:listen: "), "{output}");
}
