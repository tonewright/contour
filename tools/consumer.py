# SPDX-License-Identifier: GPL-3.0-or-later
"""Run the public examples as a downstream crate using this checkout."""
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def examples(path):
    blocks = re.findall(r"^```rust\n(.*?)^```$", path.read_text(encoding="utf-8"), re.M | re.S)
    if not blocks:
        raise SystemExit(f"No Rust examples in {path}")
    return "\n".join("{\n" + block + "}\n" for block in blocks)


def verify(project):
    readme = ROOT / "README.md"
    dependencies = re.findall(
        r'^contour-([a-z-]+) = \{ git = "https://github.com/tonewright/contour", rev = "([0-9a-f]{40})" \}$',
        readme.read_text(encoding="utf-8"), re.M,
    )
    if len({rev for _, rev in dependencies}) != 1:
        raise SystemExit("Pin the README dependencies to one full Contour revision")
    (project / "src").mkdir()
    crates = {name for name, _ in dependencies}
    for path in [readme, ROOT / "docs/WORKFLOWS.md"]:
        shutil.copyfile(ROOT / "Cargo.lock", project / "Cargo.lock")
        if path != readme:
            crates.update({"math", "sculpt"})
        manifest = '[package]\nname = "contour-consumer"\nversion = "0.0.0"\nedition = "2021"\n[workspace]\n[dependencies]\n'
        for name in sorted(crates):
            directory = json.dumps(str(ROOT / "crates" / name))
            manifest += f"contour-{name} = {{ path = {directory} }}\n"
        (project / "Cargo.toml").write_text(manifest, encoding="utf-8")
        source = "fn main() {\n" + examples(path) + "}\n"
        (project / "src/main.rs").write_text(source, encoding="utf-8")
        subprocess.run(["cargo", "run", "--offline", "--manifest-path", project / "Cargo.toml"], cwd=ROOT, check=True)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        verify(Path(folder))
