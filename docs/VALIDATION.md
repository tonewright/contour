# Validating geometry

Use these checks for indexed triangle meshes before calling Contour.

## At an import boundary

1. Limit input sizes in the host before decoding. Account for the expanded position, attribute and
   index arrays. Repeated vertices, adjacency and solver fill can cost much more than the file.
2. Convert positions and distances to a consistent working space. Preserve source vertex order.
3. Call [`contour_math::mesh::validate`](../crates/math/src/mesh.rs) on the positions and flat indices.
   Success gives you a borrowed slice of `[u32; 3]` triangles, ready for `Surface::new` in delta mush.
   Pass the flat indices to `Brush::new` or `Weighted`.
4. Check the attributes used by your operation. For skinning, resolve bone identifiers and bound the
   sum of weights. For seam transfer, supply a row of weights per referenced vertex. For a solver,
   check the units and constraints on the system.
5. Apply [the operation-specific limits](BOUNDARIES.md) and report any discarded weight to the caller.

## What the validator checks

The first error follows the order in this table. Vertex, coordinate and index offsets start at zero.

| Error | Meaning | Caller action |
| --- | --- | --- |
| `TooManyVertices` or `TooManyIndices` | A count exceeds `u32::MAX` | Partition the data before indexing |
| `IncompleteTriangle` | Flat index count has a remainder after division by three | Check primitive mode and triangulation |
| `NonFinite` | A position contains NaN or infinity | Inspect the reported vertex and axis |
| `OutOfBounds` | A corner references a missing position | Inspect the reported index offset and value |

An empty mesh is valid. A repeated corner can arise after welding and remains valid.
Structural validation leaves winding, manifoldness, self-intersection, bone membership,
attribute lengths, unit conversion and acceptable error to the consumer. It does not impose
a memory or time budget. Numerical operations assume intermediates fit the chosen precision.

## Operation contracts

| Operation | Boundary behavior |
| --- | --- |
| `Near::nearest_where` and `Triangles::nearest` | Inclusive Euclidean radius. Negative and NaN radii match nothing. Ties prefer the lower original index. |
| `Cells::within` | Use the same positive finite cell size and point order used for indexing. Queries skip unoccupied space. |
| `Cells::new` | Bound the total item-to-cell assignments to a practical size below 2³². A single large box can cover many cells. |
| `Brush::sample` | Invalid centre gives no hits. Zero includes coincident vertices. Infinite reach stays on the connected component. |
| `Cholesky::factor` | Supply the lower triangle. Repeated entries add. Failure to factor returns `None`. |
| `Cholesky::solve` | Supply exactly one three-component row per matrix row. |
| Delta mush | Keep the original vertex count for positions and fields. Inconsistent lengths panic. The low-level constructor skips invalid and collapsed triangles. |
| `seam::Surface` | Missing normals cannot establish facing. Weight rows must cover the queried corners before reading weights. |

## Explicit contacts and smoothing

- `bounded::contacts` checks a finite, nonnegative radius, both indices of each pair and
  finite coordinates for eligible distinct endpoints. Predicates receive valid indices.
- `bounded::Stencil::new` takes one edit flag per vertex. It rejects invalid indices and
  seam links between distinct vertices when either is fixed. Self-links have no effect.
- `smooth` checks positive channel count, exact buffer length and finite strength in
  `[0, 1]` before any write, even for zero iterations. Supply finite scalar values with
  finite intermediate sums. The stencil does no per-value validation.

## Upgrading from the initial extraction

The checked helper is optional. Existing direct calls retain their signatures. A query exactly at
a rounded distance can now include a point that a squared-radius comparison missed. Invalid negative
radii no longer select points. A repeated triangle corner can now produce a valid segment hit.
Delta mush previously truncated mismatched fields. Validate lengths before passing them to the surface.
Callers using the low-level smoothing functions must provide one mask entry per point.
