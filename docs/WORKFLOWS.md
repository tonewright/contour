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
