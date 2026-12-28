use crate::commands::common::CliError;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

const PROJECT_CONFIG: &str = r#"[build]
output_dir = "target"
opt = 2
nc_opt = 1

[package]
name = "hola"
version = "0.1.0"

[[bin]]
name = "hola"
path = "src/main.noa"
"#;

const MAIN_SOURCE: &str = r#"import Lib::print;

fn main() {
    print("Hola, mundo!\n");
}
"#;

pub fn run(args: &[String]) -> Result<(), CliError> {
    if !args.is_empty() {
        return Err(CliError::cli("uso: noa new"));
    }

    let root = std::env::current_dir()
        .map_err(|error| CliError::io(format!("no se pudo leer la carpeta actual: {error}")))?;
    create_project(&root)?;
    println!("Proyecto Noa creado en {}", root.display());
    println!("Ejecuta `noa run` para probarlo.");
    Ok(())
}

fn create_project(root: &Path) -> Result<(), CliError> {
    let config = root.join("noa.toml");
    let source_dir = root.join("src");
    let main_source = source_dir.join("main.noa");

    if path_exists(&config)? {
        return Err(CliError::config(format!(
            "ya existe '{}'; no se sobrescribió",
            config.display()
        )));
    }

    let source_dir_exists = match fs::symlink_metadata(&source_dir) {
        Ok(metadata) if metadata.file_type().is_dir() => true,
        Ok(_) => {
            return Err(CliError::config(format!(
                "'{}' ya existe y no es una carpeta",
                source_dir.display()
            )))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => {
            return Err(CliError::io(format!(
                "no se pudo inspeccionar '{}': {error}",
                source_dir.display()
            )))
        }
    };

    if path_exists(&main_source)? {
        return Err(CliError::config(format!(
            "ya existe '{}'; no se sobrescribió",
            main_source.display()
        )));
    }

    let created_source_dir = if source_dir_exists {
        false
    } else {
        fs::create_dir(&source_dir).map_err(|error| {
            CliError::io(format!(
                "no se pudo crear '{}': {error}",
                source_dir.display()
            ))
        })?;
        true
    };

    if let Err(error) = write_new_file(&main_source, MAIN_SOURCE) {
        return Err(cleanup_source_dir(created_source_dir, &source_dir, error));
    }

    if let Err(error) = write_new_file(&config, PROJECT_CONFIG) {
        let error = cleanup_new_source(&main_source, error);
        return Err(cleanup_source_dir(created_source_dir, &source_dir, error));
    }

    Ok(())
}

fn path_exists(path: &Path) -> Result<bool, CliError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(CliError::io(format!(
            "no se pudo inspeccionar '{}': {error}",
            path.display()
        ))),
    }
}

fn write_new_file(path: &Path, contents: &str) -> Result<(), CliError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                CliError::config(format!(
                    "ya existe '{}'; no se sobrescribió",
                    path.display()
                ))
            } else {
                CliError::io(format!("no se pudo crear '{}': {error}", path.display()))
            }
        })?;

    if let Err(error) = file.write_all(contents.as_bytes()) {
        drop(file);
        let cleanup = fs::remove_file(path).err();
        let message = match cleanup {
            Some(cleanup_error) => format!(
                "no se pudo escribir '{}': {error}; tampoco se pudo retirar el archivo parcial: {cleanup_error}",
                path.display()
            ),
            None => format!("no se pudo escribir '{}': {error}", path.display()),
        };
        return Err(CliError::io(message));
    }

    Ok(())
}

fn cleanup_new_source(path: &Path, error: CliError) -> CliError {
    match fs::remove_file(path) {
        Ok(()) => error,
        Err(cleanup_error) if cleanup_error.kind() == std::io::ErrorKind::NotFound => error,
        Err(cleanup_error) => CliError::io(format!(
            "{error}; tampoco se pudo retirar '{}': {cleanup_error}",
            path.display()
        )),
    }
}

fn cleanup_source_dir(created: bool, path: &Path, error: CliError) -> CliError {
    if !created {
        return error;
    }

    match fs::remove_dir(path) {
        Ok(()) => error,
        Err(cleanup_error)
            if cleanup_error.kind() == std::io::ErrorKind::NotFound
                || cleanup_error.kind() == std::io::ErrorKind::DirectoryNotEmpty =>
        {
            error
        }
        Err(cleanup_error) => CliError::io(format!(
            "{error}; tampoco se pudo retirar la carpeta '{}': {cleanup_error}",
            path.display()
        )),
    }
}
