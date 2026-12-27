#!/usr/bin/env python3
"""Compare cold compile/bytecode preparation and execution for one loop workload."""

import argparse
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


def find_tool(*names):
    return next((shutil.which(name) for name in names if shutil.which(name)), None)


def run_timed(command):
    start = time.perf_counter()
    result = subprocess.run(command, capture_output=True, text=True)
    elapsed = time.perf_counter() - start
    if result.returncode:
        raise RuntimeError(
            f"command failed ({result.returncode}): {' '.join(map(str, command))}\n"
            f"{result.stdout}{result.stderr}"
        )
    return elapsed, result.stdout.strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--runs", type=int, default=3, help="cold compile samples (default: 3)")
    parser.add_argument(
        "--iterations", type=int, default=100_000, help="loop iterations (default: 100000)"
    )
    args = parser.parse_args()
    if args.runs < 1 or args.iterations < 1:
        parser.error("--runs and --iterations must be positive")

    noa = os.environ.get("NOA_BIN")
    noa_path = Path(noa).expanduser() if noa else ROOT / "target/debug/noa"
    if not noa_path.is_file():
        parser.error(f"noa compiler not found at {noa_path}; run `cargo build --bin noa` first")

    tools = {
        "C": find_tool("cc", "gcc", "clang"),
        "C++": find_tool("c++", "g++", "clang++"),
        "Rust": find_tool("rustc"),
        "Python": sys.executable,
        "noa": str(noa_path),
    }

    iterations = args.iterations
    expected = str(iterations * (iterations - 1) // 2)
    sources = {
        "noa": f"""import Lib::sys;
fn main() {{
    var mut i: i64 = 0;
    var mut total: i64 = 0;
    while i < {iterations} {{
        total = total + i;
        i = i + 1;
    }};
    sys.print_i64(total);
    sys.println("");
}}
""",
        "C": f"""#include <stdint.h>
#include <stdio.h>
int main(void) {{
    int64_t total = 0;
    for (int64_t i = 0; i < {iterations}; ++i) total += i;
    printf("%lld", (long long)total);
    return 0;
}}
""",
        "C++": f"""#include <cstdint>
#include <iostream>
int main() {{
    std::int64_t total = 0;
    for (std::int64_t i = 0; i < {iterations}; ++i) total += i;
    std::cout << total;
}}
""",
        "Rust": f"""fn main() {{
    let mut total: i64 = 0;
    for i in 0..{iterations}i64 {{
        total += i;
    }}
    println!("{{}}", total);
}}
""",
        "Python": f"""total = 0
for i in range({iterations}):
    total += i
print(total)
""",
    }

    measurements = {}
    with tempfile.TemporaryDirectory(prefix="noa-language-benchmark-") as temp:
        directory = Path(temp)
        config = directory / "noa.toml"
        config.write_text(
            '[build]\ntarget_dir = "noa-target"\nno_verify = true\n',
            encoding="utf-8",
        )

        for language, tool in tools.items():
            if tool is None:
                print(f"{language}: skipped (compiler not found)")
                continue

            source_suffix = {
                "noa": ".noa",
                "C": ".c",
                "C++": ".cpp",
                "Rust": ".rs",
                "Python": ".py",
            }[language]
            source = directory / f"loop{source_suffix}"
            source.write_text(sources[language], encoding="utf-8")

            compile_times = []
            run_times = []
            for sample in range(args.runs):
                binary = directory / f"{language.lower().replace('+', 'p')}-{sample}"
                if language == "noa":
                    compile_command = [
                        tool,
                        "build",
                        str(source),
                        "--config",
                        str(config),
                        "-o",
                        str(binary),
                    ]
                    run_command = [str(binary)]
                elif language == "C":
                    compile_command = [tool, "-O0", str(source), "-o", str(binary)]
                    run_command = [str(binary)]
                elif language == "C++":
                    compile_command = [tool, "-O0", str(source), "-o", str(binary)]
                    run_command = [str(binary)]
                elif language == "Rust":
                    compile_command = [tool, str(source), "-o", str(binary)]
                    run_command = [str(binary)]
                else:
                    compile_command = [tool, "-m", "py_compile", str(source)]
                    run_command = [tool, str(source)]

                compile_elapsed, _ = run_timed(compile_command)
                run_elapsed, output = run_timed(run_command)
                if output != expected:
                    raise RuntimeError(
                        f"{language} produced {output!r}, expected {expected!r}"
                    )
                compile_times.append(compile_elapsed)
                run_times.append(run_elapsed)

            measurements[language] = (
                statistics.median(compile_times) * 1000,
                statistics.median(run_times) * 1000,
            )

    print(
        f"\nMedian milliseconds; {args.runs} runs, {iterations} loop iterations. "
        "Python compile column measures py_compile bytecode preparation."
    )
    print(f"{'Language':<10} {'Compile/prepare':>16} {'Run':>12}")
    for language, (compile_ms, run_ms) in measurements.items():
        print(f"{language:<10} {compile_ms:16.2f} {run_ms:12.2f}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError) as error:
        print(f"benchmark error: {error}", file=sys.stderr)
        sys.exit(1)
