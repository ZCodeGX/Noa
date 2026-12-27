use crate::commands::common::{self, CliError};

pub fn run(args: &[String]) -> Result<(), CliError> {
    if args.is_empty() {
        return Err(CliError::cli("uso: noac build <archivo.noa> [opciones]"));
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
            crate::errors::print_success(&format!(
                "LL generado: {}",
                artifacts.ll_path.display()
            ));
            if let Some(nc) = &artifacts.nc_path {
                println!("   NC: {}", nc.display());
            }
        }
    }
    Ok(())
}
