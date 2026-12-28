use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::lexer::Lexer;
use crate::llvm::LLVMGenerator;
use crate::naodo::NaodoChecker;
use crate::nc::{parse_nc_text, NCLowerer};
use crate::parser::ast::{
    ConstantDecl, Declaration, Expression, FunctionDecl, ImportStmt, Literal, ModuleItem, Pattern,
    Program, Statement, Type,
};
use crate::parser::Parser;
use crate::semantic::SemanticAnalyzer;
use crate::verifier::MathVerifier;

#[allow(unused_imports)] // ErrorKind es parte de la API pública del módulo
pub use crate::errors::{print_force, print_warning, CliError, ErrorKind, Location};

#[derive(Debug, Clone)]
pub struct BuildOptions {
    pub input: PathBuf,
    pub output: Option<PathBuf>,
    pub target_dir: PathBuf,
    pub opt: u8,    // LLVM/clang opt
    pub nc_opt: u8, // optimización de .nc
    pub emit_nc: Option<PathBuf>,
    pub emit_ll: Option<PathBuf>,
    pub no_verify: bool,
    pub no_naodo: bool,
    pub no_sema: bool,
    pub no_nc: bool,
    pub no_verify_nc: bool,
    pub force: bool,
    pub keep_temps: bool,
    pub ll_only: bool,
    pub native_library: bool,
    pub link: Vec<PathBuf>,
    pub link_lib: Vec<String>,
    pub link_search: Vec<PathBuf>,
    pub external_libraries: Vec<ExternalLibrary>,
    pub program_args: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ExternalLibrary {
    pub name: String,
    pub version: String,
    pub link: String,
    pub search: Option<PathBuf>,
}

#[derive(Debug, Clone, Default)]
struct BuildConfig {
    opt: Option<u8>,
    nc_opt: Option<u8>,
    target_dir: Option<PathBuf>,
    output: Option<PathBuf>,
    emit_nc: Option<PathBuf>,
    emit_ll: Option<PathBuf>,
    no_verify: Option<bool>,
    no_naodo: Option<bool>,
    no_sema: Option<bool>,
    no_nc: Option<bool>,
    no_verify_nc: Option<bool>,
    keep_temps: Option<bool>,
    ll_only: Option<bool>,
    external_libraries: Vec<ExternalLibrary>,
}

#[derive(Debug, Clone, Default)]
struct FileConfig {
    package_name: Option<String>,
    package_version: Option<String>,
    build: BuildConfig,
    bins: Vec<BinaryTarget>,
    library: Option<LibraryTarget>,
}

#[derive(Debug, Clone)]
struct BinaryTarget {
    name: String,
    path: PathBuf,
    build: BuildConfig,
}

#[derive(Debug, Clone)]
struct LibraryTarget {
    name: String,
    path: PathBuf,
    output: Option<PathBuf>,
    build: BuildConfig,
}

#[derive(Default)]
struct DependencyBuilder {
    section_name: String,
    line: usize,
    name: Option<String>,
    version: Option<String>,
    link: Option<String>,
    search: Option<PathBuf>,
}

#[derive(Default)]
struct BinaryBuilder {
    line: usize,
    name: Option<String>,
    path: Option<PathBuf>,
    build: BuildConfig,
}

#[derive(Default)]
struct LibraryBuilder {
    line: usize,
    name: Option<String>,
    path: Option<PathBuf>,
    output: Option<PathBuf>,
    build: BuildConfig,
}

pub struct BuildArtifacts {
    pub binary: Option<PathBuf>,
    pub nc_path: Option<PathBuf>,
    pub ll_path: PathBuf,
    link_sources: Vec<PathBuf>,
    link_libraries: Vec<String>,
}

pub struct ProjectArtifacts {
    pub binaries: Vec<(String, BuildArtifacts)>,
    pub selected_binary: Option<PathBuf>,
    pub program_args: Vec<String>,
    pub library: Option<(PathBuf, PathBuf)>,
}

pub fn parse_build_like_args(
    args: &[String],
    allow_program_args: bool,
) -> Result<BuildOptions, CliError> {
    parse_build_like_args_for_target(args, allow_program_args, None)
}

fn parse_build_like_args_for_target(
    args: &[String],
    allow_program_args: bool,
    target: Option<&BuildConfig>,
) -> Result<BuildOptions, CliError> {
    let mut input: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut opt: Option<u8> = None;
    let mut nc_opt: Option<u8> = None;
    let mut emit_nc: Option<PathBuf> = None;
    let mut emit_ll: Option<PathBuf> = None;
    let mut no_verify = false;
    let mut no_naodo = false;
    let mut no_sema = false;
    let mut no_nc = false;
    let mut no_verify_nc = false;
    let mut force = false;
    let mut keep_temps = false;
    let mut ll_only = false;
    let mut config: Option<PathBuf> = None;
    let mut link: Vec<PathBuf> = Vec::new();
    let mut link_lib: Vec<String> = Vec::new();
    let mut link_search: Vec<PathBuf> = Vec::new();
    let mut program_args: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "-h" | "--help" => {
                return Err(CliError::cli("HELP"));
            }
            "-o" => {
                i += 1;
                output = Some(PathBuf::from(
                    args.get(i)
                        .ok_or_else(|| CliError::config("faltó valor para -o"))?,
                ));
            }
            "-O0" => opt = Some(0),
            "-O1" => opt = Some(1),
            "-O2" => opt = Some(2),
            "-O3" => opt = Some(3),
            "--nc-O0" => nc_opt = Some(0),
            "--nc-O1" => nc_opt = Some(1),
            "--nc-O2" => nc_opt = Some(2),
            "--nc-O3" => nc_opt = Some(3),
            "--emit-nc" => {
                i += 1;
                emit_nc =
                    Some(PathBuf::from(args.get(i).ok_or_else(|| {
                        CliError::config("faltó valor para --emit-nc")
                    })?));
            }
            "--emit-ll" => {
                i += 1;
                emit_ll =
                    Some(PathBuf::from(args.get(i).ok_or_else(|| {
                        CliError::config("faltó valor para --emit-ll")
                    })?));
            }
            "--no-verify" => no_verify = true,
            "--no-naodo" => no_naodo = true,
            "--no-sema" => no_sema = true,
            "--no-nc" => no_nc = true,
            "--no-verify-nc" => no_verify_nc = true,
            "--force" => force = true,
            "--keep-temps" => keep_temps = true,
            "--ll-only" => ll_only = true,
            "--config" => {
                i += 1;
                config =
                    Some(PathBuf::from(args.get(i).ok_or_else(|| {
                        CliError::config("faltó valor para --config")
                    })?));
            }
            "--link" => {
                i += 1;
                link.push(PathBuf::from(
                    args.get(i)
                        .ok_or_else(|| CliError::config("faltó valor para --link"))?,
                ));
            }
            "--link-lib" | "-l" => {
                i += 1;
                link_lib.push(
                    args.get(i)
                        .ok_or_else(|| CliError::config("faltó valor para --link-lib/-l"))?
                        .clone(),
                );
            }
            "--link-search" | "-L" => {
                i += 1;
                link_search
                    .push(PathBuf::from(args.get(i).ok_or_else(|| {
                        CliError::config("faltó valor para --link-search/-L")
                    })?));
            }
            "--" => {
                if allow_program_args {
                    program_args.extend(args.iter().skip(i + 1).cloned());
                    break;
                } else {
                    return Err(CliError::cli("`--` solo es válido en `noac run`"));
                }
            }
            _ if arg.starts_with('-') => {
                return Err(CliError::config(format!("opción desconocida: {}", arg)));
            }
            _ => {
                if input.is_none() {
                    input = Some(PathBuf::from(arg));
                } else if allow_program_args {
                    // argumentos posicionales extra se pasan al programa
                    program_args.extend(args.iter().skip(i).cloned());
                    break;
                } else {
                    return Err(CliError::cli(format!("argumento inesperado: {}", arg)));
                }
            }
        }
        i += 1;
    }

    let input = input.ok_or_else(|| CliError::cli("falta archivo de entrada .noa"))?;
    let config_path = config
        .or_else(|| find_project_config(&input))
        .unwrap_or_else(|| PathBuf::from("noa.toml"));
    let cfg = load_config(&config_path)?;
    let config_dir = config_path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let resolve_config_path = |path: PathBuf| {
        if path.is_absolute() {
            path
        } else {
            config_dir.join(path)
        }
    };
    for dependency in &cfg.build.external_libraries {
        link_lib.push(dependency.link.clone());
        if let Some(search) = &dependency.search {
            link_search.push(resolve_config_path(search.clone()));
        }
    }

    Ok(BuildOptions {
        input,
        output: output.or_else(|| {
            target
                .and_then(|target| target.output.clone())
                .or_else(|| cfg.build.output.clone())
                .map(&resolve_config_path)
        }),
        target_dir: resolve_config_path(
            target
                .and_then(|target| target.target_dir.clone())
                .or(cfg.build.target_dir)
                .unwrap_or_else(|| PathBuf::from("target")),
        ),
        opt: opt
            .or_else(|| target.and_then(|target| target.opt))
            .or(cfg.build.opt)
            .unwrap_or(0),
        nc_opt: nc_opt
            .or_else(|| target.and_then(|target| target.nc_opt))
            .or(cfg.build.nc_opt)
            .unwrap_or(
                opt.or_else(|| target.and_then(|target| target.opt))
                    .or(cfg.build.opt)
                    .unwrap_or(0),
            ),
        emit_nc: emit_nc
            .or_else(|| target.and_then(|target| target.emit_nc.clone()))
            .or(cfg.build.emit_nc),
        emit_ll: emit_ll
            .or_else(|| target.and_then(|target| target.emit_ll.clone()))
            .or(cfg.build.emit_ll),
        no_verify: no_verify
            || target
                .and_then(|target| target.no_verify)
                .or(cfg.build.no_verify)
                .unwrap_or(false),
        no_naodo: no_naodo
            || target
                .and_then(|target| target.no_naodo)
                .or(cfg.build.no_naodo)
                .unwrap_or(false),
        no_sema: no_sema
            || target
                .and_then(|target| target.no_sema)
                .or(cfg.build.no_sema)
                .unwrap_or(false),
        no_nc: no_nc
            || target
                .and_then(|target| target.no_nc)
                .or(cfg.build.no_nc)
                .unwrap_or(false),
        no_verify_nc: no_verify_nc
            || target
                .and_then(|target| target.no_verify_nc)
                .or(cfg.build.no_verify_nc)
                .unwrap_or(false),
        force,
        keep_temps: keep_temps
            || target
                .and_then(|target| target.keep_temps)
                .or(cfg.build.keep_temps)
                .unwrap_or(false),
        ll_only: ll_only
            || target
                .and_then(|target| target.ll_only)
                .or(cfg.build.ll_only)
                .unwrap_or(false),
        native_library: false,
        link,
        link_lib,
        link_search,
        external_libraries: cfg.build.external_libraries,
        program_args,
    })
}

pub fn has_source_argument(args: &[String]) -> bool {
    let mut skip_next = false;
    for arg in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if arg == "--" {
            break;
        }
        if matches!(
            arg.as_str(),
            "-o" | "--emit-nc"
                | "--emit-ll"
                | "--config"
                | "--link"
                | "--link-lib"
                | "-l"
                | "--link-search"
                | "-L"
                | "--bin"
        ) {
            skip_next = true;
            continue;
        }
        if !arg.starts_with('-') {
            return true;
        }
    }
    false
}

pub fn build_project(
    args: &[String],
    allow_program_args: bool,
) -> Result<ProjectArtifacts, CliError> {
    let (selected_name, build_args) = remove_bin_selector(args)?;
    let manifest = project_manifest_from_args(args)?;
    let config = load_config(&manifest)?;
    let package_name = config.package_name.as_deref().ok_or_else(|| {
        CliError::config("noa.toml: falta [package].name para compilar el proyecto")
    })?;
    if package_name.trim().is_empty()
        || config
            .package_version
            .as_deref()
            .map_or(true, |version| version.trim().is_empty())
    {
        return Err(CliError::config(
            "noa.toml: [package] requiere name y version no vacíos",
        ));
    }
    if config.bins.is_empty() && config.library.is_none() {
        return Err(CliError::config(
            "noa.toml: define al menos un [[bin]] o una [lib]",
        ));
    }

    let mut seen_names = HashSet::new();
    for bin in &config.bins {
        if !seen_names.insert(bin.name.as_str()) {
            return Err(CliError::config(format!(
                "noa.toml: nombre de binario duplicado '{}'",
                bin.name
            )));
        }
    }

    let selected_target = if allow_program_args {
        if config.bins.is_empty() {
            return Err(CliError::cli("`noa run` requiere al menos un [[bin]]"));
        }
        match selected_name.as_deref() {
            Some(name) => Some(find_binary_target(&config.bins, name)?),
            None if config.bins.len() == 1 => Some(&config.bins[0]),
            None => {
                return Err(CliError::cli(
                    "hay varios [[bin]]; selecciona uno con `noa run --bin <nombre>`",
                ))
            }
        }
    } else {
        None
    };

    let targets: Vec<&BinaryTarget> = if let Some(name) = selected_name.as_deref() {
        vec![find_binary_target(&config.bins, name)?]
    } else if allow_program_args {
        vec![selected_target.ok_or_else(|| CliError::cli("no se seleccionó un binario"))?]
    } else {
        config.bins.iter().collect()
    };

    if allow_program_args
        && (build_args
            .iter()
            .take_while(|argument| argument.as_str() != "--")
            .any(|argument| argument == "--ll-only")
            || config.build.ll_only.unwrap_or(false)
            || selected_target
                .and_then(|target| target.build.ll_only)
                .unwrap_or(false))
    {
        return Err(CliError::cli(
            "--ll-only no es válido con `noa run` (no hay binario que ejecutar)",
        ));
    }

    let mut library_link: Option<(PathBuf, Vec<PathBuf>, Vec<String>)> = None;
    let mut library_outputs = None;
    if let Some(library) = &config.library {
        let (archive, shared, link_sources, link_libraries) =
            build_native_library(library, &manifest, &build_args)?;
        library_outputs = Some((archive.clone(), shared));
        library_link = Some((archive, link_sources, link_libraries));
    }

    let cli_output = build_args
        .iter()
        .take_while(|argument| argument.as_str() != "--")
        .any(|arg| arg == "-o");
    let mut binaries = Vec::with_capacity(targets.len());
    let mut selected_binary = None;
    let mut program_args = Vec::new();
    for target in targets {
        let input = resolve_manifest_path(&manifest, &target.path);
        let mut opts = build_options_for_project_target(
            &input,
            &manifest,
            &build_args,
            &target.build,
            allow_program_args,
        )?;
        let project_target_dir = opts.target_dir.clone();
        opts.target_dir = project_target_dir.join("build").join(&target.name);
        if !cli_output {
            opts.output = target
                .build
                .output
                .clone()
                .map(|path| resolve_manifest_path(&manifest, &path))
                .or_else(|| {
                    Some(
                        project_target_dir
                            .join("bin")
                            .join(binary_file_name(&target.name)),
                    )
                });
        }
        if let Some((archive, link_sources, link_libraries)) = &library_link {
            opts.link.push(archive.clone());
            opts.link.extend(link_sources.iter().cloned());
            for library in link_libraries {
                if !opts.link_lib.contains(library) {
                    opts.link_lib.push(library.clone());
                }
            }
        }
        let artifacts = build(&opts)?;
        if selected_target.is_some_and(|selected| selected.name == target.name) {
            selected_binary = artifacts.binary.clone();
            program_args = opts.program_args.clone();
        }
        binaries.push((target.name.clone(), artifacts));
    }

    Ok(ProjectArtifacts {
        binaries,
        selected_binary,
        program_args,
        library: library_outputs,
    })
}

