# SPDX-License-Identifier: GPL-3.0-or-later
"""Compare the extraction baseline and checkout with the same Rust harness."""
from pathlib import Path
import io
import os
import shutil
import statistics
import subprocess
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
BASE = "ee23c0c95d93a7692081a8148b5bc6661da62195"
OUTPUT = ROOT / "target" / "measurements"


def build(root, baseline):
    bench = root / "tools/measure"
    extra = ["--no-default-features"] if baseline else []
    subprocess.run(["cargo", "build", "--release", "--locked", *extra], cwd=bench, check=True,
                   env={**os.environ, "CARGO_TARGET_DIR": str(bench / "target")})
    name = "contour-measure.exe" if os.name == "nt" else "contour-measure"
    return bench / "target/release" / name


def compare():
    OUTPUT.mkdir(exist_ok=True, parents=True)
    env = os.environ.copy()
    env.setdefault("RAYON_NUM_THREADS", "8")
    results = {}
    with tempfile.TemporaryDirectory(dir=OUTPUT) as tmp:
        old = Path(tmp)
        # Compare library code under identical dependency pins, even after a Tacet update.
        archive = subprocess.check_output(["git", "archive", "--format=zip", BASE, "crates"], cwd=ROOT)
        for name in ("Cargo.toml", "rust-toolchain.toml"):
            shutil.copyfile(ROOT / name, old / name)
        with zipfile.ZipFile(io.BytesIO(archive)) as files:
            files.extractall(old)
        shutil.copytree(ROOT / "tools/measure", old / "tools/measure", ignore=shutil.ignore_patterns("target"))
        programs = [build(old, True), build(ROOT, False)]
        for trial in range(5):
            for i in ([0, 1] if trial % 2 == 0 else [1, 0]):
                output = subprocess.check_output([programs[i]], cwd=ROOT, text=True, env=env)
                (OUTPUT / f"{trial}-{i}.txt").write_text(output, encoding="utf-8")
                for line in output.splitlines():
                    key, value, unit = line.rsplit(maxsplit=2)
                    assert unit == "us"
                    results.setdefault(key, [[], []])[i].append(float(value))
    print("Workload                    Base (us)   Current (us)")
    for name, (before, after) in results.items():
        base = f"{statistics.median(before):.4f}" if before else "n/a"
        print(f"{name:25} {base:>11} {statistics.median(after):14.4f}")


if __name__ == "__main__":
    compare()
