#!/usr/bin/env python3
"""Run memory ownership probes and the explicit Base conversion smoke test."""
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NOA = Path(os.environ.get("NOA_BIN", ROOT / "target/debug/noa")).expanduser()
STATIC_PROBES = {
    "double move then read the original": "fn main() { var first: string = \"resource\"; var second: string = first; var third: string = first; }",
    "alias one argument as borrow and bmut": "fn alias(borrow left: i64, bmut right: i64) {} fn main() { var value: i64 = 1; alias(value, value); }",
}
BASE_SMOKE = '''import Lib::print; import Lib::Str; import Lib::abs; import Lib::Int;
fn main() { print(Str(abs(Int("-7")))); print("\\n"); }
'''
def run(command): return subprocess.run(command, capture_output=True, text=True)
def main():
    if not NOA.is_file():
        print(f"noa binary not found: {NOA}; build it with cargo build --bin noa", file=sys.stderr); return 2
    failures = 0
    with tempfile.TemporaryDirectory(prefix="noa-security-memory-") as temp_name:
        temp = Path(temp_name)
        config = temp / "noa.toml"
        config.write_text(f'[build]\ntarget_dir = "{temp / "target"}"\n', encoding="utf-8")
        for index, (description, source) in enumerate(STATIC_PROBES.items()):
            path = temp / f"static-{index}.noa"; path.write_text(source, encoding="utf-8")
            result = run([str(NOA), "build", str(path), "--config", str(config), "-o", str(temp / f"static-{index}")])
            passed = result.returncode != 0
            print(f"STATIC {'PASS' if passed else 'FAIL'}: {description}")
            if not passed: failures += 1
        path = temp / "base.noa"; path.write_text(BASE_SMOKE, encoding="utf-8")
        binary = temp / "base-program"
        build = run([str(NOA), "build", str(path), "--config", str(config), "-o", str(binary)])
        result = run([str(binary)]) if build.returncode == 0 else build
        passed = result.returncode == 0 and result.stdout == "7\n"
        print(f"BASE {'PASS' if passed else 'FAIL'}: explicit constructor imports and nested dispatch")
        if not passed:
            failures += 1
            print((result.stderr or result.stdout).strip())
    print(f"Security regression failures: {failures}")
    return failures
if __name__ == "__main__": sys.exit(main())