fn remove_bin_selector(args: &[String]) -> Result<(Option<String>, Vec<String>), CliError> {
    let mut selected = None;
    let mut result = Vec::with_capacity(args.len());
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--" {
            result.extend(args[index..].iter().cloned());
            break;
        }
        if args[index] == "--bin" {
            if selected.is_some() {
                return Err(CliError::cli("`--bin` solo puede especificarse una vez"));
            }
            index += 1;
            let name = args
                .get(index)
                .ok_or_else(|| CliError::cli("falta el nombre después de `--bin`"))?;
            if name.starts_with('-') {
                return Err(CliError::cli("falta el nombre después de `--bin`"));
            }
            selected = Some(name.clone());
        } else {
            result.push(args[index].clone());
        }
        index += 1;
    }
    Ok((selected, result))
}

fn project_manifest_from_args(args: &[String]) -> Result<PathBuf, CliError> {
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--" {
            break;
        }
        if args[index] == "--config" {
            let value = args
                .get(index + 1)
                .ok_or_else(|| CliError::config("faltó valor para --config"))?;
            let path = PathBuf::from(value);
            let path = if path.is_absolute() {
                path
            } else {
                std::env::current_dir()
                    .map_err(|error| {
                        CliError::io(format!("no se pudo leer la carpeta actual: {error}"))
                    })?
                    .join(path)
            };
            if !path.is_file() {
                return Err(CliError::config(format!(
                    "no existe el manifiesto {}",
                    path.display()
                )));
            }
            return Ok(path);
        }
        index += 1;
    }
    let cwd = std::env::current_dir()
        .map_err(|error| CliError::io(format!("no se pudo leer la carpeta actual: {error}")))?;
    find_project_config_from_dir(&cwd)
        .ok_or_else(|| CliError::config("no se encontró noa.toml en esta carpeta ni sus padres"))
}

fn find_project_config_from_dir(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .map(|directory| directory.join("noa.toml"))
        .find(|candidate| candidate.is_file())
}

fn resolve_manifest_path(manifest: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        manifest
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(path)
    }
}

fn find_binary_target<'a>(
    bins: &'a [BinaryTarget],
    name: &str,
) -> Result<&'a BinaryTarget, CliError> {
    bins.iter()
        .find(|bin| bin.name == name)
        .ok_or_else(|| CliError::cli(format!("no existe un [[bin]] llamado '{}'", name)))
}

fn binary_file_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

fn build_options_for_project_target(
    input: &Path,
    manifest: &Path,
    args: &[String],
    target: &BuildConfig,
    allow_program_args: bool,
) -> Result<BuildOptions, CliError> {
    let mut target_args = vec![input.to_string_lossy().into_owned()];
    target_args.extend(args.iter().cloned());
    if !args
        .iter()
        .take_while(|argument| argument.as_str() != "--")
        .any(|arg| arg == "--config")
    {
        target_args.push("--config".to_string());
        target_args.push(manifest.to_string_lossy().into_owned());
    }
    parse_build_like_args_for_target(&target_args, allow_program_args, Some(target))
}

fn build_native_library(
    library: &LibraryTarget,
    manifest: &Path,
    args: &[String],
) -> Result<(PathBuf, PathBuf, Vec<PathBuf>, Vec<String>), CliError> {
    if !cfg!(target_os = "linux") {
        return Err(CliError::config(
            "la generación de bibliotecas nativas [lib] solo está disponible en Linux",
        ));
    }
    let input = resolve_manifest_path(manifest, &library.path);
    let compiler_args: Vec<String> = args
        .iter()
        .take_while(|argument| argument.as_str() != "--")
        .cloned()
        .collect();
    let mut opts =
        build_options_for_project_target(&input, manifest, &compiler_args, &library.build, false)?;
    opts.output = None;
    opts.ll_only = true;
    opts.native_library = true;
    let keep_ll = opts.keep_temps || opts.emit_ll.is_some();
    if opts.emit_ll.is_none() {
        opts.emit_ll = Some(
            opts.target_dir
                .join("lib")
                .join(format!("{}.ll", library.name)),
        );
    }
    let artifacts = build(&opts)?;
    let base = library
        .output
        .as_deref()
        .map(|path| resolve_manifest_path(manifest, path))
        .unwrap_or_else(|| {
            opts.target_dir
                .join("lib")
                .join(format!("lib{}", library.name))
        });
    let base = library_output_base(base);
    let archive = base.with_extension("a");
    let shared = base.with_extension("so");
    let object = base.with_extension("o");
    create_parent_dir(&archive)?;

    let compile_status = Command::new("clang")
        .arg("-fPIC")
        .arg("-c")
        .arg(&artifacts.ll_path)
        .arg("-o")
        .arg(&object)
        .status()
        .map_err(|error| CliError::link(format!("no se pudo ejecutar clang: {error}")))?;
    if !compile_status.success() {
        return Err(CliError::link(format!(
            "clang no pudo compilar el objeto de la biblioteca {}",
            library.name
        )));
    }
    let archive_status = Command::new("ar")
        .arg("rcs")
        .arg(&archive)
        .arg(&object)
        .status()
        .map_err(|error| CliError::link(format!("no se pudo ejecutar ar: {error}")))?;
    if !archive_status.success() {
        return Err(CliError::link(format!(
            "ar no pudo crear {}",
            archive.display()
        )));
    }

    let mut shared_command = Command::new("clang");
    shared_command
        .arg("-shared")
        .arg("-fPIC")
        .arg(format!("-O{}", opts.opt))
        .arg(&artifacts.ll_path)
        .args(&opts.link)
        .args(&artifacts.link_sources)
        .arg("-o")
        .arg(&shared);
    for search in &opts.link_search {
        shared_command.arg("-L").arg(search);
    }
    for linked in &opts.link_lib {
        shared_command.arg(format!("-l{linked}"));
    }
    for linked in &artifacts.link_libraries {
        shared_command.arg(format!("-l{linked}"));
    }
    let shared_status = shared_command
        .status()
        .map_err(|error| CliError::link(format!("no se pudo ejecutar clang: {error}")))?;
    if !shared_status.success() {
        return Err(CliError::link(format!(
            "clang no pudo crear {}",
            shared.display()
        )));
    }
    fs::remove_file(&object).map_err(|error| {
        CliError::io(format!("no se pudo retirar {}: {error}", object.display()))
    })?;
    if !keep_ll {
        fs::remove_file(&artifacts.ll_path).map_err(|error| {
            CliError::io(format!(
                "no se pudo retirar {}: {error}",
                artifacts.ll_path.display()
            ))
        })?;
    }

    let mut link_sources = opts.link.clone();
    link_sources.extend(artifacts.link_sources);
    let mut link_libraries = opts.link_lib.clone();
    link_libraries.extend(artifacts.link_libraries);
    link_sources.sort();
    link_sources.dedup();
    link_libraries.sort();
    link_libraries.dedup();
    Ok((archive, shared, link_sources, link_libraries))
}

fn library_output_base(path: PathBuf) -> PathBuf {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("a" | "so") => path.with_extension(""),
        _ => path,
    }
}

/// Construye una `Location` con el snippet de la línea indicada (1-based).
fn location_from_source(file: &Path, line: usize, col: usize, source: &str) -> Location {
    let snippet = source
        .lines()
        .nth(line.saturating_sub(1))
        .unwrap_or_default()
        .to_string();
    Location::new(file.display().to_string(), line, col, 1, snippet)
}

pub fn build(opts: &BuildOptions) -> Result<BuildArtifacts, CliError> {
    if opts.opt > 3 || opts.nc_opt > 3 {
        return Err(CliError::config(
            "nivel de optimización inválido (usa -O0..-O3 / --nc-O0..3)",
        ));
    }

    // Los archivos `.nc` se compilan directamente, sin pasar por el frontend Noa.
    if opts
        .input
        .extension()
        .is_some_and(|extension| extension == "nc")
    {
        return build_from_nc(opts);
    }

    let source = fs::read_to_string(&opts.input)
        .map_err(|e| CliError::io(format!("no se pudo leer {}: {}", opts.input.display(), e)))?;

    let mut had_errors = false;

    let lexer = Lexer::new(&source);
    let mut parser = Parser::new(lexer);
    let program: Program = match parser.parse_program() {
        Ok(p) => p,
        Err(e) => {
            if opts.force {
                print_force(&format!("error de parsing ignorado: {}", e));
                had_errors = true;
                Program { items: Vec::new() }
            } else {
                return Err(CliError::syntax(e.message.clone())
                    .with_location(location_from_source(&opts.input, e.line, e.col, &source))
                    .with_suggestions());
            }
        }
    };
    let program = resolve_local_imports(program, &opts.input)?;
    let (program, standard_links, standard_link_libs) = resolve_standard_library_imports(program)?;

    crate::llvm::validate_supported(&program).map_err(|error| CliError::backend(error))?;

    if !program.items.is_empty() {
        if !opts.no_sema {
            let mut analyzer = SemanticAnalyzer::new();
            if let Err(e) = analyzer.analyze(&program) {
                if opts.force {
                    print_force(&format!("error semántico ignorado: {}", e));
                    had_errors = true;
                } else {
                    let mut error = CliError::ty(e);
                    if let Some((line, col)) = analyzer.current_position() {
                        error = error.with_location(location_from_source(
                            &opts.input,
                            line,
                            col,
                            &source,
                        ));
                    }
                    return Err(error.with_suggestions());
                }
            }
        } else {
            print_warning("análisis semántico omitido (--no-sema)");
        }

        if !opts.no_naodo {
            let mut naodo_checker = NaodoChecker::new();
            if let Err(e) = naodo_checker.check_program(&program) {
                if opts.force {
                    print_force(&format!("error noaDO ignorado: {}", e));
                    had_errors = true;
                } else {
                    let mut error = CliError::ownership(e);
                    if let Some((line, col)) = naodo_checker.current_position() {
                        error = error.with_location(location_from_source(
                            &opts.input,
                            line,
                            col,
                            &source,
                        ));
                    }
                    return Err(error.with_suggestions());
                }
            }
        } else {
            print_warning("noaDO omitido (--no-naodo)");
        }

        if !opts.no_verify {
            let math_verifier = MathVerifier::new();
            if let Err(e) = math_verifier.verify_program(&program) {
                if opts.force {
                    print_force(&format!("error de verificación matemática ignorado: {}", e));
                    had_errors = true;
                } else {
                    let mut error = CliError::verify(e);
                    if let Some((line, col)) = math_verifier.current_position() {
                        error = error.with_location(location_from_source(
                            &opts.input,
                            line,
                            col,
                            &source,
                        ));
                    }
                    return Err(error.with_suggestions());
                }
            }
        } else {
            print_warning("verificación matemática omitida (--no-verify)");
        }
    } else if opts.force {
        print_force("programa vacío por parsing fallido; se generará salida mínima");
    }

    let stem = opts
        .input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("programa");

    let nc_program = NCLowerer::lower(&program);
    let nc_path = if opts.no_nc {
        None
    } else {
        let path = opts
            .emit_nc
            .clone()
            .unwrap_or_else(|| opts.target_dir.join(format!("{}.nc", stem)));
        create_parent_dir(&path)?;
        let mut nc = nc_program.to_text();
        nc = optimize_nc(&nc, opts.nc_opt);
        fs::write(&path, nc)
            .map_err(|e| CliError::io(format!("no se pudo escribir {}: {}", path.display(), e)))?;
        if !opts.no_verify_nc {
            // Placeholder: por ahora no hay verificador dedicado de .nc.
        }
        Some(path)
    };

    let ll_path = opts
        .emit_ll
        .clone()
        .unwrap_or_else(|| opts.target_dir.join(format!("{}.ll", stem)));
    create_parent_dir(&ll_path)?;
    let mut llvm_gen = LLVMGenerator::new();
    llvm_gen.set_library_mode(opts.native_library);
    let ll = llvm_gen.generate_nc(&nc_program);
    fs::write(&ll_path, ll)
        .map_err(|e| CliError::io(format!("no se pudo escribir {}: {}", ll_path.display(), e)))?;

    let mut additional_links = Vec::new();
    let mut seen_link_paths: HashSet<PathBuf> = opts.link.iter().cloned().collect();
    for path in &standard_links {
        if seen_link_paths.insert(path.clone()) {
            additional_links.push(path.clone());
        }
    }
    let mut additional_link_libs = Vec::new();
    let mut seen_link_libs: HashSet<String> = opts.link_lib.iter().cloned().collect();
    for library in &standard_link_libs {
        if seen_link_libs.insert(library.clone()) {
            additional_link_libs.push(library.clone());
        }
    }
    let binary = link_binary(
        opts,
        &stem,
        &ll_path,
        &additional_links,
        &additional_link_libs,
    )?;

    if !opts.keep_temps {
        // Si el usuario no pidió emitir explícitamente, conservamos solo si keep_temps.
        if opts.emit_ll.is_none() && !opts.ll_only {
            let _ = fs::remove_file(&ll_path);
        }
        if opts.emit_nc.is_none() {
            if let Some(p) = &nc_path {
                let _ = fs::remove_file(p);
            }
        }
    }

    if had_errors {
        print_force("compilación completada con errores ignorados");
    }

    Ok(BuildArtifacts {
        binary,
        nc_path,
        ll_path,
        link_sources: standard_links,
        link_libraries: standard_link_libs,
    })
}

