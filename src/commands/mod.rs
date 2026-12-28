pub mod build;
pub mod common;
pub mod new;
pub mod run;

use common::CliError;

pub fn dispatch(args: &[String]) -> Result<(), CliError> {
    if args.is_empty() {
        print_help();
        return Ok(());
    }

    match args[0].as_str() {
        "build" => build::run(&args[1..]),
        "new" => new::run(&args[1..]),
        "run" => run::run(&args[1..]),
        "--version" | "-v" => {
            print_version();
            Ok(())
        }
        "nc" => {
            let rest = &args[1..];
            if let Some(path) = rest.iter().find(|argument| !argument.starts_with('-')) {
                if path.ends_with(".noa") {
                    return Err(CliError::cli(
                        "el subcomando `nc` espera un archivo .nc; para .noa usa `noac build`",
                    ));
                }
            }
            build::run(rest)
        }
        "help" | "-h" | "--help" => {
            print_help();
            Ok(())
        }
        // Permite: noac archivo.noa -o prog -O2  /  noac archivo.nc -o prog
        _ if args[0].ends_with(".noa")
            || args[0].ends_with(".nc")
            || std::path::Path::new(&args[0]).exists() =>
        {
            build::run(args)
        }
        _ => Err(CliError::cli(format!(
            "comando desconocido '{}'. Usa `noac help`.",
            args[0]
        ))),
    }
}

pub fn dispatch_cli(args: &[String]) -> Result<(), CliError> {
    if args.first().is_some_and(|argument| {
        argument.starts_with('-')
            && argument != "-h"
            && argument != "--help"
            && argument != "-v"
            && argument != "--version"
    }) {
        let mut build_args = vec!["build".to_string()];
        build_args.extend(args.iter().cloned());
        return dispatch(&build_args);
    }
    dispatch(args)
}

pub fn run_cli() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(error) = dispatch_cli(&args) {
        eprintln!("{}", error);
        std::process::exit(1);
    }
}

fn print_version() {
    println!("noa {}", env!("CARGO_PKG_VERSION"));
}

pub fn print_help() {
    println!("noac - CLI de noa (noa también está disponible como alias)");
    println!();
    println!("Uso:");
    println!("  noac build [archivo.noa|archivo.nc] [opciones]");
    println!("  noac new                       Crea noa.toml y src/main.noa en la carpeta actual");
    println!("  noac --version, -v             Muestra la versión de Noa");
    println!("  noac run [archivo.noa] [--bin nombre] [opciones] [-- args...]");
    println!("  noac nc <archivo.nc> [opciones]  Compila NC directo (atajo: noac archivo.nc)");
    println!("  noac <archivo.noa> [opciones]   (atajo de build)");
    println!("  noac build / run                Usa noa.toml desde la carpeta actual");
    println!("  noac build                      Compila todos los [[bin]] y [lib]");
    println!("  noac run --bin <nombre>         Elige bin cuando hay varios");
    println!("  cargo install --path .          Instala noa y noac desde el repositorio");
    println!();
    println!("Opciones:");
    println!("  -o <ruta>                Ruta del binario (default: <target_dir>/<nombre>)");
    println!("  -O0|-O1|-O2|-O3          Nivel optimización LLVM/clang");
    println!("  --nc-O0..--nc-O3         Nivel optimización del .nc");
    println!("  --emit-nc <ruta>         Guarda el .nc");
    println!("  --emit-ll <ruta>         Guarda el .ll");
    println!("  --ll-only                Solo escribe el .ll; no enlaza con clang");
    println!("  --no-verify              Omite verificación matemática");
    println!("  --no-naodo               Omite verificación noaDO");
    println!("  --no-sema                Omite análisis semántico");
    println!("  --no-nc                  No genera .nc");
    println!("  --no-verify-nc           Omite verificación de .nc (placeholder)");
    println!("  --force                  Compila aunque fallen verificaciones");
    println!("  --keep-temps             Conserva .nc/.ll intermedios");
    println!("  --config <ruta>          Ruta a noa.toml (autodetectado junto al proyecto)");
    println!("  --bin <nombre>           Binario del manifiesto para compilar o ejecutar");
    println!("  noa.toml [build].target_dir/output_dir: carpeta de compilación (default: target/)");
    println!("  noa.toml [[bin]] output: ruta opcional del ejecutable");
    println!("  noa.toml [build].ll_only: true = solo generar el .ll (igual que --ll-only)");
    println!("  -h, --help               Muestra ayuda");
    println!("  --version, -v            Muestra la versión del lenguaje");
}
