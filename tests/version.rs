use std::process::Command;

#[test]
fn version_flags_print_the_language_version() {
    let expected = format!("noa {}\n", env!("CARGO_PKG_VERSION"));
    for flag in ["--version", "-v"] {
        let output = Command::new(env!("CARGO_BIN_EXE_noa"))
            .arg(flag)
            .output()
            .expect("debe ejecutar el compilador");

        assert!(output.status.success(), "falló {flag}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
        assert!(output.stderr.is_empty(), "stderr inesperado para {flag}");
    }
}
