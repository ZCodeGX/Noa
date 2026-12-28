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
            std::env::temp_dir().join(format!("noa-crypto-test-{}-{id}", std::process::id()));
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
fn crypto_hash_hmac_and_signature_match_standard_vectors() {
    let project = TestProject::new();
    let run = project.compile_and_run(
        r#"import Lib::crypto;
import Lib::free;
import Lib::len;
import Lib::print;
fn main() {
    var digest: string = crypto.sha256_hex("abc");
    var mac: string = crypto.hmac_sha256_hex("key", "The quick brown fox jumps over the lazy dog");
    var encoded: string = crypto.hex_encode("Noa");
    var random: string = crypto.random_hex(16);
    print(digest, "|", mac, "|", crypto.verify_sig("key",
        "The quick brown fox jumps over the lazy dog", mac), "|",
        crypto.ct_eq("same", "same"), "|", crypto.ct_eq("same", "sane"), "|",
        encoded, "|", len(random));
    free(digest);
    free(mac);
    free(encoded);
    free(random);
}"#,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        run.stdout,
        b"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad|f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8|1|1|0|4e6f61|32"
    );
}

#[test]
fn aes_gcm_authenticates_inputs_and_reports_failures() {
    let project = TestProject::new();
    let run = project.compile_and_run(
        r#"import Lib::crypto;
import Lib::free;
import Lib::len;
import Lib::print;
fn main() {
    var key: string = "0000000000000000000000000000000000000000000000000000000000000000";
    var blob: string = crypto.aes256_gcm_encrypt(key, "mensaje secreto", "cabecera");
    var plain: string = crypto.aes256_gcm_decrypt(key, blob, "cabecera");
    var rejected: string = crypto.aes256_gcm_decrypt(key, blob, "otra cabecera");
    var error: string = crypto.last_error();
    var bad_key_result: string = crypto.aes256_gcm_encrypt("invalid", "x", "");
    var bad_key_error: string = crypto.last_error();
    var empty_blob: string = crypto.aes256_gcm_encrypt(key, "", "");
    var empty_plain: string = crypto.aes256_gcm_decrypt(key, empty_blob, "");
    var empty_error: string = crypto.last_error();
    print(len(blob), "|", plain, "|", rejected, "|", len(error) > 0, "|",
        bad_key_result, "|", len(bad_key_error) > 0, "|", len(empty_blob), "|",
        empty_plain == "", "|", empty_error == "");
    free(blob);
    free(plain);
    free(rejected);
    free(error);
    free(bad_key_result);
    free(bad_key_error);
    free(empty_blob);
    free(empty_plain);
    free(empty_error);
}"#,
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(run.stdout, b"86|mensaje secreto||1||1|56|1|1");
}
