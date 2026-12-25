# Consuming and releasing Contour

The initial workspace is private and unreleased. Cargo publishing is disabled. Use the same full
Git revision for all Contour packages in a consumer. Access to the private repository is required.
For example, replace `<commit>` below with a tested 40-character commit ID.

```toml
[dependencies]
contour-math = { git = "https://github.com/tonewright/contour", rev = "<commit>" }
contour-skin = { git = "https://github.com/tonewright/contour", rev = "<commit>" }
```

Commit the consumer lockfile. Check `cargo tree -d` for duplicate versions. Run the relevant host
tests and review output differences before adopting a new revision.

For a coordinated release, review the [migration plan](ROADMAP.md), set the workspace version, update
the lockfile and date the [changelog](CHANGELOG.md). Identify changes to units, numerical behavior,
API signatures and the minimum Rust version. Run the [verification suite](CONTRIBUTING.md#verification)
and check CI on the intended commit. Create a version tag only when a release has been requested.
Verify the tag resolves to the tested commit before notifying consumers.
