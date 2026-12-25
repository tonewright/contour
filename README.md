# Contour

**Status — built · 2026-12-25.** Private Rust workspace. APIs are experimental.

Contour is a Rust workspace for geometry shared by mesh editors, scene converters and deformation tools.
It works on positions, triangles, transforms and weights supplied by the caller. A scene converter can
use just **contour-math** and **contour-skin**. Each builds with the Rust standard library alone.

The initial extraction is available on `main`. The APIs are pre-release. See the
[Blender and model library results](docs/INTEROPERABILITY.md) and the
[migration plan](ROADMAP.md) for what still belongs to each consumer.

## Start here

Run `cargo run --locked -p contour-weights --example transfer` with Rust 1.95 and
[workspace access](#try-it). The [example](crates/weights/examples/transfer.rs) validates
a triangle, transfers weights, limits a vertex to two bones, packs the result and checks its pose.

- [Use the library](docs/WORKFLOWS.md) for a one-off transfer or repeated brush strokes.
- [Validate inputs](docs/VALIDATION.md) before indexing a mesh.
- [Choose units and limits](docs/BOUNDARIES.md) for your application.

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

## Try it

The full workspace uses [Tacet](https://github.com/tonewright/tacet) at a pinned revision.
Use your existing Tonewright Git access. If Cargo needs the Git CLI, set
`CARGO_NET_GIT_FETCH_WITH_CLI=true` in your environment. CI uses the Tonewright dependency reader.

With rustup installed, run `cargo test --locked --workspace` from this checkout.
Run `cargo doc --locked --workspace --no-deps --open` for the API reference.
No host checkout, application, model library or GPU is required.

For local development with sibling checkouts, add the packages you use to the consumer manifest.

```toml
[dependencies]
contour-math = { path = "../contour/crates/math" }
contour-skin = { path = "../contour/crates/skin" }
```

Here a vertex can keep two bones. Repeated entries for bone 7 combine before selection.
The returned loss is the fraction discarded before normalization.

```rust
let mut kept = Vec::new();
let loss = contour_skin::heaviest([(7u16, 1.0), (3, 2.0), (7, 1.0), (9, 1.0)], 2, &mut kept);
assert_eq!(kept, [(7, 0.5), (3, 0.5)]);
assert_eq!(loss, 0.2);
```

For shared builds, [pin a Git revision](RELEASING.md). Check [units and limits](docs/BOUNDARIES.md)
before using the surface algorithms with another coordinate system.

## Performance

On a synthetic 100×100 mesh, a one-shot brush sample including construction took 1.18 ms.
A sample on a reused `Brush` took 2.94 µs. A wide radius query on that flat grid took
24.55 µs, down from 490.80 µs in the initial extraction. These figures come from the
eight-worker Windows run. See [measurements and limitations](docs/BENCHMARKS.md) and
[reuse guidance](docs/PERFORMANCE.md).

## Project

- [Dependencies](docs/DEPENDENCIES.md) · [Verification](CONTRIBUTING.md#verification) · [Release guide](RELEASING.md)

- [Contributing](CONTRIBUTING.md) · [AI and developer guide](CLAUDE.md) · [Code of conduct](CODE_OF_CONDUCT.md)
- [Design decisions](DECISIONS.md) · [Source history](docs/PROVENANCE.md) · [Changes](CHANGELOG.md)
- [Security reporting](SECURITY.md) · [GNU GPL version 3 or later](LICENSE)
