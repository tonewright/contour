# Changelog

## Unreleased

### Release preparation

- CI builds against public dependencies and verifies example code in a separate Cargo project.
- Sculpting shares exact point IDs between brush and deformation operations. Repeated solves
  reuse temporary buffers. Smoothing a full mesh skips the temporary selection mask.
- Clarified distance tests, influence limits, rounding and input requirements in the Rust API.

### Integration

- Aligned the Tacet revision with Overtone so incremental transfer can share its weld map.

### Geometry review

- Added `contour_math::mesh::validate` with indexed diagnostics and a borrowed triangle view.
- Added `contour_sculpt::Brush` for repeated strokes. The existing `falloff` function remains available.
- Repeated triangle corners project onto the remaining segment. Point and triangle searches
  include the computed boundary. Negative and NaN radii match nothing.
- Infinite brush radius stays inside the connected component. Large and sparse grid queries
  skip empty space without changing callback order.
- Seam transfer respects its declared read set and supports missing normals. Large requested
  limits no longer trigger allocations proportional to that limit.
- Delta mush rejects mismatched vertex counts and smoothing checks mask length.
  See [upgrading](docs/VALIDATION.md#upgrading-from-the-initial-extraction).
- Reduced large influence selection from quadratic to O(n log n), reused quantization work
  and reduced smoothing setup. See [measured workloads](docs/BENCHMARKS.md).
- Added the [transfer example](crates/weights/examples/transfer.rs), reproducible benchmarks,
  coverage reports, package checks and a strict documentation build.

### Initial extraction

- Extracted seven Rust packages for transforms and spatial queries, skinning, weight editing,
  sculpting, falloff, sparse solves and delta mush.
- Isolated math and skinning from file formats and application dependencies.
- Shared the weld key between weight editing and delta mush. The point lookup returned by
  `Shape::of` uses Tacet’s `FxMap` for compatibility with Overtone’s incremental transfer cache.

See [source history](docs/PROVENANCE.md) for the starting revision and [migration notes](ROADMAP.md)
for compatibility work.
