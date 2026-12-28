use std::process::Command;

use crate::commands::common::{self, CliError};

pub fn run(args: &[String]) -> Result<(), CliError> {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        crate::commands::print_help();
        return Ok(());
    }
    if !common::has_source_argument(args) {
        let project = common::build_project(args, true)?;
        let binary = project
            .selected_binary
            .ok_or_else(|| CliError::cli("no se generó binario"))?;
        let status = Command::new(&binary)
            .args(&project.program_args)
            .status()
            .map_err(|error| {
                CliError::io(format!("no se pudo ejecutar {}: {error}", binary.display()))
            })?;
        if !status.success() {
            return Err(CliError::cli(format!("programa terminó con {}", status)));
        }
        return Ok(());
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
        .map_err(|e| CliError::io(format!("no se pudo ejecutar {}: {}", binary.display(), e)))?;

    if !status.success() {
        return Err(CliError::cli(format!("programa terminó con {}", status)));
    }
    Ok(())
}
