# SPDX-FileCopyrightText: 2026 stringwright
# SPDX-License-Identifier: GPL-3.0-or-later
"""Measure production Rust line coverage with the toolchain's LLVM tools."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def output(*args):
    result = subprocess.run(args, stdout=subprocess.PIPE, text=True, encoding="utf-8")
    if result.returncode:
        print(result.stdout[-5000:])
        result.check_returncode()
    return result.stdout.strip()


root = Path(__file__).resolve().parents[1]
os.chdir(root)
host = next(line.split()[1] for line in output("rustc", "-vV").splitlines() if line.startswith("host:"))
bindir = Path(output("rustc", "--print", "sysroot")) / "lib/rustlib" / host / "bin"


def llvm(name):
    exe = shutil.which(name, path=str(bindir)) or shutil.which(name)
    if not exe:
        raise SystemExit("Install LLVM tools with rustup component add llvm-tools-preview")
    return exe


target = root / "target/coverage"
target.mkdir(parents=True, exist_ok=True)
os.environ.update(CARGO_TARGET_DIR=str(target), RUSTFLAGS="-C instrument-coverage")
with tempfile.TemporaryDirectory(dir=target) as run:
    os.environ["LLVM_PROFILE_FILE"] = str(Path(run) / "%p-%m.profraw")
    log = output("cargo", "test", "--locked", "--workspace", "--lib", "--tests", "-j", "3", "--message-format=json")
    objects = []
    for line in log.splitlines():
        if line.startswith("{"):
            item = json.loads(line)
            if item["reason"] == "compiler-artifact" and item["profile"]["test"] and item["executable"]:
                if objects:
                    objects.append("-object")
                objects.append(item["executable"])
    profile = target / "tests.profdata"
    subprocess.run([llvm("llvm-profdata"), "merge", "-sparse", *Path(run).glob("*.profraw"),
                    "-o", profile], check=True)


files = sorted(p for p in (root / "crates").glob("*/src/**/*.rs") if p.name != "tests.rs")
args = [*objects, "-instr-profile=" + str(profile), *files]
print(output(llvm("llvm-cov"), "report", *args))
report = json.loads(output(llvm("llvm-cov"), "export", "-summary-only", *args))["data"][0]
(target / "summary.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
lcov = output(llvm("llvm-cov"), "export", "-format=lcov", *args)
(target / "lines.lcov").write_text(lcov + "\n", encoding="utf-8")
measured = {Path(f["filename"]).resolve() for f in report["files"]}
# LLVM emits no functions for the skin crate root, which contains only module declarations and re-exports.
missing = {path for path in set(files) - measured if "fn " in path.read_text(encoding="utf-8")}
if missing:
    raise SystemExit(f"Missing modules in coverage report: {missing}")
percent = report["totals"]["lines"]["percent"]
if percent < 95:
    raise SystemExit(f"Line coverage fell below the 95% baseline ({percent:.2f}%)")
