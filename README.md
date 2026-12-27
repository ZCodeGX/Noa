# Noa

Noa is an experimental, statically typed programming language implemented in Rust. Its compiler translates Noa programs through the Noa Core (NC) intermediate representation to LLVM IR and then invokes Clang to produce a native executable.

The project is under active development and is not production-ready. In particular, the ownership analysis and verifier are partial; successful compilation is not a formal guarantee of memory safety or program correctness. See the [Spanish documentation](docs/README.md) for the language guide, compiler commands, library modules, and known limitations.

## Requirements

- Rust and Cargo (stable toolchain)
- Clang
- SDL2 and SDL2_ttf development libraries only when using `Lib::zgx` (the windowing module)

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

## License

Noa is distributed under the MIT License. See [LICENSE](LICENSE).
# Noa
