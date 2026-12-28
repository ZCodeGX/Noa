//! Biblioteca estándar embebida en el binario y resolución de `lib_root`.
//!
//! En desarrollo (compilado con `cargo build` desde el repo) se usa el
//! directorio `lib/` del propio repo. En un binario instalado con
//! `cargo install --path .` ese directorio no existe, así que se extrae el
//! bundle embebido (generado por `build.rs`) a un directorio de datos del
//! usuario. El orden de resolución es:
//!
//! 1. Variable de entorno `NOA_LIB` (override explícito).
//! 2. `<dir_del_ejecutable>/lib` (bundle junto al binario, portable).
//! 3. `<dir_del_ejecutable>/../share/noa/lib` (instalación con `--prefix`).
//! 4. Bundle embebido extraído a `$XDG_DATA_HOME/noa/lib`.
//! 5. `CARGO_MANIFEST_DIR/lib` (fallback para desarrollo).

use crate::errors::CliError;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

include!(concat!(env!("OUT_DIR"), "/lib_bundle.rs"));

/// Resuelve la raíz de la biblioteca estándar en tiempo de ejecución.
pub fn lib_root() -> Result<PathBuf, CliError> {
    let noa_lib = std::env::var_os("NOA_LIB").map(PathBuf::from);
    let exe_dir = exe_dir();
    let data_dir = data_dir();
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lib");
    lib_root_from(
        noa_lib.as_deref(),
        exe_dir.as_deref(),
        data_dir.as_deref(),
        &dev,
    )
}

fn lib_root_from(
    noa_lib: Option<&Path>,
    exe_dir: Option<&Path>,
    data_dir: Option<&Path>,
    dev_lib: &Path,
) -> Result<PathBuf, CliError> {
    if let Some(path) = noa_lib {
        return if has_standard_library(path) {
            Ok(path.to_path_buf())
        } else {
            Err(CliError::config(format!(
                "NOA_LIB apunta a '{}', que no contiene la biblioteca estándar",
                path.display()
            )))
        };
    }

    if let Some(exe_dir) = exe_dir {
        for candidate in [exe_dir.join("lib"), exe_dir.join("../share/noa/lib")] {
            if has_standard_library(&candidate) {
                return Ok(candidate);
            }
        }
    }

    let bundle_result = data_dir.map(extract_bundle).unwrap_or_else(|| {
        Err(CliError::io(
            "no se pudo determinar el directorio de datos del usuario (HOME/XDG_DATA_HOME)",
        ))
    });
    match bundle_result {
        Ok(root) => return Ok(root),
        Err(_) if has_standard_library(dev_lib) => return Ok(dev_lib.to_path_buf()),
        Err(error) => return Err(error),
    }
}

fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
}

/// Directorio de datos del usuario para Noa (`$XDG_DATA_HOME/noa` o
/// `~/.local/share/noa`).
fn data_dir() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg).join("noa"));
        }
    }
    std::env::var("HOME")
        .ok()
        .filter(|h| !h.is_empty())
        .map(|h| PathBuf::from(h).join(".local/share/noa"))
}

/// Extrae el bundle a un directorio identificado por su hash, sin reemplazar
/// datos que puedan estar usando otro proceso o versión del compilador.
fn extract_bundle(data: &Path) -> Result<PathBuf, CliError> {
    let lib_dir = data.join("lib");
    let target = lib_dir.join(BUNDLE_ID);
    let stamp = target.join(".bundle_id");

    if let Ok(actual) = fs::read_to_string(&stamp) {
        if actual.trim() == BUNDLE_ID && FILES.iter().all(|(rel, _)| target.join(rel).is_file()) {
            return Ok(target);
        }
    }

    fs::create_dir_all(&lib_dir)
        .map_err(|error| io_err("crear directorio de biblioteca", error))?;
    static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);
    let (staging, backup) = loop {
        let temp_id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let staging = lib_dir.join(format!(".staging.{}.{}", std::process::id(), temp_id));
        let backup = lib_dir.join(format!(".backup.{}.{}", std::process::id(), temp_id));
        if backup.exists() {
            continue;
        }
        match fs::create_dir(&staging) {
            Ok(()) => break (staging, backup),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(io_err("crear directorio temporal", error)),
        }
    };
    let _staging_guard = RemoveDirOnDrop(staging.clone());

    for (rel, bytes) in FILES {
        let path = staging.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| io_err("crear directorio de biblioteca", error))?;
        }
        fs::write(path, bytes).map_err(|error| io_err("escribir archivo de biblioteca", error))?;
    }
    fs::write(staging.join(".bundle_id"), format!("{}\n", BUNDLE_ID))
        .map_err(|error| io_err("escribir identificador del bundle", error))?;

    if target.exists() {
        if let Err(error) = fs::rename(&target, &backup) {
            if bundle_is_current(&target) {
                return Ok(target);
            }
            return Err(io_err("renombrar la biblioteca anterior", error));
        }
    }
    if let Err(error) = fs::rename(&staging, &target) {
        if bundle_is_current(&target) {
            if backup.exists() {
                fs::remove_dir_all(&backup)
                    .map_err(|cleanup| io_err("limpiar biblioteca anterior", cleanup))?;
            }
            return Ok(target);
        }
        if backup.exists() && !target.exists() {
            fs::rename(&backup, &target)
                .map_err(|restore| io_err("restaurar biblioteca anterior", restore))?;
        }
        return Err(io_err("instalar biblioteca estándar", error));
    }
    if backup.exists() {
        fs::remove_dir_all(&backup)
            .map_err(|error| io_err("limpiar biblioteca anterior", error))?;
    }

    Ok(target)
}

