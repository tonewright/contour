# Changelog

## Unreleased

- `contour_weights::bounded` measures caller-selected boundary pairs and smooths
  arbitrary channel counts across approved links. Existing weld, surface and
  eight-influence defaults are unchanged. See the [example](crates/weights/examples/bounded.rs).

## 0.1.0 — 2026-12-26

This is the first Git release. All seven crates require Rust 1.95 or later and use
GPL-3.0-or-later. See [installation](README.md#install) and [source history](docs/PROVENANCE.md).

### Geometry and deformation

- `contour-math` validates indexed triangles and provides transforms, rotations, weld keys
  and spatial queries. Point and triangle searches include the distance boundary.
- `contour-skin` selects bone influences, quantizes weights to a total of 255 and applies
  linear blend skinning. Equal weights favour the lower bone ID at the cutoff.
- `contour-weights` fills missing weights, transfers them across seams and smooths
  either a complete surface or the region affected by an edit.
- `contour-sculpt` provides reusable surface brushes, pose-space edits and local shape fitting.
- `contour-delta-mush` restores surface detail after deformation.
- `contour-falloff` evaluates cubic and quintic curves. `contour-sparse` factors symmetric
  positive definite systems for repeated solves.

### Upgrading from a development revision

- Keep all crates on one Git revision. Consumers storing the weld map should match the
  [Tacet dependency](docs/DEPENDENCIES.md).
- Supply one mask entry per point for masked smoothing and preserve the original vertex
  count for delta mush. [Input validation](docs/VALIDATION.md#upgrading-from-the-initial-extraction)
  also covers changes to degenerate triangles and search radii.
- Surface passes store up to eight influences. See [geometry contracts](docs/BOUNDARIES.md)
  for units and tolerances and [benchmarks](docs/BENCHMARKS.md) for measured workloads.