/// Enlaza el `.ll` con clang para producir el binario.
/// Devuelve `None` cuando se pidió solo el `.ll` (`--ll-only`).
fn link_binary(
    opts: &BuildOptions,
    stem: &str,
    ll_path: &Path,
    extra_links: &[PathBuf],
    extra_link_libs: &[String],
) -> Result<Option<PathBuf>, CliError> {
    if opts.ll_only {
        return Ok(None);
    }
    let mut binary = opts
        .output
        .clone()
        .unwrap_or_else(|| opts.target_dir.join(stem));
    if binary.components().count() == 1 {
        // Evita "No such file or directory" al ejecutar desde PATH lookup.
        binary = PathBuf::from(".").join(&binary);
    }
    create_parent_dir(&binary)?;
    let mut cmd = Command::new("clang");
    cmd.arg(format!("-O{}", opts.opt));
    if opts.opt >= 2 {
        // Ayuda a LLVM a plegar/limpiar mejor el IR textual generado.
        cmd.arg("-ffunction-sections").arg("-fdata-sections");
    }
    cmd.arg(ll_path);
    cmd.args(&opts.link);
    cmd.args(extra_links);
    cmd.arg("-o").arg(&binary);
    for path in &opts.link_search {
        cmd.arg("-L").arg(path);
    }
    for library in &opts.link_lib {
        cmd.arg(format!("-l{library}"));
    }
    for library in extra_link_libs {
        cmd.arg(format!("-l{library}"));
    }
    let status = cmd
        .status()
        .map_err(|e| CliError::link(format!("no se pudo ejecutar clang: {}", e)))?;

    if !status.success() {
        let dependencies = opts
            .external_libraries
            .iter()
            .map(|dependency| {
                format!(
                    "{}@{} (-l{})",
                    dependency.name, dependency.version, dependency.link
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        let detail = if dependencies.is_empty() {
            String::new()
        } else {
            format!("; dependencias del manifiesto: {}", dependencies)
        };
        return Err(CliError::link(format!(
            "clang falló con estado {}{}",
            status, detail
        )));
    }
    Ok(Some(binary))
}

/// Compila un `.nc` escrito a mano: parsea la IR textual y baja a LLVM/clang.
fn build_from_nc(opts: &BuildOptions) -> Result<BuildArtifacts, CliError> {
    let text = fs::read_to_string(&opts.input)
        .map_err(|e| CliError::io(format!("no se pudo leer {}: {}", opts.input.display(), e)))?;
    let program = parse_nc_text(&text).map_err(|error| CliError::syntax(error.to_string()))?;
    let stem = opts
        .input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("programa");

    let nc_path = match &opts.emit_nc {
        Some(path) => {
            create_parent_dir(path)?;
            fs::write(path, program.to_text()).map_err(|e| {
                CliError::io(format!("no se pudo escribir {}: {}", path.display(), e))
            })?;
            Some(path.clone())
        }
        None => None,
    };

    let ll_path = opts
        .emit_ll
        .clone()
        .unwrap_or_else(|| opts.target_dir.join(format!("{}.ll", stem)));
    create_parent_dir(&ll_path)?;
    let mut llvm_gen = LLVMGenerator::new();
    let ll = llvm_gen.generate_nc(&program);
    fs::write(&ll_path, ll)
        .map_err(|e| CliError::io(format!("no se pudo escribir {}: {}", ll_path.display(), e)))?;

    let binary = link_binary(opts, stem, &ll_path, &[], &[])?;

    if !opts.keep_temps && opts.emit_ll.is_none() && !opts.ll_only {
        let _ = fs::remove_file(&ll_path);
    }

    Ok(BuildArtifacts {
        binary,
        nc_path,
        ll_path,
        link_sources: Vec::new(),
        link_libraries: Vec::new(),
    })
}

fn create_parent_dir(path: &Path) -> Result<(), CliError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|error| {
            CliError::io(format!(
                "no se pudo crear el directorio {}: {}",
                parent.display(),
                error
            ))
        })?;
    }
    Ok(())
}

fn resolve_standard_library_imports(
    program: Program,
) -> Result<(Program, Vec<PathBuf>, Vec<String>), CliError> {
    let has_lib_import = program.items.iter().any(|item| {
        matches!(
            item,
            ModuleItem::Import(ImportStmt::Full { path })
                if path.first().map(String::as_str) == Some("Lib")
        )
    });
    if !has_lib_import {
        return resolve_standard_library_imports_from(program, Path::new(""));
    }

    let lib_root = crate::bundle::lib_root()?;
    resolve_standard_library_imports_from(program, &lib_root)
}

fn resolve_local_imports(program: Program, input_path: &Path) -> Result<Program, CliError> {
    let source_path = fs::canonicalize(input_path).map_err(|error| {
        CliError::io(format!(
            "no se pudo resolver {}: {}",
            input_path.display(),
            error
        ))
    })?;
    let root = source_path
        .parent()
        .ok_or_else(|| CliError::config("el archivo de entrada no tiene directorio padre"))?
        .to_path_buf();
    let mut expanded = Vec::new();
    let mut visited = HashSet::new();
    visited.insert(source_path.clone());
    let mut visiting = HashSet::from([source_path.clone()]);

    for item in program.items {
        match item {
            ModuleItem::Import(ImportStmt::Full { path })
                if path.first().map(String::as_str) != Some("Lib") =>
            {
                load_local_module(
                    &root,
                    &source_path,
                    &path,
                    &mut visiting,
                    &mut visited,
                    &mut expanded,
                )?;
            }
            other => expanded.push(other),
        }
    }

    Ok(Program { items: expanded })
}

fn load_local_module(
    root: &Path,
    importer: &Path,
    segments: &[String],
    visiting: &mut HashSet<PathBuf>,
    visited: &mut HashSet<PathBuf>,
    expanded: &mut Vec<ModuleItem>,
) -> Result<(), CliError> {
    if segments.is_empty() {
        return Err(CliError::module("import local vacío"));
    }
    let relative_path = segments.iter().collect::<PathBuf>().with_extension("noa");
    let unresolved = importer.parent().unwrap_or(root).join(relative_path);
    let path = fs::canonicalize(&unresolved).map_err(|error| {
        CliError::module(format!(
            "no se pudo resolver import local `{}` desde {}: {}",
            segments.join("::"),
            importer.display(),
            error
        ))
    })?;
    if !path.starts_with(root) {
        return Err(CliError::module(format!(
            "import local `{}` sale del directorio del proyecto",
            segments.join("::")
        )));
    }
    if visiting.contains(&path) {
        return Err(CliError::module(format!(
            "ciclo de imports locales detectado en {}",
            path.display()
        )));
    }
    if !visited.insert(path.clone()) {
        return Ok(());
    }

    let source = fs::read_to_string(&path)
        .map_err(|error| CliError::io(format!("no se pudo leer {}: {}", path.display(), error)))?;
    let mut parser = Parser::new(Lexer::new(&source));
    let parsed = parser
        .parse_program()
        .map_err(|error| CliError::syntax(format!("error en {}: {}", path.display(), error)))?;

    visiting.insert(path.clone());
    for item in parsed.items {
        match item {
            ModuleItem::Import(ImportStmt::Full { path: import_path })
                if import_path.first().map(String::as_str) != Some("Lib") =>
            {
                load_local_module(root, &path, &import_path, visiting, visited, expanded)?;
            }
            other => expanded.push(other),
        }
    }
    visiting.remove(&path);
    Ok(())
}

/// Archivo `.noa` cargado de `lib/`.
#[derive(Debug)]
struct LibUnit {
    /// Ruta relativa sin extensión (`Str_i64`, `str/trim`, `str/mod`).
    key: String,
    path: PathBuf,
    /// `mod.noa` de un paquete: admite varias `pub fn` sin regla de familia.
    is_mod: bool,
    functions: Vec<FunctionDecl>,
    constants: Vec<ConstantDecl>,
    /// Rutas `Lib::...` declaradas en el archivo (sin el prefijo `Lib`).
    lib_imports: Vec<Vec<String>>,
}

fn parse_lib_unit(path: &Path, key: &str, is_mod: bool) -> Result<LibUnit, CliError> {
    let source = fs::read_to_string(path)
        .map_err(|error| CliError::io(format!("no se pudo leer {}: {}", path.display(), error)))?;
    let mut parser = Parser::new(Lexer::new(&source));
    let parsed = parser
        .parse_program()
        .map_err(|error| CliError::cli(format!("error en {}: {}", path.display(), error)))?;
    let mut functions = Vec::new();
    let mut constants = Vec::new();
    let mut lib_imports = Vec::new();
    for item in parsed.items {
        match item {
            ModuleItem::Import(ImportStmt::Full { path: import_path })
                if import_path.first().map(String::as_str) == Some("Lib") =>
            {
                if import_path.len() < 2 {
                    return Err(CliError::cli(format!(
                        "usa `import Lib::nombre;` dentro de {}",
                        path.display()
                    )));
                }
                lib_imports.push(import_path[1..].to_vec());
            }
            ModuleItem::Import(_) => {
                return Err(CliError::cli(format!(
                    "import inválido dentro de {}",
                    path.display()
                )));
            }
            ModuleItem::Declaration(Declaration::Function(function)) => functions.push(function),
            ModuleItem::Declaration(Declaration::Constant(constant)) => constants.push(constant),
            _ => {
                return Err(CliError::cli(format!(
                    "{} solo admite imports, funciones y constantes",
                    path.display()
                )));
            }
        }
    }
    Ok(LibUnit {
        key: key.to_string(),
        path: path.to_path_buf(),
        is_mod,
        functions,
        constants,
        lib_imports,
    })
}

fn lib_unit_key(dir_rel: &str, stem: &str) -> String {
    if dir_rel.is_empty() {
        stem.to_string()
    } else {
        format!("{}/{}", dir_rel, stem)
    }
}

struct LibLoader {
    lib_root: PathBuf,
    units: Vec<LibUnit>,
    unit_keys: HashSet<String>,
    request_cache: HashMap<Vec<String>, Vec<String>>,
    extern_signatures: HashMap<String, (Vec<Type>, Option<Type>)>,
}

impl LibLoader {
    fn new(lib_root: &Path) -> Self {
        Self {
            lib_root: lib_root.to_path_buf(),
            units: Vec::new(),
            unit_keys: HashSet::new(),
            request_cache: HashMap::new(),
            extern_signatures: HashMap::new(),
        }
    }

    fn register(&mut self, unit: LibUnit) -> Result<(), CliError> {
        if self.unit_keys.contains(&unit.key) {
            return Ok(());
        }
        for function in &unit.functions {
            if function.is_extern {
                let signature = (
                    function
                        .params
                        .iter()
                        .map(|parameter| parameter.param_type.clone())
                        .collect::<Vec<_>>(),
                    function.return_type.clone(),
                );
                match self.extern_signatures.get(&function.name) {
                    Some(previous) if previous != &signature => {
                        return Err(CliError::module(format!(
                            "conflicto de firma extern para {}",
                            function.name
                        )));
                    }
                    Some(_) => {}
                    None => {
                        self.extern_signatures
                            .insert(function.name.clone(), signature);
                    }
                }
            }
        }
        self.unit_keys.insert(unit.key.clone());
        self.units.push(unit);
        Ok(())
    }

    /// Carga el destino de `import Lib::...` (archivo suelto con familia o paquete con `mod.noa`).
    fn load_request(&mut self, segments: &[String]) -> Result<Vec<String>, CliError> {
        if let Some(keys) = self.request_cache.get(segments) {
            return Ok(keys.clone());
        }
        let rel = segments.join("/");
        let dir = self.lib_root.join(&rel);
        let file = self.lib_root.join(format!("{}.noa", rel));
        let dir_exists = dir.is_dir();
        let file_exists = file.is_file();
        let keys = if dir_exists && file_exists {
            return Err(CliError::module(format!(
                "import ambiguo: {} es a la vez archivo y paquete",
                rel
            )));
        } else if dir_exists {
            let entry = dir.join("mod.noa");
            if !entry.is_file() {
                return Err(CliError::module(format!(
                    "paquete Lib::{} no tiene mod.noa",
                    rel
                )));
            }
            let key = format!("{}/mod", rel);
            let unit = parse_lib_unit(&entry, &key, true)?;
            self.register(unit)?;
            vec![key]
        } else if file_exists {
            if segments.last().map(String::as_str) == Some("mod") {
                let key = rel.clone();
                let unit = parse_lib_unit(&file, &key, true)?;
                self.register(unit)?;
                vec![key]
            } else {
                let family_dir = file
                    .parent()
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| self.lib_root.clone());
                self.load_file_family(&family_dir, segments)?
            }
        } else {
            return Err(CliError::module(format!(
                "módulo Lib::{} no encontrado",
                rel
            )));
        };
        self.request_cache.insert(segments.to_vec(), keys.clone());
        Ok(keys)
    }

    /// Carga `<name>.noa` junto con sus variantes `<name>_*.noa` del mismo directorio.
    fn load_file_family(
        &mut self,
        dir: &Path,
        segments: &[String],
    ) -> Result<Vec<String>, CliError> {
        let name = segments.last().cloned().unwrap_or_default();
        let dir_rel = segments[..segments.len() - 1].join("/");
        let exact_path = dir.join(format!("{}.noa", name));
        let exact_key = lib_unit_key(&dir_rel, &name);
        let exact_unit = parse_lib_unit(&exact_path, &exact_key, false)?;
        let declared = {
            let public = exact_unit
                .functions
                .iter()
                .filter(|function| function.is_public && !function.is_extern)
                .collect::<Vec<_>>();
            if public.len() != 1 {
                return Err(CliError::module(format!(
                    "{} debe declarar exactamente una `pub fn` (encontradas {})",
                    exact_path.display(),
                    public.len()
                )));
            }
            public[0].name.clone()
        };
        // `Str_i64` declarado como `pub fn Str` se resuelve a la familia `Str`.
        let family = if declared == name {
            name.clone()
        } else if name.starts_with(&declared) && name[declared.len()..].starts_with('_') {
            declared
        } else {
            return Err(CliError::cli(format!(
                "{} debe declarar `pub fn {}(...)` (encontrado `pub fn {}`)",
                exact_path.display(),
                name,
                declared
            )));
        };

        let entries = fs::read_dir(dir).map_err(|error| {
            CliError::io(format!("no se pudo leer {}: {}", dir.display(), error))
        })?;
        let mut paths = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|extension| extension.to_str()) == Some("noa"))
            .filter(|path| {
                let stem = path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .unwrap_or_default();
                stem == family
                    || (stem.len() > family.len()
                        && stem.starts_with(&family)
                        && stem.as_bytes()[family.len()] == b'_')
            })
            .collect::<Vec<_>>();
        paths.sort();
        if paths.is_empty() {
            return Err(CliError::module(format!(
                "familia Lib::{} no encontrada",
                family
            )));
        }

        let mut keys = Vec::new();
        let mut exact_pending = Some(exact_unit);
        for path in paths {
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or_default()
                .to_string();
            let key = lib_unit_key(&dir_rel, &stem);
            if self.unit_keys.contains(&key) {
                keys.push(key);
                continue;
            }
            let unit = if key == exact_key {
                exact_pending
                    .take()
                    .expect("el archivo solicitado forma parte de su propia familia")
            } else {
                parse_lib_unit(&path, &key, false)?
            };
            let public = unit
                .functions
                .iter()
                .filter(|function| function.is_public && !function.is_extern)
                .collect::<Vec<_>>();
            if public.len() != 1 {
                return Err(CliError::module(format!(
                    "{} debe declarar exactamente una `pub fn` (encontradas {})",
                    unit.path.display(),
                    public.len()
                )));
            }
            if public[0].name != family {
                return Err(CliError::cli(format!(
                    "{} debe declarar `pub fn {}(...)`",
                    unit.path.display(),
                    family
                )));
            }
            self.register(unit)?;
            keys.push(key);
        }
        Ok(keys)
    }
}

