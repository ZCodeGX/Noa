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
            std::env::temp_dir().join(format!("noa-ncgame-test-{}-{id}", std::process::id()));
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
        Command::new(self.0.join("build/program"))
            .current_dir(&self.0)
            .env("SDL_VIDEODRIVER", "dummy")
            .output()
            .unwrap()
    }
}

impl Drop for TestProject {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn nested_api_initializes_renders_ticks_and_closes_with_dummy_video() {
    let project = TestProject::new();
    fs::write(
        project.0.join("pixel.bmp"),
        [
            0x42, 0x4d, 0x3a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x36, 0x00, 0x00, 0x00,
            0x28, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x00,
            0x18, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0xff, 0x00, 0x00, 0x00,
        ],
    )
    .unwrap();
    let run = project.compile_and_run(
        r#"import Lib::ncgame;
import Lib::print;
fn main() {
    var started: i64 = ncgame.display.init("test", 64, 64);
    if started == 0 {
        print("init-error:", ncgame.display.last_error());
        return;
    }
    ncgame.display.clear(10, 20, 30);
    ncgame.draw.rect(1, 2, 8, 9, 255, 0, 0, true);
    ncgame.draw.line(0, 0, 10, 10, 0, 255, 0);
    ncgame.draw.border(16, 16, 8, 8, 0, 0, 255);
    ncgame.display.flip();
    var texture: i64 = ncgame.surface.load("pixel.bmp");
    var texture_valid: bool = texture > 0;
    ncgame.surface.blit(texture, 4, 4, 8, 8);
    ncgame.surface.blit_clip(texture, 0, 0, 1, 1, 12, 12, 8, 8);
    ncgame.surface.free(texture);
    var clock: i64 = ncgame.time.clock_new();
    var delta: float = ncgame.time.clock_tick(clock, 120);
    ncgame.event.poll();
    print(started, "|", ncgame.key.K_UP, "|", texture_valid, "|", delta > 0.0, "|", ncgame.event.quit_requested());
    ncgame.display.quit();
}"#,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(run.stdout, b"1|82|1|1|0");
}
