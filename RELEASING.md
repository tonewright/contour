# Releasing Contour

Contour distributes all seven crates together through Git. Cargo registry publishing is disabled.

## Prepare a revision

1. Set the workspace version in [Cargo.toml](Cargo.toml). Update both lockfiles and date the
   [changelog](CHANGELOG.md). Document any changes to tolerances, defaults, input checks,
   output order, public signatures or minimum Rust version.
2. Run the [verification commands](CONTRIBUTING.md#verification). Compare affected outputs and
   [benchmarks](docs/BENCHMARKS.md). Record the compiler, platform and worker count.
3. Review the files in the release tree, including examples, notices, [source history](docs/PROVENANCE.md)
   and the dependency licenses. Use only synthetic fixtures that can be redistributed.
4. Merge through a reviewed pull request. Confirm the successful **Check Contour** push run
   belongs to the exact commit on `main`. Run the manual workflow on that commit for the
   extended rotation tests.

## Tag and verify

1. After approval to release, create an annotated `vX.Y.Z` tag at the tested commit.
   Verify the tag resolves to that commit. Protected release tags cannot be moved or deleted.
2. Build the [README example](README.md#install) from a fresh project using the new full commit
   ID. For the first public release, repeat with an empty Cargo cache and no organization
   credentials after visibility changes. Confirm private vulnerability reporting is enabled.
3. Publish the release notes with the commit ID, Rust version, upgrade steps and known limitations.
   Update the README pin in a follow-up pull request. If a correction is needed, issue a new version.

## Adopt an update

Use the same full commit ID for every Contour crate. Commit the consumer lockfile, inspect
`cargo tree -d`, and run tests that cover the affected calls. If the consumer stores the weld
map, check the [Tacet revision](docs/DEPENDENCIES.md) as well.