fn detect_lib_import_cycles(edges: &HashMap<String, Vec<String>>) -> Result<(), CliError> {
    fn visit(
        key: &str,
        edges: &HashMap<String, Vec<String>>,
        visiting: &mut HashSet<String>,
        visited: &mut HashSet<String>,
    ) -> Result<(), CliError> {
        if visited.contains(key) {
            return Ok(());
        }
        if !visiting.insert(key.to_string()) {
            return Err(CliError::module(format!(
                "ciclo de imports detectado en {}",
                key
            )));
        }
        if let Some(children) = edges.get(key) {
            for child in children {
                visit(child, edges, visiting, visited)?;
            }
        }
        visiting.remove(key);
        visited.insert(key.to_string());
        Ok(())
    }
    let mut visiting = HashSet::new();
    let mut visited = HashSet::new();
    for key in edges.keys() {
        visit(key, edges, &mut visiting, &mut visited)?;
    }
    Ok(())
}

fn resolve_standard_library_imports_from(
    mut program: Program,
    lib_root: &Path,
) -> Result<(Program, Vec<PathBuf>, Vec<String>), CliError> {
    let mut user_requests = Vec::<Vec<String>>::new();
    let mut needs_str = false;
    let mut needs_stringify = false;
    for item in &mut program.items {
        if let ModuleItem::Declaration(Declaration::Function(function)) = item {
            rewrite_function_calls(function, &mut |name| {
                match name.as_str() {
                    "core.str_concat" => {
                        *name = "concat".to_string();
                        needs_str = true;
                    }
                    "utils.stringify" => {
                        *name = "Str".to_string();
                        needs_stringify = true;
                    }
                    _ => {}
                }
                Ok(())
            })?;
        }
    }
    if needs_str {
        user_requests.push(vec!["str".to_string(), "concat".to_string()]);
    }
    if needs_stringify {
        user_requests.push(vec!["Str".to_string()]);
    }
    let mut user_items = Vec::new();
    for item in std::mem::take(&mut program.items) {
        match item {
            ModuleItem::Import(ImportStmt::Full { path })
                if path.first().map(String::as_str) == Some("Lib") =>
            {
                if path.len() < 2 {
                    return Err(CliError::module(
                        "usa `import Lib::nombre;` para cargar un módulo",
                    ));
                }
                user_requests.push(path[1..].to_vec());
            }
            ModuleItem::Import(ImportStmt::Full { path }) => {
                return Err(CliError::cli(format!(
                    "import no soportado: {}; usa `import Lib::nombre;`",
                    path.join("::")
                )));
            }
            ModuleItem::Import(ImportStmt::Selective { .. }) => {
                return Err(CliError::module(
                    "usa `import Lib::nombre;` para cargar un módulo",
                ));
            }
            declaration => user_items.push(declaration),
        }
    }

    let mut namespaces = HashMap::new();
    for segments in &user_requests {
        if let Some(alias) = segments.last() {
            let prefix = segments.join("/");
            if let Some(previous) = namespaces.insert(alias.clone(), prefix.clone()) {
                if previous != prefix {
                    return Err(CliError::module(format!(
                        "alias de módulo `{}` ambiguo entre `{}` y `{}`",
                        alias, previous, prefix
                    )));
                }
            }
        }
    }
    let mut loader = LibLoader::new(lib_root);
    let mut edges = HashMap::<String, Vec<String>>::new();
    let mut pending = VecDeque::<(Vec<String>, Option<String>)>::new();
    for request in user_requests {
        pending.push_back((request, None));
    }
    while let Some((segments, importer)) = pending.pop_front() {
        let before = loader.units.len();
        let keys = loader.load_request(&segments)?;
        if let Some(importer_key) = importer {
            for key in &keys {
                edges
                    .entry(importer_key.clone())
                    .or_default()
                    .push(key.clone());
            }
        }
        for unit in &loader.units[before..] {
            for child in &unit.lib_imports {
                pending.push_back((child.clone(), Some(unit.key.clone())));
            }
        }
    }
    detect_lib_import_cycles(&edges)?;

    // Los paquetes aportan sus `.c`/`.cpp` y `math` enlaza libm.
    let mut standard_links = Vec::<PathBuf>::new();
    let mut link_dirs = BTreeSet::<PathBuf>::new();
    let mut needs_libm = false;
    let mut needs_libcrypto = false;
    let mut needs_zgx = false;
    let mut needs_ncgame = false;
    for unit in &loader.units {
        if let Some(parent) = unit.path.parent() {
            link_dirs.insert(parent.to_path_buf());
        }
        if unit.key == "math" || unit.key.starts_with("math/") {
            needs_libm = true;
        }
        if unit.key == "crypto" || unit.key.starts_with("crypto/") {
            needs_libcrypto = true;
        }
        if unit.key == "zgx" || unit.key.starts_with("zgx/") {
            needs_zgx = true;
        }
        if unit.key == "ncgame" || unit.key.starts_with("ncgame/") {
            needs_ncgame = true;
        }
    }
    if needs_ncgame {
        link_dirs.insert(lib_root.join("ncgame/driver"));
    }
    for dir in link_dirs {
        if let Ok(entries) = fs::read_dir(&dir) {
            let mut c_files = entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| {
                    matches!(
                        path.extension().and_then(|extension| extension.to_str()),
                        Some("c") | Some("cpp") | Some("cc") | Some("cxx")
                    )
                })
                .collect::<Vec<_>>();
            c_files.sort();
            standard_links.extend(c_files);
        }
    }

    let mut public_map: HashMap<String, Vec<(String, Vec<Type>, Option<Type>, String)>> =
        HashMap::new();
    let mut imported = Vec::new();
    let mut private_names = HashSet::new();
    let mut emitted_externs = HashSet::new();
    let mut unit_constants = HashMap::<String, Vec<ConstantDecl>>::new();
    for unit in loader.units {
        unit_constants.insert(unit.key.clone(), unit.constants.clone());
        let local_constants = unit
            .constants
            .iter()
            .map(|constant| Ok((constant.name.clone(), constant_expression(constant)?)))
            .collect::<Result<HashMap<_, _>, CliError>>()?;
        let unit_symbol = format!("__noa_lib_{}", unit.key.replace('/', "__"));
        let public_index = if unit.is_mod {
            None
        } else {
            Some(
                unit.functions
                    .iter()
                    .position(|function| function.is_public && !function.is_extern)
                    .expect("la familia fue validada con una única pub fn"),
            )
        };
        let local_symbols = unit
            .functions
            .iter()
            .enumerate()
            .map(|(index, function)| {
                let target = if function.is_extern {
                    function.name.clone()
                } else if public_index == Some(index) {
                    unit_symbol.clone()
                } else {
                    format!("{}__{}", unit_symbol, function.name)
                };
                (function.name.clone(), target)
            })
            .collect::<HashMap<_, _>>();

        for (index, mut function) in unit.functions.into_iter().enumerate() {
            let original_name = function.name.clone();
            let is_public_slot = !function.is_extern && function.is_public;
            rewrite_function_constants(&mut function, &local_constants, &HashMap::new())?;
            if function.is_extern {
                // Las firmas externas duplicadas ya se deduplicaron al registrar la unidad.
                if !emitted_externs.insert(original_name.clone()) {
                    continue;
                }
            } else {
                if !is_public_slot {
                    private_names.insert(original_name.clone());
                }
                function.name = if public_index == Some(index) {
                    unit_symbol.clone()
                } else {
                    format!("{}__{}", unit_symbol, original_name)
                };
                function.is_public = false;
            }
            rewrite_function_calls(&mut function, &mut |name| {
                if let Some(target) = local_symbols.get(name) {
                    *name = target.clone();
                }
                Ok(())
            })?;
            if is_public_slot {
                let entry = (
                    function.name.clone(),
                    function
                        .params
                        .iter()
                        .map(|parameter| parameter.param_type.clone())
                        .collect::<Vec<_>>(),
                    function.return_type.clone(),
                    unit.key.clone(),
                );
                let variants = public_map.entry(original_name.clone()).or_default();
                if variants.iter().any(|(_, params, return_type, unit_key)| {
                    if params != &entry.1 || return_type != &entry.2 {
                        return false;
                    }
                    let same_directory = unit_key.rsplit_once('/').map(|(dir, _)| dir)
                        == entry.3.rsplit_once('/').map(|(dir, _)| dir);
                    let belongs_to_family = |key: &str| {
                        let stem = key.rsplit('/').next().unwrap_or(key);
                        stem == original_name
                            || stem
                                .strip_prefix(&original_name)
                                .is_some_and(|suffix| suffix.starts_with('_'))
                    };
                    same_directory && belongs_to_family(unit_key) && belongs_to_family(&entry.3)
                }) {
                    return Err(CliError::module(format!(
                        "función `{}` está definida dos veces con la misma firma",
                        original_name
                    )));
                }
                variants.push(entry);
            }
            imported.push(ModuleItem::Declaration(Declaration::Function(function)));
        }
    }

    let enum_types = imported
        .iter()
        .chain(user_items.iter())
        .filter_map(|item| match item {
            ModuleItem::Declaration(Declaration::Enum(enumeration)) => {
                Some((enumeration.name.clone(), enumeration.variants.clone()))
            }
            _ => None,
        })
        .collect::<HashMap<_, _>>();
    let struct_types = imported
        .iter()
        .chain(user_items.iter())
        .filter_map(|item| match item {
            ModuleItem::Declaration(Declaration::Struct(structure)) => {
                Some((structure.name.clone(), structure.fields.clone()))
            }
            _ => None,
        })
        .collect::<HashMap<_, _>>();
    for item in &mut imported {
        if let ModuleItem::Declaration(Declaration::Function(function)) = item {
            rewrite_lib_calls(
                function,
                &public_map,
                &HashMap::new(),
                &enum_types,
                &struct_types,
            )?;
        }
    }

    let mut namespace_map =
        HashMap::<String, HashMap<String, Vec<(String, Vec<Type>, Option<Type>, String)>>>::new();
    for (alias, prefix) in &namespaces {
        let mut members = HashMap::new();
        for (name, variants) in &public_map {
            for variant in variants.iter().filter(|(_, _, _, unit_key)| {
                unit_key == prefix || unit_key.starts_with(&format!("{prefix}/"))
            }) {
                let member = namespace_member_name(prefix, &variant.3, name);
                members
                    .entry(member)
                    .or_insert_with(Vec::new)
                    .push(variant.clone());
            }
        }
        namespace_map.insert(alias.clone(), members);
    }

    let mut namespace_constants = HashMap::<String, HashMap<String, Expression>>::new();
    for (alias, prefix) in &namespaces {
        let mut members = HashMap::new();
        for (unit_key, constants) in &unit_constants {
            if unit_key != prefix && !unit_key.starts_with(&format!("{prefix}/")) {
                continue;
            }
            for constant in constants.iter().filter(|constant| constant.is_public) {
                let member = namespace_member_name(prefix, unit_key, &constant.name);
                if members
                    .insert(member.clone(), constant_expression(constant)?)
                    .is_some()
                {
                    return Err(CliError::module(format!(
                        "constante pública duplicada en `{}`: {}",
                        alias, member
                    )));
                }
            }
        }
        namespace_constants.insert(alias.clone(), members);
    }

    let mut user_constants = HashMap::new();
    for item in &user_items {
        if let ModuleItem::Declaration(Declaration::Constant(constant)) = item {
            if user_constants
                .insert(constant.name.clone(), constant_expression(constant)?)
                .is_some()
            {
                return Err(CliError::module(format!(
                    "constante de módulo duplicada: {}",
                    constant.name
                )));
            }
        }
    }
    user_items.retain(|item| !matches!(item, ModuleItem::Declaration(Declaration::Constant(_))));

    let user_function_names = user_items
        .iter()
        .filter_map(|item| match item {
            ModuleItem::Declaration(Declaration::Function(function)) => Some(function.name.clone()),
            _ => None,
        })
        .collect::<HashSet<_>>();
    for item in &user_items {
        if let ModuleItem::Declaration(Declaration::Function(function)) = item {
            // Las funciones del usuario (externas y normales) se registran para que
            // expr_type pueda inferir el retorno en llamadas anidadas tipo Str(f()).
            // Símbolo = nombre original: rewrite_lib_calls no las renombra.
            let entry = (
                function.name.clone(),
                function
                    .params
                    .iter()
                    .map(|p| p.param_type.clone())
                    .collect::<Vec<_>>(),
                function.return_type.clone(),
                "user".to_string(),
            );
            let variants = public_map.entry(function.name.clone()).or_default();
            if !variants
                .iter()
                .any(|(_, params, return_type, _)| params == &entry.1 && return_type == &entry.2)
            {
                variants.push(entry);
            }
        }
    }
    for item in &mut user_items {
        if let ModuleItem::Declaration(Declaration::Function(function)) = item {
            rewrite_function_constants(function, &user_constants, &namespace_constants)?;
            rewrite_lib_calls(
                function,
                &public_map,
                &namespace_map,
                &enum_types,
                &struct_types,
            )?;
            rewrite_function_calls(function, &mut |name| {
                if private_names.contains(name.as_str())
                    && !user_function_names.contains(name.as_str())
                {
                    return Err(CliError::module(format!(
                        "función privada de la librería: {}",
                        name
                    )));
                }
                Ok(())
            })?;
        }
    }
    imported.extend(user_items);
    let mut standard_link_libs = Vec::new();
    if needs_libm {
        standard_link_libs.push("m".to_string());
    }
    if needs_libcrypto {
        standard_link_libs.push("crypto".to_string());
    }
    if needs_zgx {
        standard_link_libs.extend(["SDL2_ttf".to_string(), "SDL2".to_string()]);
    }
    if needs_ncgame {
        standard_link_libs.extend(["SDL2_image".to_string(), "SDL2".to_string()]);
    }
    Ok((
        Program { items: imported },
        standard_links,
        standard_link_libs,
    ))
}

