# Contributing to Contour

Read the [shared guide](CLAUDE.md), [code of conduct](https://github.com/tonewright/.github/blob/main/CODE_OF_CONDUCT.md) and
[geometry contracts](docs/BOUNDARIES.md). Report sensitive issues [privately](SECURITY.md).

Use rustup with the pinned stable toolchain and [a checkout of Contour](README.md#install). Work on one behavior at a time. Start with a synthetic
regression test in the owning package. For example, run `cargo test --locked -p contour-math weld`
to check grid rounding. Compare the old and new results for affected consumers when possible.

For a bug report, include the crate, function, units, tolerances and a minimal Rust example with
synthetic inputs. Give the revision, Rust version, OS and CPU architecture. For a slowdown, add mesh
size, thread count, build profile and timing method.

## Verification

Run the following from the root. Set `RUSTDOCFLAGS` to `-D warnings -D missing_docs` for the
documentation build. In PowerShell use `$env:RUSTDOCFLAGS = "-D warnings -D missing_docs"`.
In Bash use `export RUSTDOCFLAGS="-D warnings -D missing_docs"`.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo doc --locked --workspace --no-deps
cargo run --locked -p contour-weights --example transfer
cargo run --locked -p contour-weights --example bounded
python tools/check.py
python tools/consumer.py
```

Use Python 3.10 or later. `tools/consumer.py` builds the README and workflow examples in
a separate Cargo project against the local checkout. Run `cargo fetch --locked` first if needed.

Install [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) to check both dependency graphs.

```sh
cargo deny --locked check licenses advisories sources bans
cargo deny --locked --manifest-path tools/measure/Cargo.toml check licenses advisories sources bans
```

Install `llvm-tools-preview` with
`rustup component add llvm-tools-preview` and run `python tools/coverage.py` for instrumented
unit and integration tests. The Linux job checks at least 95% line coverage across library
source modules and reports missing modules. Dedicated test files are excluded. Open
`target/coverage/summary.json` or import `target/coverage/lines.lcov` into a coverage viewer.
Run the tests and doctests above separately.

For numerical or performance changes, also run the following.

```sh
cargo test --locked --release --workspace
cargo fmt --manifest-path tools/measure/Cargo.toml -- --check
cargo clippy --locked --manifest-path tools/measure/Cargo.toml --all-targets -- -D warnings
python tools/compare.py
cargo run --release --locked --manifest-path tools/measure/Cargo.toml --example bounded
```

Run the bounded benchmark with `RAYON_NUM_THREADS` set to 1 and 8.
The comparison needs Git history back to [the extraction baseline](docs/BENCHMARKS.md). Set `CONTOUR_CASES=10000`
to extend the generated rotation sweep. CI runs that sweep on scheduled and manual builds.
Pull requests and pushes to `main` run on Windows, macOS and Linux (x64 and ARM64).
Linux x64 also runs the optimized test suite. Linux jobs save coverage and timing artifacts.

Keep the lockfile in Git. For a dependency change, explain the need and inspect the resulting package
tree. For an optimization, record the workload, platform, baseline and numerical result. Avoid elapsed
time assertions. Keep models and benchmark captures outside the checkout.

## Review and commits

Describe the observable change, compatibility impact, test coverage and any gaps in the pull request.
Update [the changelog](CHANGELOG.md) for consumer-visible changes. Use an imperative Conventional Commit
subject under 72 characters, such as `fix(skin): preserve encounter order at the cutoff`.
Record source revisions for imports. Include the checks you ran and their results.

Contributions use [GPL-3.0-or-later](LICENSE). Preserve copyright notices and document the origin and
license of imported code in [source history](docs/PROVENANCE.md).