struct RemoveDirOnDrop(PathBuf);

impl Drop for RemoveDirOnDrop {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn bundle_is_current(root: &Path) -> bool {
    fs::read_to_string(root.join(".bundle_id"))
        .map(|actual| actual.trim() == BUNDLE_ID)
        .unwrap_or(false)
        && FILES.iter().all(|(rel, _)| root.join(rel).is_file())
}

fn has_standard_library(path: &Path) -> bool {
    path.join("print.noa").is_file()
}

fn io_err(action: &str, error: std::io::Error) -> CliError {
    CliError::io(format!("{action}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_contains_standard_library() {
        assert!(!FILES.is_empty(), "el bundle no contiene archivos");
        assert!(FILES.iter().any(|(p, _)| *p == "print.noa"));
        assert!(FILES.iter().any(|(p, _)| p.starts_with("sys/")));
        assert!(FILES.iter().any(|(p, _)| *p == "ncgame/driver/_ncgame.c"));
        assert!(!BUNDLE_ID.is_empty());
    }

    #[test]
    fn extract_bundle_writes_files_and_stamp() {
        let tmp = std::env::temp_dir().join(format!("noa_bundle_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let root = extract_bundle(&tmp).unwrap();

        assert!(root.join("print.noa").is_file());
        assert!(root.join(".bundle_id").is_file());
        let id = fs::read_to_string(root.join(".bundle_id")).unwrap();
        assert_eq!(id.trim(), BUNDLE_ID);
        assert_eq!(extract_bundle(&tmp).unwrap(), root);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn resolver_prefers_embedded_bundle_to_development_tree() {
        let tmp = std::env::temp_dir().join(format!("noa_bundle_resolve_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let data = tmp.join("data");
        let dev = tmp.join("checkout/lib");
        fs::create_dir_all(&dev).unwrap();
        fs::write(dev.join("print.noa"), "development").unwrap();

        let root = lib_root_from(None, None, Some(&data), &dev).unwrap();
        assert_eq!(root, data.join("lib").join(BUNDLE_ID));
        assert!(root.join("sys").is_dir());
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn resolver_uses_explicit_noa_lib_override() {
        let tmp = std::env::temp_dir().join(format!("noa_lib_override_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        fs::write(tmp.join("print.noa"), "").unwrap();

        let root = lib_root_from(Some(&tmp), None, None, Path::new("missing")).unwrap();
        assert_eq!(root, tmp);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn resolver_rejects_invalid_noa_lib_override() {
        let error = lib_root_from(
            Some(Path::new("missing-noa-lib")),
            None,
            None,
            Path::new("missing"),
        )
        .unwrap_err();
        assert!(error.message.contains("NOA_LIB"));
    }

    #[test]
    fn resolver_checks_executable_relative_library_first() {
        let tmp = std::env::temp_dir().join(format!("noa_exe_lib_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let local = tmp.join("bin/lib");
        let share = tmp.join("share/noa/lib");
        fs::create_dir_all(&local).unwrap();
        fs::create_dir_all(&share).unwrap();
        fs::write(local.join("print.noa"), "").unwrap();
        fs::write(share.join("print.noa"), "").unwrap();

        let root = lib_root_from(None, Some(&tmp.join("bin")), None, Path::new("missing")).unwrap();
        assert_eq!(root, local);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn resolver_falls_back_to_development_library_if_bundle_unavailable() {
        let tmp = std::env::temp_dir().join(format!("noa_dev_lib_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let parent = tmp.join("data");
        let data = parent.join("bundle");
        let dev = tmp.join("checkout/lib");
        fs::create_dir_all(&dev).unwrap();
        fs::write(dev.join("print.noa"), "").unwrap();
        fs::create_dir_all(&tmp).unwrap();
        fs::write(&parent, "").unwrap();

        let root = lib_root_from(None, None, Some(&data), &dev).unwrap();
        assert_eq!(root, dev);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn stale_bundle_stamp_is_replaced() {
        let tmp = std::env::temp_dir().join(format!("noa_bundle_stale_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let root = extract_bundle(&tmp).unwrap();
        fs::write(root.join(".bundle_id"), "stale").unwrap();
        let refreshed = extract_bundle(&tmp).unwrap();
        assert_eq!(refreshed, root);
        assert_eq!(
            fs::read_to_string(root.join(".bundle_id")).unwrap().trim(),
            BUNDLE_ID
        );
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn missing_file_in_bundle_is_restored() {
        let tmp = std::env::temp_dir().join(format!("noa_bundle_missing_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let root = extract_bundle(&tmp).unwrap();
        fs::remove_file(root.join("sys/_sys.c")).unwrap();

        let refreshed = extract_bundle(&tmp).unwrap();
        assert!(refreshed.join("sys/_sys.c").is_file());
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn concurrent_extractions_share_one_valid_bundle() {
        let tmp =
            std::env::temp_dir().join(format!("noa_bundle_concurrent_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let threads: Vec<_> = (0..4)
            .map(|_| {
                let data = tmp.clone();
                std::thread::spawn(move || extract_bundle(&data).unwrap())
            })
            .collect();

        let roots: Vec<_> = threads
            .into_iter()
            .map(|thread| thread.join().unwrap())
            .collect();
        assert!(roots.iter().all(|root| root == &roots[0]));
        assert!(roots[0].join("sys/_sys.c").is_file());
        let _ = fs::remove_dir_all(&tmp);
    }
}