fn rewrite_lib_calls(
    function: &mut FunctionDecl,
    public_map: &HashMap<String, Vec<(String, Vec<Type>, Option<Type>, String)>>,
    namespaces: &HashMap<String, HashMap<String, Vec<(String, Vec<Type>, Option<Type>, String)>>>,
    enum_types: &HashMap<String, Vec<crate::parser::ast::EnumVariant>>,
    struct_types: &HashMap<String, Vec<crate::parser::ast::StructField>>,
) -> Result<(), CliError> {
    let mut types = HashMap::new();
    for parameter in &function.params {
        types.insert(parameter.name.clone(), parameter.param_type.clone());
    }
    fn expr_type(
        e: &Expression,
        vars: &HashMap<String, Type>,
        map: &HashMap<String, Vec<(String, Vec<Type>, Option<Type>, String)>>,
        namespaces: &HashMap<
            String,
            HashMap<String, Vec<(String, Vec<Type>, Option<Type>, String)>>,
        >,
        struct_types: &HashMap<String, Vec<crate::parser::ast::StructField>>,
    ) -> Option<Type> {
        match e {
            Expression::Literal(crate::parser::ast::Literal::Number(n)) => {
                Some(if n.contains('.') {
                    Type::Float
                } else {
                    Type::I64
                })
            }
            Expression::Literal(crate::parser::ast::Literal::String(_)) => Some(Type::String),
            Expression::Literal(crate::parser::ast::Literal::Bool(_)) => Some(Type::Bool),
            Expression::Identifier(n) => vars.get(n).cloned(),
            Expression::UnaryOp { operand, .. } => {
                expr_type(operand, vars, map, namespaces, struct_types)
            }
            Expression::Cast { target_type, .. } => Some(target_type.clone()),
            Expression::BinaryOp {
                left,
                right,
                operator,
            } => match operator {
                crate::parser::ast::BinaryOperator::Eq
                | crate::parser::ast::BinaryOperator::Neq
                | crate::parser::ast::BinaryOperator::Lt
                | crate::parser::ast::BinaryOperator::Le
                | crate::parser::ast::BinaryOperator::Gt
                | crate::parser::ast::BinaryOperator::Ge
                | crate::parser::ast::BinaryOperator::And
                | crate::parser::ast::BinaryOperator::Or
                | crate::parser::ast::BinaryOperator::In => Some(Type::Bool),
                _ => expr_type(left, vars, map, namespaces, struct_types)
                    .or_else(|| expr_type(right, vars, map, namespaces, struct_types)),
            },
            Expression::FunctionCall { name, args } => {
                let ts = args
                    .iter()
                    .map(|a| expr_type(a, vars, map, namespaces, struct_types))
                    .collect::<Option<Vec<_>>>()?;
                let variant = if let Some((alias, member)) = name.split_once('.') {
                    let variants = namespaces.get(alias)?.get(member)?;
                    variants
                        .iter()
                        .find(|(_, params, _, _)| {
                            params == &ts && arguments_match_variant(args, &ts, params)
                        })
                        .or_else(|| {
                            variants.iter().find(|(_, params, _, _)| {
                                arguments_match_variant(args, &ts, params)
                            })
                        })
                } else {
                    map.get(name)
                        .and_then(|variants| {
                            variants
                                .iter()
                                .find(|(_, params, _, _)| {
                                    params == &ts && arguments_match_variant(args, &ts, params)
                                })
                                .or_else(|| {
                                    variants.iter().find(|(_, params, _, _)| {
                                        arguments_match_variant(args, &ts, params)
                                    })
                                })
                        })
                        .or_else(|| {
                            map.values()
                                .flatten()
                                .find(|(symbol, params, _, _)| {
                                    symbol == name
                                        && params == &ts
                                        && arguments_match_variant(args, &ts, params)
                                })
                                .or_else(|| {
                                    map.values().flatten().find(|(symbol, params, _, _)| {
                                        symbol == name && arguments_match_variant(args, &ts, params)
                                    })
                                })
                        })
                };
                variant.and_then(|variant| variant.2.clone())
            }
            Expression::EnumInit { enum_name, .. } => Some(Type::Custom(enum_name.clone())),
            Expression::StructInit { name, .. } => Some(Type::Custom(name.clone())),
            Expression::FieldAccess { object, field } => {
                let Type::Custom(struct_name) =
                    expr_type(object, vars, map, namespaces, struct_types)?
                else {
                    return None;
                };
                struct_types
                    .get(&struct_name)?
                    .iter()
                    .find(|declaration| declaration.name == *field)
                    .map(|declaration| declaration.field_type.clone())
            }
            _ => None,
        }
    }
    fn integer_literal_value(e: &Expression) -> Option<String> {
        match e {
            Expression::Literal(crate::parser::ast::Literal::Number(value))
                if !value.contains('.') =>
            {
                Some(value.clone())
            }
            Expression::UnaryOp {
                operator: crate::parser::ast::UnaryOperator::Neg,
                operand,
            } => match operand.as_ref() {
                Expression::Literal(crate::parser::ast::Literal::Number(value))
                    if !value.contains('.') =>
                {
                    Some(format!("-{value}"))
                }
                _ => None,
            },
            _ => None,
        }
    }
    fn integer_literal_fits(e: &Expression, target: &Type) -> bool {
        let Some(value) = integer_literal_value(e) else {
            return false;
        };
        match target {
            Type::Int | Type::I64 => value.parse::<i64>().is_ok(),
            Type::U64 => value.parse::<u64>().is_ok(),
            Type::I32 => value.parse::<i32>().is_ok(),
            Type::U32 => value.parse::<u32>().is_ok(),
            _ => false,
        }
    }
    fn arguments_match_variant(args: &[Expression], arg_types: &[Type], params: &[Type]) -> bool {
        args.len() == params.len()
            && args
                .iter()
                .zip(arg_types)
                .zip(params)
                .all(|((argument, actual), expected)| {
                    if integer_literal_value(argument).is_some() {
                        integer_literal_fits(argument, expected)
                    } else {
                        actual == expected
                    }
                })
    }
    fn walk(
        e: &mut Expression,
        vars: &HashMap<String, Type>,
        map: &HashMap<String, Vec<(String, Vec<Type>, Option<Type>, String)>>,
        namespaces: &HashMap<
            String,
            HashMap<String, Vec<(String, Vec<Type>, Option<Type>, String)>>,
        >,
        struct_types: &HashMap<String, Vec<crate::parser::ast::StructField>>,
    ) -> Result<(), CliError> {
        match e {
            Expression::FunctionCall { name, args } => {
                for arg in args.iter_mut() {
                    walk(arg, vars, map, namespaces, struct_types)?;
                }
                let qualified = name.split_once('.');
                let variants = if let Some((alias, member)) = qualified {
                    namespaces
                        .get(alias)
                        .and_then(|members| members.get(member))
                } else {
                    map.get(name)
                };
                if let Some(variants) = variants {
                    let arg_types = args
                        .iter()
                        .map(|a| expr_type(a, vars, map, namespaces, struct_types))
                        .collect::<Option<Vec<_>>>()
                        .ok_or_else(|| {
                            CliError::ty(format!("no se pueden inferir tipos para {}(...)", name))
                        })?;
                    let exact_matches = variants
                        .iter()
                        .filter(|(_, params, _, _)| {
                            params == &arg_types
                                && arguments_match_variant(args, &arg_types, params)
                        })
                        .collect::<Vec<_>>();
                    let matches = if exact_matches.is_empty() {
                        variants
                            .iter()
                            .filter(|(_, params, _, unit_key)| {
                                (unit_key == "print" && params.is_empty())
                                    || arguments_match_variant(args, &arg_types, params)
                            })
                            .collect::<Vec<_>>()
                    } else {
                        exact_matches
                    };
                    if matches.len() != 1 {
                        return Err(CliError::ty(format!(
                            "{}: no hay variante única para ({})",
                            name,
                            arg_types
                                .iter()
                                .map(|t| format!("{:?}", t))
                                .collect::<Vec<_>>()
                                .join(", ")
                        )));
                    }
                    *name = matches[0].0.clone();
                } else if qualified.is_some() {
                    return Err(CliError::module(format!(
                        "función no importada o no disponible en el módulo: {}",
                        name
                    )));
                }
            }
            Expression::EnumInit { args, .. } => {
                for arg in args {
                    walk(arg, vars, map, namespaces, struct_types)?;
                }
            }
            Expression::BinaryOp { left, right, .. } => {
                walk(left, vars, map, namespaces, struct_types)?;
                walk(right, vars, map, namespaces, struct_types)?;
            }
            Expression::UnaryOp { operand, .. } | Expression::Cast { expr: operand, .. } => {
                walk(operand, vars, map, namespaces, struct_types)?
            }
            Expression::Assign { target, value } => {
                walk(target, vars, map, namespaces, struct_types)?;
                walk(value, vars, map, namespaces, struct_types)?;
            }
            Expression::StructInit { fields, .. } => {
                for (_, value) in fields {
                    walk(value, vars, map, namespaces, struct_types)?;
                }
            }
            Expression::FieldAccess { object, .. } => {
                walk(object, vars, map, namespaces, struct_types)?
            }
            _ => {}
        }
        Ok(())
    }
    fn statements(
        stmts: &mut [Statement],
        vars: &mut HashMap<String, Type>,
        map: &HashMap<String, Vec<(String, Vec<Type>, Option<Type>, String)>>,
        namespaces: &HashMap<
            String,
            HashMap<String, Vec<(String, Vec<Type>, Option<Type>, String)>>,
        >,
        enum_types: &HashMap<String, Vec<crate::parser::ast::EnumVariant>>,
        struct_types: &HashMap<String, Vec<crate::parser::ast::StructField>>,
    ) -> Result<(), CliError> {
        for s in stmts {
            match s {
                Statement::VarDecl(v) => {
                    if let Some(e) = &mut v.initializer {
                        walk(e, vars, map, namespaces, struct_types)?;
                    }
                    let variable_type = v.var_type.clone().or_else(|| {
                        v.initializer
                            .as_ref()
                            .and_then(|expr| expr_type(expr, vars, map, namespaces, struct_types))
                    });
                    if let Some(variable_type) = variable_type {
                        vars.insert(v.name.clone(), variable_type);
                    }
                }
                Statement::Assignment { value, .. }
                | Statement::Expression(value)
                | Statement::Return(Some(value))
                | Statement::Assert(value)
                | Statement::Panic(value) => walk(value, vars, map, namespaces, struct_types)?,
                Statement::If(s) => {
                    walk(&mut s.condition, vars, map, namespaces, struct_types)?;
                    let parent_vars = vars.clone();
                    statements(
                        &mut s.then_block,
                        vars,
                        map,
                        namespaces,
                        enum_types,
                        struct_types,
                    )?;
                    *vars = parent_vars.clone();
                    for (c, b) in &mut s.elif_blocks {
                        walk(c, vars, map, namespaces, struct_types)?;
                        statements(b, vars, map, namespaces, enum_types, struct_types)?;
                        *vars = parent_vars.clone();
                    }
                    if let Some(b) = &mut s.else_block {
                        statements(b, vars, map, namespaces, enum_types, struct_types)?;
                    }
                    *vars = parent_vars;
                }
                Statement::While(s) => {
                    walk(&mut s.condition, vars, map, namespaces, struct_types)?;
                    let parent_vars = vars.clone();
                    statements(&mut s.body, vars, map, namespaces, enum_types, struct_types)?;
                    *vars = parent_vars;
                }
                Statement::For(s) => {
                    walk(&mut s.iterator, vars, map, namespaces, struct_types)?;
                    let variable_type = expr_type(&s.iterator, vars, map, namespaces, struct_types)
                        .ok_or_else(|| {
                            CliError::ty(format!(
                                "no se puede inferir el tipo del iterador `{}`",
                                s.variable
                            ))
                        })?;
                    if let Some(end) = &mut s.range_end {
                        walk(end, vars, map, namespaces, struct_types)?;
                    }
                    let parent_vars = vars.clone();
                    vars.insert(s.variable.clone(), variable_type);
                    statements(&mut s.body, vars, map, namespaces, enum_types, struct_types)?;
                    *vars = parent_vars;
                }
                Statement::Match(s) => {
                    walk(&mut s.subject, vars, map, namespaces, struct_types)?;
                    let subject_type = expr_type(&s.subject, vars, map, namespaces, struct_types);
                    let parent_vars = vars.clone();
                    for arm in &mut s.arms {
                        *vars = parent_vars.clone();
                        match (&arm.pattern, &subject_type) {
                            (
                                Pattern::Variant {
                                    enum_name: pattern_enum,
                                    name,
                                    bindings,
                                },
                                Some(Type::Custom(enum_name)),
                            ) if pattern_enum == enum_name => {
                                if let Some(variant) =
                                    enum_types.get(enum_name).and_then(|variants| {
                                        variants.iter().find(|variant| variant.name == *name)
                                    })
                                {
                                    for (binding, field_type) in
                                        bindings.iter().zip(&variant.fields)
                                    {
                                        vars.insert(binding.clone(), field_type.clone());
                                    }
                                }
                            }
                            (Pattern::Identifier(binding), Some(ty))
                            | (Pattern::Guard(binding, _), Some(ty)) => {
                                vars.insert(binding.clone(), ty.clone());
                            }
                            _ => {}
                        }
                        if let Pattern::Guard(_, guard) = &mut arm.pattern {
                            walk(guard, vars, map, namespaces, struct_types)?;
                        }
                        walk(&mut arm.body, vars, map, namespaces, struct_types)?;
                    }
                    *vars = parent_vars;
                }
                Statement::Return(None) | Statement::Break | Statement::Continue => {}
            }
        }
        Ok(())
    }
    statements(
        &mut function.body,
        &mut types,
        public_map,
        namespaces,
        enum_types,
        struct_types,
    )
}

fn namespace_member_name(prefix: &str, unit_key: &str, symbol: &str) -> String {
    let relative = unit_key
        .strip_prefix(prefix)
        .unwrap_or(unit_key)
        .trim_start_matches('/');
    let mut segments = relative
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>();
    segments.pop();
    // `core/` es una capa de implementación, no parte del namespace público.
    if prefix == "ncgame" && segments.first() == Some(&"core") {
        segments.remove(0);
    }
    let module_path = segments.join(".");
    if module_path.is_empty() {
        symbol.to_string()
    } else {
        format!("{module_path}.{symbol}")
    }
}

