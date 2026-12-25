# Contributing to Contour

Read the [shared guide](CLAUDE.md), [code of conduct](CODE_OF_CONDUCT.md) and
[geometry contracts](docs/BOUNDARIES.md). Report sensitive issues [privately](SECURITY.md).

Use rustup with the pinned stable toolchain and [Git access to Tacet](README.md#try-it). Work on one behavior at a time. Start with a synthetic
regression test in the owning package. For example, run `cargo test --locked -p contour-math weld`
to check grid rounding. Compare the old and new results for affected consumers when possible.

## Verification

Run the following from the root. Set `RUSTDOCFLAGS` to `-D warnings` for the documentation build.
In PowerShell use `$env:RUSTDOCFLAGS = "-D warnings"`. In Bash use `export RUSTDOCFLAGS="-D warnings"`.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo doc --locked --workspace --no-deps
```

Keep the lockfile in Git. For a dependency change, explain the need and inspect the resulting package
tree. For an optimization, record the workload, platform, baseline and numerical result. Avoid elapsed
time assertions. Keep models and benchmark captures outside the checkout.

## Review and commits

Describe the observable change, compatibility impact, test coverage and any gaps in the pull request.
Update [the changelog](CHANGELOG.md) for consumer-visible changes. Use an imperative Conventional Commit
subject under 72 characters, such as `fix(skin): preserve encounter order at the cutoff`.
Record source revisions for imports. Use `Release-note` and `Reviewed` trailers to describe actual
impact and review coverage.

Contributions use [GPL-3.0-or-later](LICENSE). Preserve copyright notices and document the origin and
license of imported code in [source history](docs/PROVENANCE.md).
