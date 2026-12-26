# Performance guide

Use the [benchmark record](BENCHMARKS.md) for timings
and [workflows](WORKFLOWS.md) for cache lifetime.

## Common workloads

| Workload | What to keep | Cost to avoid |
| --- | --- | --- |
| Per-vertex influence selection | Reusable output `Vec` | Allocating for the maximum theoretical capacity |
| Repeated brush samples | One mutable `Brush` per active search | Rewelding positions and rebuilding edges on every sample |
| Repeated surface queries | A `Triangles` index | Cloning and repartitioning corners for each point |
| Small weight edit | The previous result and changed point indices | Recomputing unchanged regions |
| Deformation with fixed constraints | A factorization or delta-mush surface | Reordering and factoring the same matrix every frame |

## Implementation choices

`heaviest` merges small lists directly into the caller's vector. At 32 distinct bones it switches
to a sorted merge with linear scratch storage. The sort includes encounter order so duplicate
weights add in the original sequence. Dropped weights accumulate from lightest to heaviest before
survivors return to encounter order. The large path takes O(n log n) time. Quantization caches up
to eight fixed-point shares on the stack.

Dense cell queries clip their bounds to occupied extents. A sparse query whose box contains more
cells than the index has keys scans a sorted range of occupied keys. Both preserve traversal order.
Construction still expands every supplied box, so use `Cells::points` when indexing a point cloud.

A brush stores contiguous adjacency, edge lengths and a chain of original vertices for each
coincident point. Each sample resets only touched distances and sorts the hit list by vertex ID.
The priority queue and hit storage retain their high-water capacity. Rebuild the brush when positions
or triangle indices change.

Whole-surface smoothing runs sequentially below 128 points. At 128 points or more, whole-surface and
incremental smoothing use Rayon with at least 64 points per batch. Masked passes
retain the larger threshold for copying selected rows. Intermediate updates read the previous
pass so output is independent of worker scheduling.

The deformation solver reuses two stretch buffers across ten smoothing passes. The local and
global iterations also reuse the rotation, edge displacement and right-hand-side buffers.

## Measuring a change

Keep the input distribution, worker count and compiler fixed. Compare output before comparing
time. Report setup and repeated operations separately, retain slower cases, and repeat noisy
measurements. The performance record includes the original eight-influence path as a control.