fn constant_expression(constant: &ConstantDecl) -> Result<Expression, CliError> {
    let literal = match &constant.value {
        Expression::Literal(literal) => literal.clone(),
        Expression::UnaryOp {
            operator: crate::parser::ast::UnaryOperator::Neg,
            operand,
        } => match operand.as_ref() {
            Expression::Literal(Literal::Number(number)) => Literal::Number(format!("-{number}")),
            _ => {
                return Err(CliError::module(format!(
                    "la constante `{}` debe usar un literal",
                    constant.name
                )));
            }
        },
        _ => {
            return Err(CliError::module(format!(
                "la constante `{}` debe usar un literal",
                constant.name
            )));
        }
    };
    let valid = match (&constant.const_type, &literal) {
        (Type::Int | Type::I64, Literal::Number(value)) => value.parse::<i64>().is_ok(),
        (Type::I32, Literal::Number(value)) => value.parse::<i32>().is_ok(),
        (Type::U64, Literal::Number(value)) => value.parse::<u64>().is_ok(),
        (Type::U32, Literal::Number(value)) => value.parse::<u32>().is_ok(),
        (Type::Float, Literal::Number(value)) => value.parse::<f64>().is_ok(),
        (Type::Bool, Literal::Bool(_)) | (Type::String, Literal::String(_)) => true,
        _ => false,
    };
    if !valid {
        return Err(CliError::ty(format!(
            "el literal de `{}` no coincide con su tipo {:?}",
            constant.name, constant.const_type
        )));
    }
    Ok(Expression::Literal(literal))
}

fn expression_name_path(expression: &Expression) -> Option<String> {
    match expression {
        Expression::Identifier(name) => Some(name.clone()),
        Expression::FieldAccess { object, field } => {
            Some(format!("{}.{}", expression_name_path(object)?, field))
        }
        _ => None,
    }
}

fn rewrite_function_constants(
    function: &mut FunctionDecl,
    local_constants: &HashMap<String, Expression>,
    namespaces: &HashMap<String, HashMap<String, Expression>>,
) -> Result<(), CliError> {
    let mut locals = function
        .params
        .iter()
        .map(|parameter| parameter.name.clone())
        .collect::<HashSet<_>>();
    for expression in function
        .contracts
        .requires
        .iter_mut()
        .chain(function.contracts.ensures.iter_mut())
    {
        rewrite_constant_expression(expression, &locals, local_constants, namespaces, true)?;
    }
    rewrite_constant_statements(&mut function.body, &mut locals, local_constants, namespaces)
}

fn rewrite_constant_statements(
    statements: &mut [Statement],
    locals: &mut HashSet<String>,
    local_constants: &HashMap<String, Expression>,
    namespaces: &HashMap<String, HashMap<String, Expression>>,
) -> Result<(), CliError> {
    for statement in statements {
        match statement {
            Statement::VarDecl(variable) => {
                if let Some(initializer) = &mut variable.initializer {
                    rewrite_constant_expression(
                        initializer,
                        locals,
                        local_constants,
                        namespaces,
                        true,
                    )?;
                }
                locals.insert(variable.name.clone());
            }
            Statement::Assignment { target, value, .. } => {
                if local_constants.contains_key(target) {
                    return Err(CliError::ty(format!(
                        "no se puede reasignar la constante `{}`",
                        target
                    )));
                }
                rewrite_constant_expression(value, locals, local_constants, namespaces, true)?;
            }
            Statement::Expression(expression)
            | Statement::Return(Some(expression))
            | Statement::Assert(expression)
            | Statement::Panic(expression) => {
                rewrite_constant_expression(expression, locals, local_constants, namespaces, true)?;
            }
            Statement::If(statement) => {
                rewrite_constant_expression(
                    &mut statement.condition,
                    locals,
                    local_constants,
                    namespaces,
                    true,
                )?;
                let mut branch_locals = locals.clone();
                rewrite_constant_statements(
                    &mut statement.then_block,
                    &mut branch_locals,
                    local_constants,
                    namespaces,
                )?;
                for (condition, block) in &mut statement.elif_blocks {
                    rewrite_constant_expression(
                        condition,
                        locals,
                        local_constants,
                        namespaces,
                        true,
                    )?;
                    let mut branch_locals = locals.clone();
                    rewrite_constant_statements(
                        block,
                        &mut branch_locals,
                        local_constants,
                        namespaces,
                    )?;
                }
                if let Some(block) = &mut statement.else_block {
                    let mut branch_locals = locals.clone();
                    rewrite_constant_statements(
                        block,
                        &mut branch_locals,
                        local_constants,
                        namespaces,
                    )?;
                }
            }
            Statement::While(statement) => {
                rewrite_constant_expression(
                    &mut statement.condition,
                    locals,
                    local_constants,
                    namespaces,
                    true,
                )?;
                let mut loop_locals = locals.clone();
                rewrite_constant_statements(
                    &mut statement.body,
                    &mut loop_locals,
                    local_constants,
                    namespaces,
                )?;
            }
            Statement::For(statement) => {
                rewrite_constant_expression(
                    &mut statement.iterator,
                    locals,
                    local_constants,
                    namespaces,
                    true,
                )?;
                if let Some(end) = &mut statement.range_end {
                    rewrite_constant_expression(end, locals, local_constants, namespaces, true)?;
                }
                let mut loop_locals = locals.clone();
                loop_locals.insert(statement.variable.clone());
                rewrite_constant_statements(
                    &mut statement.body,
                    &mut loop_locals,
                    local_constants,
                    namespaces,
                )?;
            }
            Statement::Match(statement) => {
                rewrite_constant_expression(
                    &mut statement.subject,
                    locals,
                    local_constants,
                    namespaces,
                    true,
                )?;
                for arm in &mut statement.arms {
                    let mut arm_locals = locals.clone();
                    if let Pattern::Guard(name, guard) = &mut arm.pattern {
                        arm_locals.insert(name.clone());
                        rewrite_constant_expression(
                            guard,
                            &arm_locals,
                            local_constants,
                            namespaces,
                            true,
                        )?;
                    } else if let Pattern::Identifier(name) = &arm.pattern {
                        arm_locals.insert(name.clone());
                    } else if let Pattern::Variant { bindings, .. } = &arm.pattern {
                        arm_locals.extend(bindings.iter().cloned());
                    }
                    rewrite_constant_expression(
                        &mut arm.body,
                        &arm_locals,
                        local_constants,
                        namespaces,
                        true,
                    )?;
                }
            }
            Statement::Return(None) | Statement::Break | Statement::Continue => {}
        }
    }
    Ok(())
}

fn rewrite_constant_expression(
    expression: &mut Expression,
    locals: &HashSet<String>,
    local_constants: &HashMap<String, Expression>,
    namespaces: &HashMap<String, HashMap<String, Expression>>,
    allow_bare_constant: bool,
) -> Result<(), CliError> {
    let replacement = match expression {
        Expression::Identifier(name) if allow_bare_constant && !locals.contains(name) => {
            local_constants.get(name).cloned()
        }
        Expression::FieldAccess { .. } => expression_name_path(expression).and_then(|path| {
            let (alias, member) = path.split_once('.')?;
            namespaces.get(alias)?.get(member).cloned()
        }),
        _ => None,
    };
    if let Some(replacement) = replacement {
        *expression = replacement;
        return Ok(());
    }

    match expression {
        Expression::FunctionCall { args, .. } => {
            for argument in args {
                rewrite_constant_expression(argument, locals, local_constants, namespaces, true)?;
            }
        }
        Expression::BinaryOp { left, right, .. } => {
            rewrite_constant_expression(left, locals, local_constants, namespaces, true)?;
            rewrite_constant_expression(right, locals, local_constants, namespaces, true)?;
        }
        Expression::UnaryOp { operand, .. } | Expression::Cast { expr: operand, .. } => {
            rewrite_constant_expression(operand, locals, local_constants, namespaces, true)?;
        }
        Expression::StructInit { fields, .. } => {
            for (_, value) in fields {
                rewrite_constant_expression(value, locals, local_constants, namespaces, true)?;
            }
        }
        Expression::EnumInit { args, .. } => {
            for argument in args {
                rewrite_constant_expression(argument, locals, local_constants, namespaces, true)?;
            }
        }
        Expression::FieldAccess { object, .. } => {
            rewrite_constant_expression(object, locals, local_constants, namespaces, false)?;
        }
        Expression::Assign { target, value } => {
            rewrite_constant_expression(target, locals, local_constants, namespaces, true)?;
            rewrite_constant_expression(value, locals, local_constants, namespaces, true)?;
        }
        Expression::Literal(_) | Expression::Identifier(_) | Expression::Res => {}
    }
    Ok(())
}

fn rewrite_function_calls(
    function: &mut FunctionDecl,
    rewrite_name: &mut impl FnMut(&mut String) -> Result<(), CliError>,
) -> Result<(), CliError> {
    rewrite_function_calls_and_values(function, rewrite_name, &mut |_| Ok(()))
}

fn rewrite_function_calls_and_values(
    function: &mut FunctionDecl,
    rewrite_name: &mut impl FnMut(&mut String) -> Result<(), CliError>,
    rewrite_value: &mut impl FnMut(&mut Expression) -> Result<(), CliError>,
) -> Result<(), CliError> {
    for expression in function
        .contracts
        .requires
        .iter_mut()
        .chain(function.contracts.ensures.iter_mut())
    {
        rewrite_expression_calls_and_values(expression, rewrite_name, rewrite_value)?;
    }
    for statement in &mut function.body {
        rewrite_statement_calls_and_values(statement, rewrite_name, rewrite_value)?;
    }
    Ok(())
}

fn rewrite_statement_calls_and_values(
    statement: &mut Statement,
    rewrite_name: &mut impl FnMut(&mut String) -> Result<(), CliError>,
    rewrite_value: &mut impl FnMut(&mut Expression) -> Result<(), CliError>,
) -> Result<(), CliError> {
    match statement {
        Statement::VarDecl(variable) => {
            if let Some(expression) = &mut variable.initializer {
                rewrite_expression_calls_and_values(expression, rewrite_name, rewrite_value)?;
            }
        }
        Statement::Assignment { value, .. }
        | Statement::Expression(value)
        | Statement::Return(Some(value))
        | Statement::Assert(value)
        | Statement::Panic(value) => {
            rewrite_expression_calls_and_values(value, rewrite_name, rewrite_value)?
        }
        Statement::If(statement) => {
            rewrite_expression_calls_and_values(
                &mut statement.condition,
                rewrite_name,
                rewrite_value,
            )?;
            for nested in &mut statement.then_block {
                rewrite_statement_calls_and_values(nested, rewrite_name, rewrite_value)?;
            }
            for (condition, block) in &mut statement.elif_blocks {
                rewrite_expression_calls_and_values(condition, rewrite_name, rewrite_value)?;
                for nested in block {
                    rewrite_statement_calls_and_values(nested, rewrite_name, rewrite_value)?;
                }
            }
            if let Some(block) = &mut statement.else_block {
                for nested in block {
                    rewrite_statement_calls_and_values(nested, rewrite_name, rewrite_value)?;
                }
            }
        }
        Statement::While(statement) => {
            rewrite_expression_calls_and_values(
                &mut statement.condition,
                rewrite_name,
                rewrite_value,
            )?;
            for nested in &mut statement.body {
                rewrite_statement_calls_and_values(nested, rewrite_name, rewrite_value)?;
            }
        }
        Statement::For(statement) => {
            rewrite_expression_calls_and_values(
                &mut statement.iterator,
                rewrite_name,
                rewrite_value,
            )?;
            if let Some(end) = &mut statement.range_end {
                rewrite_expression_calls_and_values(end, rewrite_name, rewrite_value)?;
            }
            for nested in &mut statement.body {
                rewrite_statement_calls_and_values(nested, rewrite_name, rewrite_value)?;
            }
        }
        Statement::Match(statement) => {
            rewrite_expression_calls_and_values(
                &mut statement.subject,
                rewrite_name,
                rewrite_value,
            )?;
            for arm in &mut statement.arms {
                if let crate::parser::ast::Pattern::Guard(_, guard) = &mut arm.pattern {
                    rewrite_expression_calls_and_values(guard, rewrite_name, rewrite_value)?;
                }
                rewrite_expression_calls_and_values(&mut arm.body, rewrite_name, rewrite_value)?;
            }
        }
        Statement::Return(None) | Statement::Break | Statement::Continue => {}
    }
    Ok(())
}

fn rewrite_expression_calls_and_values(
    expression: &mut Expression,
    rewrite_name: &mut impl FnMut(&mut String) -> Result<(), CliError>,
    rewrite_value: &mut impl FnMut(&mut Expression) -> Result<(), CliError>,
) -> Result<(), CliError> {
    rewrite_value(expression)?;
    match expression {
        Expression::FunctionCall { name, args } => {
            rewrite_name(name)?;
            for argument in args {
                rewrite_expression_calls_and_values(argument, rewrite_name, rewrite_value)?;
            }
        }
        Expression::BinaryOp { left, right, .. } => {
            rewrite_expression_calls_and_values(left, rewrite_name, rewrite_value)?;
            rewrite_expression_calls_and_values(right, rewrite_name, rewrite_value)?;
        }
        Expression::UnaryOp { operand, .. } | Expression::Cast { expr: operand, .. } => {
            rewrite_expression_calls_and_values(operand, rewrite_name, rewrite_value)?;
        }
        Expression::StructInit { fields, .. } => {
            for (_, value) in fields {
                rewrite_expression_calls_and_values(value, rewrite_name, rewrite_value)?;
            }
        }
        Expression::EnumInit { args, .. } => {
            for argument in args {
                rewrite_expression_calls_and_values(argument, rewrite_name, rewrite_value)?;
            }
        }
        Expression::FieldAccess { object, .. } => {
            rewrite_expression_calls_and_values(object, rewrite_name, rewrite_value)?;
        }
        Expression::Assign { target, value } => {
            rewrite_expression_calls_and_values(target, rewrite_name, rewrite_value)?;
            rewrite_expression_calls_and_values(value, rewrite_name, rewrite_value)?;
        }
        Expression::Literal(_) | Expression::Identifier(_) | Expression::Res => {}
    }
    Ok(())
}

fn load_config(path: &Path) -> Result<FileConfig, CliError> {
    if !path.exists() {
        return Ok(FileConfig::default());
    }
    let text = fs::read_to_string(path)
        .map_err(|e| CliError::io(format!("no se pudo leer config {}: {}", path.display(), e)))?;
    parse_simple_toml(&text)
}

fn find_project_config(input: &Path) -> Option<PathBuf> {
    let start = input.parent().unwrap_or(Path::new("."));
    start
        .ancestors()
        .map(|directory| directory.join("noa.toml"))
        .find(|candidate| candidate.is_file())
}

