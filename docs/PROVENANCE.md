# Source history

The initial extraction imports a snapshot from
[tonewright/overtone at c06f30c32b35530fa82322230571513e02091671](https://github.com/tonewright/overtone/tree/c06f30c32b35530fa82322230571513e02091671/crates/formats).
The original files and their history remain there. Paths below are relative to `crates/formats/`.

| Source | Destination |
| --- | --- |
| `linear/src` | `crates/math/src` |
| `mesh/src/influence.rs`, `mesh/src/influence/tests.rs`, `mesh/src/pose.rs` | `crates/skin/src` under a new crate root |
| `mesh-weights/src` | `crates/weights/src` with the grid key moved to `crates/math/src/weld.rs` |
| `mesh-sculpt/src` | `crates/sculpt/src` |
| `delta-mush/src` | `crates/delta-mush/src` |
| `sparse-cholesky/src` | `crates/sparse/src` |
| `falloff/src` | `crates/falloff/src` |

Copyright 2026 stringwright. Source notices are retained. The [license text](../LICENSE) comes from
the same revision. The workspace uses `GPL-3.0-or-later`. Dependencies retain their own licenses.

## Changes during extraction

- Renamed Rust imports and packages, separated influence and pose operations from mesh decoding,
  formatted the sources and replaced references to host manuals with local documentation.
- Shared the weld key between weight transfer and delta mush. The weights module re-exports the key.
- Kept the original Tacet pin for the weld lookup and sculpt operations. The initial import briefly
  used standard maps before restoring the `FxMap` type required by Overtone's transfer cache.
- Adapted the [Cadenza dependency action](https://github.com/tonewright/cadenza/blob/6c57d292ddd0bea61741aa459cdee7e7ff82995f/.github/actions/inlay/action.yml)
  for read-only access to Tacet during CI.
- Used disjoint rows for the Jacobi rotation and direct array conversions on scalar targets.
  Added runnable math and skin examples and a test at the weld grid boundary.

For later imports, record the upstream revision, source paths, authors, license and intentional
behavior differences. Keep host fixtures and local build outputs out of this repository.

## Repository tooling

[Coverage tooling](../tools/coverage.py) adapts
[Inlay's LLVM coverage script at 7394634](https://github.com/tonewright/inlay/blob/7394634684218ec67b69f76b6e98eb8561b3eadf/tools/coverage.py)
under GPL-3.0-or-later. It measures the seven Contour packages and checks for missing modules.
