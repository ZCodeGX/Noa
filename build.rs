//! Embebe la biblioteca estándar (`lib/`) en el binario.
//!
//! Genera `$OUT_DIR/lib_bundle.rs` con un array `FILES: &[(&str, &[u8])]`
//! (ruta relativa a `lib/` + contenido vía `include_bytes!`) y un
//! `BUNDLE_ID` (hash FNV-1a de rutas y contenidos) para saber en tiempo de
//! ejecución si hay que re-extraer el bundle. Ver `src/bundle.rs`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = generate_bundle() {
        panic!("no se pudo embeber lib/: {error}");
    }
}

fn generate_bundle() -> io::Result<()> {
    let manifest_dir = PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR")
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "falta CARGO_MANIFEST_DIR"))?,
    );
    let lib_dir = manifest_dir.join("lib");
    let out_dir = PathBuf::from(
        std::env::var_os("OUT_DIR")
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "falta OUT_DIR"))?,
    );
    if !lib_dir.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("no existe {}", lib_dir.display()),
        ));
    }

    let mut files = Vec::new();
    collect_files(&lib_dir, &lib_dir, &mut files)?;
    files.sort();
    if files.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "lib/ no contiene archivos para embeber",
        ));
    }

    let mut bundle_id: u64 = 0xcbf2_9ce4_8422_2325; // FNV-1a offset basis
    let mut code = String::from(
        "// Generado por build.rs — no editar.\n// Biblioteca estándar embebida (rutas relativas a `lib/`).\n\npub static FILES: &[(&str, &[u8])] = &[\n",
    );
    for rel in &files {
        let abs = lib_dir.join(rel);
        let bytes = fs::read(&abs)?;
        let rel = rel
            .to_str()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "ruta de lib/ no UTF-8"))?;
        let rel = rel.replace('\\', "/");
        let abs = abs.to_str().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "ruta absoluta de lib/ no UTF-8")
        })?;
        bundle_id = fnv1a(bundle_id, rel.as_bytes());
        bundle_id = fnv1a(bundle_id, &[0]);
        bundle_id = fnv1a(bundle_id, &bytes);
        bundle_id = fnv1a(bundle_id, &[0xff]);
        code.push_str(&format!("    ({:?}, include_bytes!({:?})),\n", rel, abs));
    }
    code.push_str("];\n\n");
    code.push_str(&format!(
        "pub static BUNDLE_ID: &str = \"{:016x}\";\n",
        bundle_id
    ));

    fs::write(out_dir.join("lib_bundle.rs"), code)?;
    println!("cargo:rerun-if-changed=lib");
    Ok(())
}

fn collect_files(dir: &Path, root: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "no se admiten enlaces simbólicos en lib/: {}",
                    path.display()
                ),
            ));
        }
        if file_type.is_dir() {
            collect_files(&path, root, out)?;
        } else if file_type.is_file() {
            out.push(
                path.strip_prefix(root)
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?
                    .to_path_buf(),
            );
        }
    }
    Ok(())
}

fn fnv1a(mut hash: u64, data: &[u8]) -> u64 {
    for &b in data {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
