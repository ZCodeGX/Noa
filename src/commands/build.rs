use crate::commands::common::{self, CliError};

pub fn run(args: &[String]) -> Result<(), CliError> {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        crate::commands::print_help();
        return Ok(());
    }
    if !common::has_source_argument(args) {
        let project = common::build_project(args, false)?;
        for (name, artifacts) in project.binaries {
            if let Some(binary) = artifacts.binary {
                crate::errors::print_success(&format!(
                    "Binario '{}' generado: {}",
                    name,
                    binary.display()
                ));
            } else {
                crate::errors::print_success(&format!(
                    "LL de '{}' generado: {}",
                    name,
                    artifacts.ll_path.display()
                ));
            }
        }
        if let Some((archive, shared)) = project.library {
            crate::errors::print_success(&format!(
                "Biblioteca nativa generada: {} y {}",
                archive.display(),
                shared.display()
            ));
        }
        return Ok(());
    }
    let opts = match common::parse_build_like_args(args, false) {
        Err(e) if e.message == "HELP" => {
            crate::commands::print_help();
            return Ok(());
        }
        other => other?,
    };

    let artifacts = common::build(&opts)?;
    match &artifacts.binary {
        Some(binary) => {
            crate::errors::print_success(&format!("Binario generado: {}", binary.display()));
            if let Some(nc) = &artifacts.nc_path {
                println!("   NC: {}", nc.display());
            }
            println!("   LL: {}", artifacts.ll_path.display());
        }
        None => {
            crate::errors::print_success(&format!("LL generado: {}", artifacts.ll_path.display()));
            if let Some(nc) = &artifacts.nc_path {
                println!("   NC: {}", nc.display());
            }
        }
    }
    Ok(())
}
