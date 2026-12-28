# Noa

Noa is an experimental, statically typed programming language implemented in Rust. Its compiler translates Noa programs through the Noa Core (NC) intermediate representation to LLVM IR and then invokes Clang to produce a native executable.

The project is under active development and is not production-ready. In particular, the ownership analysis and verifier are partial; successful compilation is not a formal guarantee of memory safety or program correctness. See the [Spanish documentation](docs/README.md) for the language guide, compiler commands, library modules, and known limitations.

## Requirements

- Rust and Cargo (stable toolchain)
- Clang
- SDL2 and SDL2_ttf development libraries only when using `Lib::zgx` (the windowing module)

## Install from a checkout

From the repository root, install both command names with:

```sh
cargo install --path .
```

Cargo installs `noa` and `noac` in `~/.cargo/bin`; make sure that directory is
on `PATH`. The standard library is embedded in the installed executables and
extracted to the user's data directory on first use, so `NOA_LIB` is not
required.

To scaffold a Hello World project in the current directory, run `noa new`.
It creates `noa.toml` and `src/main.noa` without making a new project folder.
From a project directory, `noa build` compiles every manifest target and
`noa run` builds and runs its only binary; use `noa run --bin NAME` when there
are multiple binaries.

## Build and test

```sh
cargo build
cargo test
python3 tests/security_memory.py
```

Run a source file with:

```sh
cargo run -- run path/to/program.noa
```

The standard library is in `lib/`; its functions are loaded explicitly with `import Lib::...;`.

## Examples

Browse [examples/](examples/README.md) for programs using the standard
libraries and C FFI.

## License

Noa is distributed under the MIT License. See [LICENSE](LICENSE).
# Noa
