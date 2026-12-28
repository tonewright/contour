# Using Contour

These examples use synthetic data in memory.
Read [input checks](VALIDATION.md) first when the data comes from a file.

## Transfer skin weights to a point

Run the [complete example](../crates/weights/examples/transfer.rs) from the checkout.

```sh
cargo run --locked -p contour-weights --example transfer
```

The point is a quarter of the way along each axis of a right triangle. Its barycentric weights
are 0.5, 0.25 and 0.25. With two slots the lower bone ID wins the tie. The example verifies
a discarded fraction of 0.25 and packed weights of 170 and 85. Translating the second bone by
three units then lifts the point by one unit.

- Use `Surface::under` to enforce a distance limit and inspect `faces`.
- Use `weights_at` for an unrestricted nearest-point lookup. It can reach a distant piece.
- For a caller-selected capacity and a loss report, call `contour_skin::heaviest` on the original
  contributions. `Under::weights` has already been limited to eight entries. The example starts
  with three so the measured loss is complete.
- Reuse the output vector across vertices. Quantize once at the destination boundary.

## Find a competing surface

`Surface::under` reports facing on the chosen projection. For the nearest eligible face, pass
the eligibility test to `Triangles::nearest`. For a competitor, repeat the query excluding
the winning region. Both results include the original triangle ID, distance and barycentric
shares. Ties prefer the lower original ID. Handle `None` independently for each query.

```rust
use contour_math::triangles::Triangles;

let face = |z| [[0., 0., z], [1., 0., z], [0., 1., z]];
let tree = Triangles::new(vec![face(0.), face(0.125), face(0.25)]);
let regions = [0, 1, 2];
let p = [0.25, 0.25, 0.];
let eligible = |i, _| i != 0;
let first = tree.nearest(p, 0.25, eligible).unwrap();
let other = tree.nearest(p, 0.25, |i, b| eligible(i, b) && regions[i] != regions[first.triangle]).unwrap();
assert_eq!((first.triangle, other.triangle), (1, 2));
```

## Smooth approved split vertices

Run the [bounded example](../crates/weights/examples/bounded.rs) from this checkout.

```sh
cargo run --locked -p contour-weights --example bounded
```

The example uses metres. Two split corners pass the 0.001 m contact test. A coincident
third corner belongs to an excluded component. Review the contacts and pass only approved
links to the [stencil](BOUNDARIES.md#explicit-seam-links). Two fixed neighbours contribute
without changing. Each of the 32 sparse IDs gets its own scalar pass. A missing entry
contributes zero. All 32 survive until the caller requests eight with `heaviest`, which
reports a discarded fraction of 0.75.

For larger workloads, pack several IDs at once in vertex-major order. Process all blocks
before pruning. A row-local slot number can refer to different IDs on adjacent vertices.

## Sample an interactive brush

```rust
use contour_sculpt::Brush;

let positions = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]];
let indices = [0, 1, 2];
let mut brush = Brush::new(&positions, &indices);
assert_eq!(brush.sample(0, 0.5), &[(0, 1.)]);
assert_eq!(brush.sample(2, 0.5), &[(2, 1.)]);
```

Create one brush for a fixed mesh. Each sample follows edges and returns original vertex indices
in ascending order. The returned slice borrows the brush and expires before the next mutable call.
Copy it only when a consumer needs to retain hits. Rebuild the brush after changing positions or
connectivity. For a single stroke, `contour_sculpt::falloff` returns an owned vector.

## Reuse geometry across edits

| Prepared value | Reuse while | Rebuild when |
| --- | --- | --- |
| `Triangles` or `Near` | Positions and source indices stay fixed | A point moves or input order changes |
| `bounded::Stencil` | Only values or channel count change | Edit flags, edges or approved seam links change |
| `weld::Shape` | Vertex membership and edge connectivity stay fixed | A weld splits, merges or a triangle changes |
| `Cholesky` | Matrix coefficients stay fixed | A constraint or coefficient changes |
| `contour_delta_mush::Surface` | Welds, triangles and smoothing system stay fixed | The reference scale, topology or smoothing reach changes |
| `Mush` | Rest offsets and reference frames stay fixed | The rest pose changes |

`Shape::fits` checks vertex counts and index arrays only. The caller must also check weld membership.
For incremental smoothing, keep the previous result, list every changed point and call
`smoothed_near` with the same pass count. If it returns `None`, perform a full `smooth`.
For seam edits, `read_by` identifies weight rows on the mesh being edited. On the source surface,
`Surface::corners_of` identifies the rows needed for the projections. Keep the original vertex
indices in both sets of rows.

## Verify the host adapter

Use one Contour Git revision across the workspace. Check the [dependency rules](DEPENDENCIES.md).
Compare triangle order, influence IDs, packed bytes and reported loss with a known fixture.
For transforms compare positions in one coordinate system with a tolerance justified by the source
precision. Keep round-trip file and application checks in the consumer repository.
