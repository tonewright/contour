# Contour

[![Check Contour](https://github.com/tonewright/contour/actions/workflows/check.yml/badge.svg?branch=main&event=push)](https://github.com/tonewright/contour/actions/workflows/check.yml)
[![License GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)
[![Rust 1.95 or later](https://img.shields.io/badge/rust-1.95%2B-orange)](Cargo.toml)

Transfer skin weights, sample a brush along mesh edges and restore detail after deformation in Rust.
Contour works on positions, triangle indices, transforms and weights in memory. Your application
handles file formats, coordinate conversion and the mapping between vertices and bones.

## Install

Contour requires Rust 1.95 or later. All seven crates are distributed through Git.
The API is experimental. Use the same revision for every Contour crate in `Cargo.toml`.

This example pins [Contour 0.2.0](https://github.com/tonewright/contour/releases/tag/v0.2.0).

```toml
[dependencies]
contour-skin = { git = "https://github.com/tonewright/contour", rev = "e27d284bd463e72eddfbbd90c644628645e6f1f4" }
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

## Smooth a split seam

Use `weld::smooth` when nearby vertices should share a point on the weld grid.
Use `bounded::Stencil` (0.2.0) when you need explicit seam pairs, fixed boundaries
or more than eight influences. The [bounded example](crates/weights/examples/bounded.rs)
keeps a coincident panel separate and measures loss only when the caller limits 32 IDs to eight.

From a checkout containing 0.2.0, run

```sh
cargo run --locked -p contour-weights --example bounded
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
