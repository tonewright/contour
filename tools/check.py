# SPDX-License-Identifier: GPL-3.0-or-later
"""Check repository documents, package metadata and dependency boundaries."""
from pathlib import Path
import json
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def check_packages():
    raw = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--no-deps"], cwd=ROOT, text=True
    )
    packages = json.loads(raw)["packages"]
    names = {p["name"] for p in packages}
    expected = {"math", "skin", "sparse", "falloff", "sculpt", "weights", "delta-mush"}
    require(names == {f"contour-{name}" for name in expected}, "Check the workspace package list")
    versions = {p["version"] for p in packages}
    require(len(versions) == 1, "Contour packages must agree on their workspace version")
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    for package in packages:
        name = package["name"]
        require(name in readme, f"{name} needs a README entry")
        require(package["license"] == "GPL-3.0-or-later", f"Check {name} license")
        require(package["publish"] == [], f"Check {name} publication setting")
        require(package["repository"] == "https://github.com/tonewright/contour", f"Check {name} repository")
        require(package["rust_version"] == "1.95", f"Check {name} minimum Rust version")
        for dep in package["dependencies"]:
            other = dep["name"]
            if name in {"contour-skin", "contour-math", "contour-falloff", "contour-sparse"}:
                require(dep["kind"] == "dev", f"{name} should build with std alone")
            if other in names:
                require(Path(dep["path"]).resolve().parent == ROOT / "crates", f"{name} refers outside crates")
            else:
                require(name in {"contour-weights", "contour-sculpt"} and other in {"rayon", "fx-hash"},
                        f"Review the new dependency {name} -> {other}")
                if other == "fx-hash":
                    require(re.fullmatch(r"git\+https://github\.com/tonewright/tacet\?rev=[a-f0-9]{40}", dep["source"] or ""),
                            "Pin fx-hash to a full Tacet revision")
    print(f"Checked {len(packages)} workspace packages")


def check_docs():
    count = 0
    for folder in [ROOT, ROOT / "docs", ROOT / ".github", ROOT / ".github/ISSUE_TEMPLATE"]:
        for doc in folder.glob("*.md"):
            text = doc.read_text(encoding="utf-8")
            for link in re.findall(r"\]\(([^)]+)\)", text):
                if link.startswith("https://"):
                    continue
                path, _, anchor = link.partition("#")
                target = (doc.parent / path).resolve() if path else doc
                require(target.is_relative_to(ROOT) and target.is_file(), f"{doc.name} broken link {link}")
                if anchor:
                    headings = re.findall(r"^#+ (.+)$", target.read_text(encoding="utf-8"), flags=re.M)
                    anchors = {re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-") for h in headings}
                    require(anchor in anchors, f"{doc.name} missing heading {link}")
                count += 1
    print(f"Checked {count} local documentation links")


def check_sources():
    for path in (ROOT / "crates").rglob("*.rs"):
        header = path.read_text(encoding="utf-8").splitlines()[:5]
        require("// SPDX-License-Identifier: GPL-3.0-or-later" in header, f"Missing license in {path}")
    for path in (ROOT / ".github/workflows").glob("*.yml"):
        for line in path.read_text(encoding="utf-8").splitlines():
            step = re.match(r"\s*-?\s*uses:\s*(\S+)", line)
            if step and not step[1].startswith("./"):
                require(re.search(r"@[a-f0-9]{40}$", step[1]), f"Pin {step[1]} by commit in {path}")


if __name__ == "__main__":
    check_packages()
    check_sources()
    check_docs()
