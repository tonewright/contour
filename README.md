# Contour

[![Check Contour](https://github.com/tonewright/contour/actions/workflows/check.yml/badge.svg?branch=main&event=push)](https://github.com/tonewright/contour/actions/workflows/check.yml)
[![License GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)
[![Rust 1.95 or later](https://img.shields.io/badge/rust-1.95%2B-orange)](Cargo.toml)

Transfer skin weights, sample a brush along mesh edges and restore detail after deformation in Rust.
Contour works on positions, triangle indices, transforms and weights in memory. Your application
handles file formats, coordinate conversion and the mapping between vertices and bones.

## Install

Contour requires Rust 1.95 or later. The seven crates share a Git revision. The API is experimental
and the first release is pending. Until the repository opens, Cargo needs read access to Contour.

Add the crates you need to `Cargo.toml`. This example pins a tested snapshot.

```toml
[dependencies]
contour-skin = { git = "https://github.com/tonewright/contour", rev = "6707ce8b314c61ce00a352901ce2e93f23624fb7" }
```

## Keep the two strongest bones

Bone 7 occurs twice. After merging, bones 7 and 3 each have weight 2. Dropping bone 9 loses
one fifth of the original weight. The remaining weights sum to one and keep their input order.

```rust
use contour_skin::{bytes, heaviest};

let mut kept = Vec::new();
let loss = heaviest([(7u16, 1.0), (3, 2.0), (7, 1.0), (9, 1.0)], 2, &mut kept);
assert_eq!(kept, [(7, 0.5), (3, 0.5)]);
assert_eq!(loss, 0.2);

let mut packed = [0; 2];
bytes(&kept, &mut packed);
assert_eq!(packed, [127, 128]);
```

For an example that projects a point onto a triangle and applies a pose, run
[the transfer example](crates/weights/examples/transfer.rs) from a checkout.

```sh
cargo run --locked -p contour-weights --example transfer
```

## Choose a crate

| Package | Use it for | Direct runtime dependencies |
| --- | --- | --- |
| [contour-math](crates/math/src/lib.rs) | Transforms, rotations, spatial queries and weld keys | None |
| [contour-skin](crates/skin/src/lib.rs) | Choosing influences, packing weights and posing vertices | None |
| [contour-falloff](crates/falloff/src/lib.rs) | Smooth brush and deformation curves | None |
| [contour-sparse](crates/sparse/src/lib.rs) | Factoring sparse positive definite systems for repeated solves | None |
| [contour-weights](crates/weights/src/lib.rs) | Welding, filling, smoothing and transferring skin weights | Math, skin, Tacet fx-hash, Rayon |
| [contour-sculpt](crates/sculpt/src/lib.rs) | Surface brush reach and pose-space editing | Math, skin, sparse, falloff, Tacet fx-hash, Rayon |
| [contour-delta-mush](crates/delta-mush/src/lib.rs) | Restoring volume after deformation | Math, sparse |

## Working with meshes

- [Validate positions, indices and attribute lengths](docs/VALIDATION.md) before calling a low-level operation.
- [Check coordinate conventions and tolerances](docs/BOUNDARIES.md) when adapting a mesh from another application.
- [Transfer weights or sample a brush](docs/WORKFLOWS.md) and decide when to rebuild a cached surface.
- [Reuse allocations and indexes](docs/PERFORMANCE.md). See the [synthetic benchmarks](docs/BENCHMARKS.md)
  and [Blender round trips](docs/INTEROPERABILITY.md) for measured results and limitations.

## Project

[Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Security](SECURITY.md) ·
[License](LICENSE) · [Agent guide](CLAUDE.md)

[Changelog](CHANGELOG.md) · [Roadmap](ROADMAP.md) · [Releases](RELEASING.md) ·
[Dependencies](docs/DEPENDENCIES.md) · [Design decisions](DECISIONS.md) · [Source history](docs/PROVENANCE.md)
