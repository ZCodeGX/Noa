use std::process::Command;

use crate::commands::common::{self, CliError};

pub fn run(args: &[String]) -> Result<(), CliError> {
    if args.is_empty() {
        return Err(CliError::cli(
            "uso: noac run <archivo.noa> [opciones] [-- args...]",
        ));
    }
    let opts = match common::parse_build_like_args(args, true) {
        Err(e) if e.message == "HELP" => {
            crate::commands::print_help();
            return Ok(());
        }
        other => other?,
    };
    if opts.ll_only {
        return Err(CliError::cli(
            "--ll-only no es válido con `noac run` (no hay binario que ejecutar)",
        ));
    }

    let artifacts = common::build(&opts)?;
    let binary = artifacts
        .binary
        .ok_or_else(|| CliError::cli("no se generó binario"))?;

    let status = Command::new(&binary)
        .args(&opts.program_args)
        .status()
        .map_err(|e| {
            CliError::io(format!(
                "no se pudo ejecutar {}: {}",
                binary.display(),
                e
            ))
        })?;

    if !status.success() {
        return Err(CliError::cli(format!("programa terminó con {}", status)));
    }
    Ok(())
}