// Parser acotado al subconjunto TOML admitido por noa.
fn parse_simple_toml(text: &str) -> Result<FileConfig, CliError> {
    let mut cfg = FileConfig::default();
    let mut section = String::new();
    let mut dependency: Option<DependencyBuilder> = None;
    let mut binary: Option<BinaryBuilder> = None;
    let mut library: Option<LibraryBuilder> = None;
    let mut dependency_sections = HashSet::new();

    for (lineno, raw) in text.lines().enumerate() {
        let line_number = lineno + 1;
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }

        if line.starts_with('[') {
            if let Some(builder) = dependency.take() {
                push_dependency(builder, &mut cfg.build.external_libraries)?;
            }
            if let Some(builder) = binary.take() {
                cfg.bins.push(finish_binary(builder)?);
            }
            if let Some(builder) = library.take() {
                if cfg.library.is_some() {
                    return Err(CliError::config(format!(
                        "noa.toml:{}: solo se permite una tabla [lib]",
                        line_number
                    )));
                }
                cfg.library = Some(finish_library(builder)?);
            }

            if line == "[[bin]]" {
                section = "bin".to_string();
                binary = Some(BinaryBuilder {
                    line: line_number,
                    ..BinaryBuilder::default()
                });
                continue;
            }
            if line.starts_with("[[") || !line.ends_with(']') {
                return Err(CliError::config(format!(
                    "noa.toml:{}: sección inválida",
                    line_number
                )));
            }
            section = line[1..line.len() - 1].trim().to_string();
            if section == "lib" {
                library = Some(LibraryBuilder {
                    line: line_number,
                    ..LibraryBuilder::default()
                });
            }
            if let Some(section_name) = section.strip_prefix("dependencies.") {
                if section_name.is_empty() || !dependency_sections.insert(section_name.to_string())
                {
                    return Err(CliError::config(format!(
                        "noa.toml:{}: tabla de dependencia inválida o duplicada",
                        line_number
                    )));
                }
                dependency = Some(DependencyBuilder {
                    section_name: section_name.to_string(),
                    line: line_number,
                    ..DependencyBuilder::default()
                });
            }
            continue;
        }

        let (k, v) = line
            .split_once('=')
            .ok_or_else(|| CliError::config(format!("noa.toml:{}: línea inválida", line_number)))?;
        let key = k.trim();
        let raw_value = v.trim();

        if let Some(builder) = dependency.as_mut() {
            match key {
                "name" => builder.name = Some(parse_toml_string(raw_value, line_number)?),
                "version" => builder.version = Some(parse_toml_string(raw_value, line_number)?),
                "link" => builder.link = Some(parse_toml_string(raw_value, line_number)?),
                "search" => {
                    builder.search = Some(PathBuf::from(parse_toml_string(raw_value, line_number)?))
                }
                _ => {
                    return Err(CliError::config(format!(
                        "noa.toml:{}: campo desconocido '{}' en dependencia",
                        line_number, key
                    )))
                }
            }
            continue;
        }

        if let Some(builder) = binary.as_mut() {
            match key {
                "name" => builder.name = Some(parse_toml_string(raw_value, line_number)?),
                "path" => {
                    builder.path = Some(PathBuf::from(parse_toml_string(raw_value, line_number)?))
                }
                _ => set_build_config(&mut builder.build, key, raw_value, line_number)?,
            }
            continue;
        }

        if let Some(builder) = library.as_mut() {
            match key {
                "name" => builder.name = Some(parse_toml_string(raw_value, line_number)?),
                "path" => {
                    builder.path = Some(PathBuf::from(parse_toml_string(raw_value, line_number)?))
                }
                "output" => {
                    builder.output = Some(PathBuf::from(parse_toml_string(raw_value, line_number)?))
                }
                _ => set_build_config(&mut builder.build, key, raw_value, line_number)?,
            }
            continue;
        }

        let val = raw_value.trim_matches('"').to_string();
        match section.as_str() {
            "package" => match key {
                "name" => cfg.package_name = Some(parse_toml_string(raw_value, line_number)?),
                "version" => cfg.package_version = Some(parse_toml_string(raw_value, line_number)?),
                _ => {}
            },
            "build" | "commands" | "" => set_build_config(&mut cfg.build, key, &val, line_number)?,
            _ => {}
        }
    }

    if let Some(builder) = dependency {
        push_dependency(builder, &mut cfg.build.external_libraries)?;
    }
    if let Some(builder) = binary {
        cfg.bins.push(finish_binary(builder)?);
    }
    if let Some(builder) = library {
        if cfg.library.is_some() {
            return Err(CliError::config(format!(
                "noa.toml:{}: solo se permite una tabla [lib]",
                builder.line
            )));
        }
        cfg.library = Some(finish_library(builder)?);
    }
    Ok(cfg)
}

fn set_build_config(
    cfg: &mut BuildConfig,
    key: &str,
    value: &str,
    line_number: usize,
) -> Result<(), CliError> {
    let val = value.trim_matches('"');
    match key {
        "opt" => {
            cfg.opt =
                Some(val.parse::<u8>().map_err(|_| {
                    CliError::config(format!("noa.toml:{}: opt inválido", line_number))
                })?)
        }
        "nc_opt" => {
            cfg.nc_opt = Some(val.parse::<u8>().map_err(|_| {
                CliError::config(format!("noa.toml:{}: nc_opt inválido", line_number))
            })?)
        }
        "target_dir" | "output_dir" => cfg.target_dir = Some(PathBuf::from(val)),
        "output" => cfg.output = Some(PathBuf::from(val)),
        "emit_nc" => cfg.emit_nc = Some(PathBuf::from(val)),
        "emit_ll" => cfg.emit_ll = Some(PathBuf::from(val)),
        "no_verify" => cfg.no_verify = Some(parse_bool(val, line_number)?),
        "no_naodo" => cfg.no_naodo = Some(parse_bool(val, line_number)?),
        "no_sema" => cfg.no_sema = Some(parse_bool(val, line_number)?),
        "no_nc" => cfg.no_nc = Some(parse_bool(val, line_number)?),
        "no_verify_nc" => cfg.no_verify_nc = Some(parse_bool(val, line_number)?),
        "keep_temps" => cfg.keep_temps = Some(parse_bool(val, line_number)?),
        "ll_only" => cfg.ll_only = Some(parse_bool(val, line_number)?),
        _ => {}
    }
    Ok(())
}

fn finish_binary(builder: BinaryBuilder) -> Result<BinaryTarget, CliError> {
    let name = builder.name.ok_or_else(|| {
        CliError::config(format!(
            "noa.toml:{}: falta 'name' en [[bin]]",
            builder.line
        ))
    })?;
    let path = builder.path.ok_or_else(|| {
        CliError::config(format!(
            "noa.toml:{}: falta 'path' en [[bin]]",
            builder.line
        ))
    })?;
    validate_target_name(&name, builder.line)?;
    validate_target_path(&path, "bin", builder.line)?;
    Ok(BinaryTarget {
        name,
        path,
        build: builder.build,
    })
}

fn finish_library(builder: LibraryBuilder) -> Result<LibraryTarget, CliError> {
    let name = builder.name.ok_or_else(|| {
        CliError::config(format!("noa.toml:{}: falta 'name' en [lib]", builder.line))
    })?;
    let path = builder.path.ok_or_else(|| {
        CliError::config(format!("noa.toml:{}: falta 'path' en [lib]", builder.line))
    })?;
    validate_target_name(&name, builder.line)?;
    validate_target_path(&path, "lib", builder.line)?;
    Ok(LibraryTarget {
        name,
        path,
        output: builder.output,
        build: builder.build,
    })
}

fn validate_target_name(name: &str, line_number: usize) -> Result<(), CliError> {
    if name.is_empty()
        || !name.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '_' || character == '-'
        })
    {
        return Err(CliError::config(format!(
            "noa.toml:{}: nombre de target inválido '{}'",
            line_number, name
        )));
    }
    Ok(())
}

fn validate_target_path(path: &Path, target: &str, line_number: usize) -> Result<(), CliError> {
    let valid_extension = match target {
        "bin" => path
            .extension()
            .is_some_and(|ext| ext == "noa" || ext == "nc"),
        "lib" => path.extension().is_some_and(|ext| ext == "noa"),
        _ => false,
    };
    if !valid_extension {
        return Err(CliError::config(format!(
            "noa.toml:{}: la ruta de {} debe terminar en {}",
            line_number,
            target,
            if target == "bin" {
                ".noa o .nc"
            } else {
                ".noa"
            }
        )));
    }
    Ok(())
}

fn parse_toml_string(value: &str, lineno: usize) -> Result<String, CliError> {
    value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .map(str::to_string)
        .ok_or_else(|| {
            CliError::config(format!(
                "noa.toml:{}: se esperaba texto entre comillas",
                lineno
            ))
        })
}

fn push_dependency(
    builder: DependencyBuilder,
    dependencies: &mut Vec<ExternalLibrary>,
) -> Result<(), CliError> {
    let name = builder.name.ok_or_else(|| {
        CliError::config(format!(
            "noa.toml:{}: falta 'name' en dependencies.{}",
            builder.line, builder.section_name
        ))
    })?;
    let version = builder.version.ok_or_else(|| {
        CliError::config(format!(
            "noa.toml:{}: falta 'version' en dependencies.{}",
            builder.line, builder.section_name
        ))
    })?;
    let link = builder.link.ok_or_else(|| {
        CliError::config(format!(
            "noa.toml:{}: falta 'link' en dependencies.{}",
            builder.line, builder.section_name
        ))
    })?;
    if name.trim().is_empty()
        || version.trim().is_empty()
        || link.trim().is_empty()
        || link.starts_with('-')
        || link.chars().any(char::is_whitespace)
    {
        return Err(CliError::config(format!(
            "noa.toml:{}: name, version y link deben ser válidos",
            builder.line
        )));
    }

    dependencies.push(ExternalLibrary {
        name,
        version,
        link,
        search: builder.search,
    });
    Ok(())
}

fn parse_bool(v: &str, lineno: usize) -> Result<bool, CliError> {
    match v {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(CliError::config(format!(
            "noa.toml:{}: bool inválido (usa true/false)",
            lineno
        ))),
    }
}

