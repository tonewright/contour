<h1 align="center">Contour</h1>

<p align="center">Transfer skin weights, smooth seams and edit posed meshes in Rust.</p>

<p align="center">
  <a href="https://github.com/tonewright/contour/actions/workflows/check.yml"><img src="https://github.com/tonewright/contour/actions/workflows/check.yml/badge.svg?branch=main&amp;event=push" alt="Check Contour"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-1.95%2B-d9c08a?labelColor=161920" alt="Rust 1.95 or later"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-d9c08a?labelColor=161920" alt="GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#smooth-a-split-seam">Smooth a split seam</a> ·
  <a href="docs/WORKFLOWS.md">Examples</a> ·
  <a href="#performance">Performance</a> ·
  <a href="#crates">Crates</a>
</p>

A sleeve can have two vertices at the same spot along a seam. Give them different skin weights
and the seam can open when the elbow bends. Contour lets you join those vertices for smoothing
while leaving a second layer of fabric alone.

[![One smoothing pass changes the weights along a split seam from 0, 0, 0, 100, 100, 100 percent to 0, 25, 50, 50, 75, 100 percent.](docs/seam.svg)](#smooth-a-split-seam)

You can also [transfer weights from a nearby surface](docs/WORKFLOWS.md#transfer-skin-weights-to-a-point),
[sample a brush along mesh edges](docs/WORKFLOWS.md#sample-an-interactive-brush) or restore detail after
deformation. Supply positions, triangles and weights in memory. Your application handles files,
coordinate conversion and bone IDs.

## Install

Add the crates you need from [**Contour 0.2.0**](https://github.com/tonewright/contour/releases/tag/v0.2.0)
to `Cargo.toml`. Use Rust 1.95 or later. The API is experimental. Keep all Contour crates on the
same Git revision and commit your application's lockfile.

```toml
[dependencies]
contour-weights = { git = "https://github.com/tonewright/contour", rev = "e27d284bd463e72eddfbbd90c644628645e6f1f4" }
contour-skin = { git = "https://github.com/tonewright/contour", rev = "e27d284bd463e72eddfbbd90c644628645e6f1f4" }
```

[Upgrade from 0.1.0](CHANGELOG.md#upgrading-from-010) ·
[Download the offline API reference](https://github.com/tonewright/contour/releases/download/v0.2.0/contour-0.2.0-rustdoc.zip)

## Smooth a split seam

Follow the white line in the diagram. Each percentage is one bone's weight at a vertex.
The middle pair shares a position. The gap in the drawing lets you see both weights.
The squares at the ends stay fixed.

Link vertices 2 and 3. Contour averages their weights to **50%** before the first pass.
Each adjacent vertex then takes the mean of its neighbours, giving **25%** and **75%**.

<details>
<summary><strong>Try it in Rust</strong> · Smooth six vertices</summary>

Paste this inside `fn main()` in `src/main.rs` and run `cargo run`.

```rust
use contour_weights::bounded::Stencil;

let editable = [false, true, true, true, true, false];
let edges = [(0, 1), (1, 2), (3, 4), (4, 5)];
let seams = [(2, 3)];
let stencil = Stencil::new(&editable, &edges, &seams).unwrap();

let mut weights = [0., 0., 0., 1., 1., 1.];
stencil.smooth(&mut weights, 1, 1, 1.).unwrap();
println!("{weights:?}"); // [0.0, 0.25, 0.5, 0.5, 0.75, 1.0]
```

The last three arguments are the channel count, pass count and strength.
Try a strength of `0.5`. The middle pair still shares one weight, and its neighbours
move halfway to their new values. Set strength to zero to leave all six values untouched.

</details>

Use `weld::smooth` when vertices in the same [grid cell](docs/BOUNDARIES.md#surface-defaults)
should share weights. For separate layers, [measure candidate pairs](docs/BOUNDARIES.md#explicit-seam-links)
with `bounded::contacts` and give the stencil only the links you approve.

<details>
<summary><strong>Limit the influences</strong> · Keep the two strongest bones</summary>

The stencil leaves pruning to you. In this example bone 7 occurs twice. After merging, bones 7 and 3 each
have weight 2. Dropping bone 9 loses one fifth of the original weight.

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

</details>

From a checkout, run the [32-channel seam example](crates/weights/examples/bounded.rs)
or [project a point onto a triangle and pose it](crates/weights/examples/transfer.rs).

```sh
cargo run --locked -p contour-weights --example bounded
cargo run --locked -p contour-weights --example transfer
```

## Performance

| Synthetic workload on a 128 × 128 grid | 1 worker | 8 workers |
| :--- | ---: | ---: |
| Build the stencil | 1.86 ms | 1.79 ms |
| Smooth 8 channels, three passes | 1.17 ms | 0.64 ms |
| Smooth 32 channels, three passes | 4.01 ms | 2.66 ms |

Reuse the stencil while edges, seam links and edit flags stay fixed. Smoothing uses one
scratch buffer across passes. The [benchmarks](docs/BENCHMARKS.md#bounded-operations)
report medians on an Intel Core i9-13900KF and show how the timings varied under load.

## Crates

| Crate | Use it to |
| :--- | :--- |
| [`contour-weights`](crates/weights/src/lib.rs) | Transfer weights, fill gaps and smooth across selected seams. |
| [`contour-skin`](crates/skin/src/lib.rs) | Select influences, pack weights and pose vertices. |
| [`contour-sculpt`](crates/sculpt/src/lib.rs) | Sample a brush or edit a mesh in a pose. |
| [`contour-delta-mush`](crates/delta-mush/src/lib.rs) | Restore surface detail after deformation. |
| [`contour-math`](crates/math/src/lib.rs) | Transform points, fit rotations and query nearby surfaces. |
| [`contour-falloff`](crates/falloff/src/lib.rs) | Shape brush strength and deformation curves. |
| [`contour-sparse`](crates/sparse/src/lib.rs) | Factor a sparse system once for repeated solves. |

Math, skin, falloff and sparse use only the Rust standard library.
See [dependencies](docs/DEPENDENCIES.md) for the other crates.

## Project

[Input checks](docs/VALIDATION.md) · [Geometry contracts](docs/BOUNDARIES.md) ·
[Performance guide](docs/PERFORMANCE.md) · [Blender round trips](docs/INTEROPERABILITY.md)

[Changelog](CHANGELOG.md) · [Roadmap](ROADMAP.md) · [Contributing](CONTRIBUTING.md) ·
[Code of conduct](https://github.com/tonewright/.github/blob/main/CODE_OF_CONDUCT.md) · [Security](SECURITY.md) · [Source history](docs/PROVENANCE.md)

Licensed under [GPL-3.0-or-later](LICENSE).
