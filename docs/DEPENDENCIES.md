# Dependencies

The [root manifest](../Cargo.toml) owns package versions, the Rust version and shared dependency pins.
Only weights and sculpt need dependencies outside Contour.

- [Tacet](https://github.com/tonewright/tacet) provides `fx-hash` for the weld lookup and sculpt maps. Overtone stores the same
  `FxMap` type. Contour 0.2.0 pins [Tacet 0.2.1](https://github.com/tonewright/tacet/commit/9f21c6be231d7b249ba30eb8a24cf6a7f127d2e9).
  Use the same Git URL and revision when naming the map type in a consumer.
  The hash is for internally derived numeric keys. Never serialize hash values or depend on map order.
- **Rayon** runs independent work across points. The lockfile also contains its transitive dependencies.
  Set `RAYON_NUM_THREADS` before launching a benchmark if you need repeatable worker counts.
- **Delta mush** depends on math and sparse. Its falloff dependency is for tests only.
- **Math, skin, sparse and falloff** have no runtime dependencies outside the standard library.

Run `cargo tree --locked -e normal -p contour-skin` or substitute another package.
Tacet is public. Cargo can fetch the pinned commit without a token. [The dependency policy](../deny.toml)
checks both workspaces for disallowed licenses, sources, duplicate versions and advisories.
The [measurement tool](../tools/measure/Cargo.toml)
is an independent Cargo workspace with its own lockfile. Its dependencies stay outside library builds.

## Updating

1. Change the shared dependency in the root manifest. Check that the host expects the same revision.
2. Refresh the affected entries in both lockfiles. Review the dependency trees and license metadata.
3. Run [repository checks](../CONTRIBUTING.md#verification) and repeat the affected consumer tests.
4. Update this document and [the package checks](../tools/check.py) if the allowed dependency graph changes.
