# Changelog

## 0.2.0 — 2026-12-28

### Explicit contacts and smoothing

- `contour_weights::bounded::contacts` measures eligible boundary pairs and returns
  original indices and distances in input order. The inclusive cutoff uses position
  units and gives the same result under axis permutations. Zero requires coincidence.
- `bounded::Stencil` smooths caller-sized scalar channels over explicit edges and
  approved split vertices. Fixed neighbours contribute without changing. Zero strength
  or zero iterations leaves every row intact. The caller handles pruning and normalization.
  See the [example](crates/weights/examples/bounded.rs) and [input checks](docs/VALIDATION.md#explicit-contacts-and-smoothing).

### Upgrading from 0.1.0

- All seven crates still require Rust 1.95. Existing signatures, weld rules, seam
  thresholds and inline influence limits are unchanged.
- Update direct and transitive Contour dependencies together and check `cargo tree -d`.
  `fx-hash` moved from Tacet 0.2.0 to 0.2.1. Consumers storing the `FxMap` returned by
  `weld::Shape::of` should use the [same Tacet revision](docs/DEPENDENCIES.md).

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
