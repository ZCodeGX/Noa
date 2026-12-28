use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

struct TestProject(PathBuf);

impl TestProject {
    fn new() -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("noa-random-test-{}-{id}", std::process::id()));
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
fn seeded_random_functions_match_python_random() {
    let project = TestProject::new();
    let run = project.compile_and_run(
        r#"import Lib::random;
import Lib::Int;
import Lib::print;
fn main() {
    seed(42);
    print(Int(random() * 9007199254740992.0), "\n");
    print(getrandbits(32), "\n");
    print(randrange(-10, 11), "\n");
    print(randint(-20, 20), "\n");
    print(Int(uniform(-4.5, 6.25) * 1000000.0), "\n");
    print(getrandbits(64), "\n");
}"#,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "5759444582531269\n107420369\n-2\n-5\n-2100484\n1890702223848595625\n"
    );
}

#[test]
fn negative_seed_and_zero_bit_draw_match_python_random() {
    let project = TestProject::new();
    let run = project.compile_and_run(
        r#"import Lib::random;
import Lib::print;
fn main() {
    seed(-42);
    print(getrandbits(0), "\n");
    print(getrandbits(64), "\n");
}"#,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "0\n2053695854357871005\n"
    );
}

#[test]
fn randint_matches_python_for_the_full_i64_range() {
    let project = TestProject::new();
    let run = project.compile_and_run(
        r#"import Lib::random;
import Lib::print;
fn main() {
    seed(42);
    print(randint(-9223372036854775807 - 1, 9223372036854775807), "\n");
}"#,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "-7169676182496904803\n"
    );
}

#[test]
fn wide_and_minimum_seeds_match_python_random() {
    let project = TestProject::new();
    let run = project.compile_and_run(
        r#"import Lib::random;
import Lib::print;
fn main() {
    seed(4294967297);
    print(getrandbits(64), "\n");
    seed(-9223372036854775807 - 1);
    print(getrandbits(64), "\n");
}"#,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "9241392844447313541\n7266025828921626888\n"
    );
}
