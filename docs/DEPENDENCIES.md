# Dependencies

**Status — built · 2026-12-25.** Applies to the private Git workspace and its measurement tool.

The [root manifest](../Cargo.toml) owns package versions, the Rust version and shared dependency pins.
Only weights and sculpt need dependencies outside Contour.

- **Tacet** provides `fx-hash` for the weld lookup and sculpt maps. Overtone stores the same
  `FxMap` type. Keep consumers on a matching revision while this type crosses the API boundary.
  The hash is for internally derived numeric keys. Never serialize hash values or depend on map order.
- **Rayon** runs independent work across points. The lockfile also contains its transitive dependencies.
  Set `RAYON_NUM_THREADS` before launching a benchmark if you need repeatable worker counts.
- **Delta mush** depends on math and sparse. Its falloff dependency is for tests only.
- **Math, skin, sparse and falloff** have no runtime dependencies outside the standard library.

Run `cargo tree --locked -e normal -p contour-skin` or substitute another package.
A full workspace checkout resolves the pinned Git dependency. Use the existing Tonewright Git access.
CI requests read access to Tacet for the fetch step. The [measurement tool](../tools/measure/Cargo.toml)
is an independent Cargo workspace with its own lockfile. Its dependencies stay outside library builds.

## Updating

1. Change the shared dependency in the root manifest. Check that the host expects the same revision.
2. Refresh the affected entries in both lockfiles. Review the dependency trees and license metadata.
3. Run [repository checks](../CONTRIBUTING.md#verification) and repeat the affected consumer tests.
4. Update this document and [the package checks](../tools/check.py) if the allowed dependency graph changes.
