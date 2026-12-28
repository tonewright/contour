# Geometry contracts

Contour computes geometry in memory. Callers [validate input](VALIDATION.md) and decide how to
represent the result. See the [usage examples](WORKFLOWS.md) for common adapter tasks.

| Owner | Responsibility |
| --- | --- |
| Contour | Numeric operations on points, directions, transforms, topology and influences |
| Inlay | glTF and GLB structure, accessors, binary storage and serialization |
| Blender integration | Blender data, scene conventions, names, axis conversion and round-trip metadata |
| Overtone and Timbre | Game formats, buffer layouts, palettes, device integration and application workflows |

Keep application-specific concepts in adapters. Resolve bone indices before passing them to Contour.
The byte quantizer distributes a fixed total among influences. The caller chooses the file layout,
padding, destination capacity and how to report lost weight.

## Input and units

- Use one coordinate system throughout a call. Matrices store rows and multiply column vectors.
  An affine point transform is `M p + t`. A direction or offset omits translation.
  Quaternions are unit length in `[w, x, y, z]` order.
- Supply finite positions, matching per-vertex data and valid triangle indices. Follow the individual
  API for optional normals and empty input. Bound sizes and check indices before calling. The algorithms
  use direct indexing and some internal indices are `u32`. Invalid inputs can panic.
- Supply a symmetric positive definite system to the sparse solver. Reuse its factorization when only
  the right-hand side changes.

## Influences

`contour_skin::heaviest` accepts positive finite weights. It merges repeated bones, keeps the lower
bone identifier on a tie at the cutoff and preserves first encounter order among survivors.
Supply a positive limit when you need the returned loss. With a zero limit the output is empty
and the current implementation returns zero. Use ordinary bounded weights whose sum stays finite.

`bytes` needs space for every kept entry. A nonempty normalized set sums to 255 after quantization.
An unweighted vertex remains at rest in `posed`. A missing bone transform contributes identity.
`contour_sculpt::unposed` returns `None` for a singular blend.

## Surface defaults

These values come from the original metre-scale workflows. Rescale at the boundary when physical
distances matter. None of these operations infers units.

| Operation | Current behavior |
| --- | --- |
| `contour_math::weld::near_key` | Round each axis to a grid of 1e-5 input units. Matching cells weld. |
| `contour_weights::weld::placed` | Optional rounding to 1e-6 units before welding |
| Seam transfer | Uses 0.001 input units for the close-contact threshold |
| Inline weight passes | Keep at most eight influences |
| Sculpt reach | Uses exact position keys and edge distances |

A grid cell is different from a radius test. Two close points across a cell boundary can stay separate.
Point numbers follow traversal order. Use returned maps for key lookup and sort explicitly when exporting.
The [roadmap](../ROADMAP.md) covers proposed controls for distances and influence counts.

## Explicit seam links

Use `contour_weights::bounded` when coincident vertices can belong to unrelated surfaces.
Supply candidate pairs and a component predicate. The inclusive radius uses position units.
The calculation adds the largest squared component last so permuting axes preserves the result.
It rescales extreme lengths by powers of two. The comparison uses the computed distance
without an added tolerance. Zero accepts exact coincidence.
Results retain input indices, order, orientation and duplicates.
The caller reviews these distances before deciding which points may share values.

`Stencil` treats approved seam links as transitive equality constraints. With positive strength
and at least one iteration it first averages each group in ascending vertex order. Then each
step blends the previous value with the mean of distinct adjacent groups, in order of lowest
vertex index. Strength is the fraction of that mean. A fixed endpoint contributes through
ordinary edges. Omit an edge to block that contribution. Fixed rows and isolated unlinked rows
stay bitwise unchanged. Zero iterations or zero strength also skip the initial seam average.

Channels have no built-in limit. Use a consistent channel ID per column across vertices.
The caller owns pruning, normalization and loss accounting.