fn optimize_nc(nc: &str, level: u8) -> String {
    if level == 0 {
        return nc.to_string();
    }
    let mut out: Vec<String> = Vec::new();
    for line in nc.lines() {
        let trimmed = line.trim();
        // O1+: elimina líneas vacías redundantes (manteniendo una sola)
        if level >= 1 {
            if trimmed.is_empty() {
                if out.last().map(|l| l.trim().is_empty()).unwrap_or(true) {
                    continue;
                }
                out.push(String::new());
                continue;
            }
        }
        // O2+: elimina comentarios de debug si aparecieran
        if level >= 2 && trimmed.starts_with("; debug") {
            continue;
        }
        out.push(line.to_string());
    }
    // O3+: compacta saltos a etiquetas inmediatas (patrón simple)
    if level >= 3 {
        let mut compact: Vec<String> = Vec::new();
        let mut i = 0;
        while i < out.len() {
            if i + 1 < out.len() {
                let a = out[i].trim();
                let b = out[i + 1].trim();
                // Formato real de to_text(): "jump etiqueta" seguido de "etiqueta:"
                if let Some(target) = a.strip_prefix("jump ") {
                    let target = target.trim();
                    let label = b.strip_suffix(':').unwrap_or("");
                    if !target.is_empty() && target == label && !b.contains(' ') {
                        // salto a la etiqueta inmediata: se puede omitir (caída natural)
                        i += 1;
                        continue;
                    }
                }
            }
            compact.push(out[i].clone());
            i += 1;
        }
        return compact.join("\n") + "\n";
    }
    out.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::{
        parse_build_like_args, parse_simple_toml, resolve_local_imports,
        resolve_standard_library_imports, resolve_standard_library_imports_from,
    };
    use crate::lexer::Lexer;
    use crate::parser::ast::{Declaration, Expression, Literal, ModuleItem, Statement};
    use crate::parser::Parser;
    use std::path::PathBuf;

    fn temp_lib() -> PathBuf {
        let unique = format!(
            "noa-lib-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let path = std::env::temp_dir().join(unique);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn resolve_in(
        root: &std::path::Path,
        source: &str,
    ) -> Result<crate::parser::ast::Program, super::CliError> {
        let mut parser = Parser::new(Lexer::new(source));
        resolve_standard_library_imports_from(parser.parse_program().unwrap(), root)
            .map(|result| result.0)
    }

    fn resolve_local_at(
        input: &std::path::Path,
        source: &str,
    ) -> Result<crate::parser::ast::Program, super::CliError> {
        std::fs::write(input, source).unwrap();
        let mut parser = Parser::new(Lexer::new(source));
        resolve_local_imports(parser.parse_program().unwrap(), input)
    }

    fn resolve_local_in(
        root: &std::path::Path,
        source: &str,
    ) -> Result<crate::parser::ast::Program, super::CliError> {
        resolve_local_at(&root.join("main.noa"), source)
    }

    #[test]
    fn local_imports_expand_relative_modules_and_reject_cycles() {
        let root = temp_lib();
        std::fs::create_dir(root.join("src")).unwrap();
        std::fs::write(
            root.join("src/lexer.noa"),
            "fn next_token() -> i64 { return 1; }",
        )
        .unwrap();
        std::fs::write(
            root.join("src/parser.noa"),
            "import lexer; fn parse() -> i64 { return next_token(); }",
        )
        .unwrap();
        let program = resolve_local_in(
            &root,
            "import src::parser; fn main() { var token: i64 = parse(); }",
        )
        .unwrap();
        let names = program
            .items
            .iter()
            .filter_map(|item| match item {
                ModuleItem::Declaration(Declaration::Function(function)) => {
                    Some(function.name.as_str())
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert!(names.contains(&"next_token"));
        assert!(names.contains(&"parse"));
        assert!(names.contains(&"main"));

        std::fs::write(
            root.join("src/lexer.noa"),
            "import parser; fn next_token() {}",
        )
        .unwrap();
        let error = resolve_local_in(&root, "import src::parser; fn main() {}").unwrap_err();
        assert!(error.message.contains("ciclo de imports locales"));

        std::fs::write(root.join("src/parser.noa"), "import main; fn parse() {}").unwrap();
        let error = resolve_local_at(&root.join("src/main.noa"), "import parser; fn main() {}")
            .unwrap_err();
        assert!(error.message.contains("ciclo de imports locales"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn local_imports_cannot_escape_project_through_symlinks() {
        use std::os::unix::fs::symlink;

        let outer = temp_lib();
        let root = outer.join("project");
        std::fs::create_dir(&root).unwrap();
        let outside = outer.join("outside.noa");
        std::fs::write(&outside, "fn outside() {}").unwrap();
        symlink(&outside, root.join("escape.noa")).unwrap();
        let error = resolve_local_in(&root, "import escape; fn main() {}").unwrap_err();
        assert!(error.message.contains("sale del directorio del proyecto"));
        std::fs::remove_dir_all(outer).unwrap();
    }

    fn resolve_full_in(
        root: &std::path::Path,
        source: &str,
    ) -> Result<(crate::parser::ast::Program, Vec<PathBuf>, Vec<String>), super::CliError> {
        let mut parser = Parser::new(Lexer::new(source));
        resolve_standard_library_imports_from(parser.parse_program().unwrap(), root)
    }

    #[test]
    fn no_lib_import_is_injected_implicitly() {
        let mut parser = Parser::new(Lexer::new("fn main() {}"));
        let (program, links, libraries) =
            resolve_standard_library_imports(parser.parse_program().unwrap()).unwrap();
        assert_eq!(program.items.len(), 1);
        assert!(links.is_empty() && libraries.is_empty());
    }

    #[test]
    fn lib_import_resolves_overloads_and_nested_calls() {
        let source = r#"import Lib::Str; import Lib::Int; import Lib::abs; import Lib::print;
fn main() { print(Str(abs(Int("-7")))); }"#;
        let mut parser = Parser::new(Lexer::new(source));
        let (program, _links, libraries) =
            resolve_standard_library_imports(parser.parse_program().unwrap()).unwrap();
        assert!(libraries.is_empty());
        assert!(program.items.iter().any(|item| matches!(item, ModuleItem::Declaration(Declaration::Function(f)) if f.name == "__noa_lib_Str_i64")));
    }

    #[test]
    fn sys_library_module_is_resolved() {
        let mut parser = Parser::new(Lexer::new("import Lib::sys; fn main() {}"));
        let (program, libraries, _) =
            resolve_standard_library_imports(parser.parse_program().unwrap()).unwrap();
        assert!(libraries.iter().any(|path| path.ends_with("sys/_sys.c")));
        assert!(program.items.iter().any(|item| matches!(item, ModuleItem::Declaration(Declaration::Function(f)) if f.name == "__noa_lib_sys__mod__pid")));
    }

    #[test]
    fn ncgame_resolves_nested_calls_constants_and_driver_linkage() {
        let lib_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lib");
        let source = r#"import Lib::ncgame;
fn main() {
    var started: i64 = ncgame.display.init("test", 320, 200);
    var up: i64 = ncgame.key.K_UP;
}"#;
        let (program, sources, libraries) = resolve_full_in(&lib_root, source).unwrap();
        assert!(sources
            .iter()
            .any(|path| path.ends_with("ncgame/driver/_ncgame.c")));
        assert!(libraries.contains(&"SDL2_image".to_string()));
        assert!(libraries.contains(&"SDL2".to_string()));

        let main = program
            .items
            .iter()
            .find_map(|item| match item {
                ModuleItem::Declaration(Declaration::Function(function))
                    if function.name == "main" =>
                {
                    Some(function)
                }
                _ => None,
            })
            .unwrap();
        assert!(matches!(
            &main.body[0],
            Statement::VarDecl(variable)
                if matches!(
                    &variable.initializer,
                    Some(Expression::FunctionCall { name, .. })
                        if name == "__noa_lib_ncgame__core__display__init"
                )
        ));
        assert!(matches!(
            &main.body[1],
            Statement::VarDecl(variable)
                if matches!(
                    &variable.initializer,
                    Some(Expression::Literal(Literal::Number(value))) if value == "82"
                )
        ));
    }

    #[test]
    fn lib_private_helpers_are_mangled_per_file() {
        let root = temp_lib();
        std::fs::write(
            root.join("First.noa"),
            "fn helper() -> i64 { return 1; } pub fn First() -> i64 { return helper(); }",
        )
        .unwrap();
        std::fs::write(
            root.join("Second.noa"),
            "fn helper() -> i64 { return 2; } pub fn Second() -> i64 { return helper(); }",
        )
        .unwrap();
        let program = resolve_in(
            &root,
            "import Lib::First; import Lib::Second; fn main() { First(); Second(); }",
        )
        .unwrap();
        let names = program
            .items
            .iter()
            .filter_map(|item| match item {
                ModuleItem::Declaration(Declaration::Function(f)) => Some(f.name.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert!(names.contains(&"__noa_lib_First__helper"));
        assert!(names.contains(&"__noa_lib_Second__helper"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn lib_rejects_multiple_public_functions_and_cycles() {
        let root = temp_lib();
        std::fs::write(root.join("Pair.noa"), "pub fn Pair() {} pub fn Other() {}").unwrap();
        assert!(resolve_in(&root, "import Lib::Pair; fn main() {}")
            .unwrap_err()
            .message
            .contains("exactamente una"));
        std::fs::remove_file(root.join("Pair.noa")).unwrap();
        std::fs::write(root.join("One.noa"), "import Lib::Two; pub fn One() {}").unwrap();
        std::fs::write(root.join("Two.noa"), "import Lib::One; pub fn Two() {}").unwrap();
        assert!(resolve_in(&root, "import Lib::One; fn main() {}")
            .unwrap_err()
            .message
            .contains("ciclo"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn lib_rejects_conflicting_extern_signatures() {
        let root = temp_lib();
        std::fs::write(
            root.join("First.noa"),
            "extern \"C\" fn shared(value: i64); pub fn First() {}",
        )
        .unwrap();
        std::fs::write(
            root.join("Second.noa"),
            "extern \"C\" fn shared(value: float); pub fn Second() {}",
        )
        .unwrap();
        let error =
            resolve_in(&root, "import Lib::First; import Lib::Second; fn main() {}").unwrap_err();
        assert!(error.message.contains("conflicto de firma extern"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_mod_exports_multiple_functions_and_reexports() {
        let root = temp_lib();
        std::fs::create_dir_all(root.join("pkg")).unwrap();
        std::fs::write(
            root.join("base_fn.noa"),
            "pub fn base_fn() -> i64 { return 42; }",
        )
        .unwrap();
        std::fs::write(
            root.join("pkg/mod.noa"),
            "import Lib::base_fn; pub fn alpha() -> i64 { return 1; } pub fn beta() -> i64 { return base_fn(); }",
        )
        .unwrap();
        let program = resolve_in(
            &root,
            "import Lib::pkg; fn main() { alpha(); beta(); base_fn(); }",
        )
        .unwrap();
        let names = program
            .items
            .iter()
            .filter_map(|item| match item {
                ModuleItem::Declaration(Declaration::Function(f)) => Some(f.name.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert!(names.contains(&"__noa_lib_pkg__mod__alpha"));
        assert!(names.contains(&"__noa_lib_pkg__mod__beta"));
        assert!(names.contains(&"__noa_lib_base_fn"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_without_mod_is_rejected() {
        let root = temp_lib();
        std::fs::create_dir_all(root.join("pkg")).unwrap();
        std::fs::write(root.join("pkg/other.noa"), "pub fn Other() {}").unwrap();
        let error = resolve_in(&root, "import Lib::pkg; fn main() {}").unwrap_err();
        assert!(error.message.contains("mod.noa"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn ambiguous_file_and_package_is_rejected() {
        let root = temp_lib();
        std::fs::create_dir_all(root.join("foo")).unwrap();
        std::fs::write(root.join("foo.noa"), "pub fn Foo() {}").unwrap();
        std::fs::write(root.join("foo/mod.noa"), "pub fn Foo() {}").unwrap();
        let error = resolve_in(&root, "import Lib::foo; fn main() {}").unwrap_err();
        assert!(error.message.contains("ambiguo"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn package_c_files_are_linked_and_math_links_libm() {
        let root = temp_lib();
        std::fs::create_dir_all(root.join("pkg")).unwrap();
        std::fs::write(root.join("pkg/mod.noa"), "pub fn Pkg() {}").unwrap();
        std::fs::write(
            root.join("pkg/helper.c"),
            "int pkg_helper(void) { return 0; }",
        )
        .unwrap();
        std::fs::create_dir_all(root.join("math")).unwrap();
        std::fs::write(root.join("math/mod.noa"), "pub fn Math() {}").unwrap();

        let (_program, links, libraries) = resolve_full_in(
            &root,
            "import Lib::pkg; import Lib::math; fn main() { Pkg(); Math(); }",
        )
        .unwrap();
        assert!(links.iter().any(|path| path.ends_with("pkg/helper.c")));
        assert_eq!(libraries, vec!["m".to_string()]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn variant_request_resolves_the_whole_family() {
        let root = temp_lib();
        std::fs::write(
            root.join("Base2.noa"),
            "pub fn Base2(v: i64) -> i64 { return v; }",
        )
        .unwrap();
        std::fs::write(
            root.join("Base2_x.noa"),
            "pub fn Base2(v: string) -> i64 { return 0; }",
        )
        .unwrap();
        let program = resolve_in(&root, "import Lib::Base2_x; fn main() { Base2(1); }").unwrap();
        let names = program
            .items
            .iter()
            .filter_map(|item| match item {
                ModuleItem::Declaration(Declaration::Function(f)) => Some(f.name.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert!(names.contains(&"__noa_lib_Base2"));
        assert!(names.contains(&"__noa_lib_Base2_x"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn duplicate_public_signature_can_be_selected_by_namespace() {
        let root = temp_lib();
        std::fs::write(root.join("dup.noa"), "pub fn dup(v: i64) {}").unwrap();
        std::fs::create_dir_all(root.join("pkg")).unwrap();
        std::fs::write(root.join("pkg/mod.noa"), "pub fn dup(v: i64) {}").unwrap();
        resolve_in(
            &root,
            "import Lib::dup; import Lib::pkg; fn main() { dup.dup(1); pkg.dup(1); }",
        )
        .unwrap();
        let error = resolve_in(
            &root,
            "import Lib::dup; import Lib::pkg; fn main() { dup(1); }",
        )
        .unwrap_err();
        assert!(error.message.contains("no hay variante única"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn duplicate_public_signature_in_one_family_is_rejected() {
        let root = temp_lib();
        std::fs::write(root.join("dup.noa"), "pub fn dup(v: i64) {}").unwrap();
        std::fs::write(root.join("dup_i64.noa"), "pub fn dup(v: i64) {}").unwrap();
        let error = resolve_in(&root, "import Lib::dup; fn main() {}").unwrap_err();
        assert!(error.message.contains("definida dos veces"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn user_cannot_call_private_helper() {
        let root = temp_lib();
        std::fs::write(
            root.join("Thing.noa"),
            "fn secret() -> i64 { return 1; } pub fn Thing() -> i64 { return secret(); }",
        )
        .unwrap();
        let error = resolve_in(&root, "import Lib::Thing; fn main() { secret(); }").unwrap_err();
        assert!(error.message.contains("privada"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn noa_toml_reads_external_library_link_metadata() {
        let config = parse_simple_toml(
            r#"
[build]
opt = 2
target_dir = "artifacts"
output = "../bin/tool"

[dependencies.zlib]
name = "zlib"
version = "1.3.1"
link = "z"
search = "vendor/lib"
"#,
        )
        .unwrap();

        assert_eq!(config.build.opt, Some(2));
        assert_eq!(config.build.target_dir, Some(PathBuf::from("artifacts")));
        assert_eq!(config.build.output, Some(PathBuf::from("../bin/tool")));
        assert_eq!(config.build.external_libraries.len(), 1);
        assert_eq!(config.build.external_libraries[0].name, "zlib");
        assert_eq!(config.build.external_libraries[0].version, "1.3.1");
        assert_eq!(config.build.external_libraries[0].link, "z");
        assert_eq!(
            config.build.external_libraries[0].search,
            Some(PathBuf::from("vendor/lib"))
        );
    }

    #[test]
    fn build_paths_are_relative_to_config_and_cli_output_takes_precedence() {
        let unique = format!(
            "noa-config-path-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let config_dir = std::env::temp_dir().join(unique);
        std::fs::create_dir_all(&config_dir).unwrap();
        let config_path = config_dir.join("noa.toml");
        std::fs::write(
            &config_path,
            "[build]\ntarget_dir = \"artifacts\"\noutput = \"../bin/tool\"\n",
        )
        .unwrap();

        let args = vec![
            "program.noa".to_string(),
            "--config".to_string(),
            config_path.to_string_lossy().into_owned(),
        ];
        let options = parse_build_like_args(&args, false).unwrap();
        assert_eq!(options.target_dir, config_dir.join("artifacts"));
        assert_eq!(options.output, Some(config_dir.join("../bin/tool")));

        let mut args_with_override = args;
        args_with_override.extend(["-o".to_string(), "custom-bin".to_string()]);
        let options = parse_build_like_args(&args_with_override, false).unwrap();
        assert_eq!(options.output, Some(PathBuf::from("custom-bin")));

        std::fs::remove_dir_all(config_dir).unwrap();
    }

    #[test]
    fn discovers_the_nearest_project_manifest_from_the_source_path() {
        let project = temp_lib();
        let nested = project.join("examples").join("app");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(
            project.join("noa.toml"),
            "[build]\ntarget_dir = \"root-target\"\n",
        )
        .unwrap();
        std::fs::write(
            nested.join("noa.toml"),
            "[build]\ntarget_dir = \"target\"\n",
        )
        .unwrap();

        let args = vec![nested.join("main.noa").to_string_lossy().into_owned()];
        let options = parse_build_like_args(&args, false).unwrap();
        assert_eq!(options.target_dir, nested.join("target"));

        std::fs::remove_dir_all(project).unwrap();
    }

    #[test]
    fn nested_user_function_call_resolves_variant_types() {
        let source = r#"import Lib::Str; import Lib::print;
fn doble(n: i64) -> i64 { return n * 2; }
fn main() { print(Str(doble(21))); }"#;
        let mut parser = Parser::new(Lexer::new(source));
        let (program, _links, _libs) =
            resolve_standard_library_imports(parser.parse_program().unwrap()).unwrap();
        // Str(i64) debe resolverse a la variante i64 pese a que el argumento
        // es una llamada a función del usuario (antes: "no se pueden inferir tipos").
        assert!(program.items.iter().any(|item| matches!(item, ModuleItem::Declaration(Declaration::Function(f)) if f.name == "__noa_lib_Str_i64")));
    }

    #[test]
    fn optimize_nc_o3_removes_jump_to_next_label() {
        let nc = "func f() -> i64\n  jump end_0\nend_0:\n  return r0\nend\n";
        let optimized = super::optimize_nc(nc, 3);
        assert!(
            !optimized.contains("jump end_0"),
            "el jump inmediato debe compactarse: {optimized}"
        );
        assert!(optimized.contains("end_0:"));
        // Sin optimizar el jump se conserva
        let plain = super::optimize_nc(nc, 0);
        assert!(plain.contains("jump end_0"));
    }
}
