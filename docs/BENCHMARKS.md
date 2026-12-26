# Geometry benchmark record

Measured on 2026-12-25 using release builds on a shared Windows x86-64 Intel Core i9-13900KF,
Rust 1.95.0. Baseline [ee23c0c](https://github.com/tonewright/contour/commit/ee23c0c95d93a7692081a8148b5bc6661da62195)
and the reviewed implementation used the same [harness](../tools/measure/src/main.rs) and measurement lockfile.

## Results

Median microseconds per operation. Lower is faster. Compare each pair of columns within its own run.
The eight-worker run used process affinity mask `0x5555` and the single-worker run used `0x1000`.
Worker count affects Rayon calls. Other differences between runs reflect CPU scheduling and system load.

| Operation | Baseline, 8 | Reviewed, 8 | Baseline, 1 | Reviewed, 1 |
| --- | ---: | ---: | ---: | ---: |
| Select 8 of 8 | 0.0248 | 0.0233 | 0.0399 | 0.0389 |
| Pack 8 weights | 0.1479 | 0.0891 | 0.2186 | 0.1180 |
| Select 8 of 512 | 205.34 | 12.14 | 318.56 | 21.75 |
| Smooth 64 points, three passes | 23.10 | 14.37 | 102.06 | 24.90 |
| Smooth 576 points, three passes | 166.23 | 157.08 | 397.68 | 391.22 |
| Build a 19,602-triangle index, including input clone | 3,497.20 | 3,362.37 | 5,497.87 | 4,750.23 |
| Radius 40 query on a flat grid | 490.80 | 24.55 | 596.10 | 43.05 |
| One brush stroke including setup | 2,220.74 | 1,176.34 | 3,895.68 | 1,726.16 |
| Compute normals on 10,000 vertices | 98.30 | 90.25 | 135.22 | 121.61 |
| Sample a prepared brush | — | 2.94 | — | 3.72 |

The clearest improvements are the large influence list and the flat-grid query. Most skinning
inputs have far fewer than 512 influences. The 8-to-8 selection path changed little. Normal
generation, medium smoothing and tree construction varied across runs, so small differences on
these workloads are inconclusive. The prepared brush excludes graph construction and returns
borrowed hits. It pays off only while the surface stays fixed.

## Reproduce

From a checkout with the baseline commit available, run the following.

```sh
cargo run --release --locked --manifest-path tools/measure/Cargo.toml
python tools/compare.py
```

The first command measures the working checkout. The second takes the library code from each
revision and uses the current workspace manifest, toolchain, harness and measurement lockfile
for both. This isolates code changes from dependency updates. It alternates which build runs
first over five trials and saves individual timings to `target/measurements/`.
It defaults to eight Rayon workers. Set `RAYON_NUM_THREADS=1` for the second configuration.
Set CPU affinity externally if needed. The script leaves machine scheduling policy unchanged.

Each trial warms each operation once, times 11 batches and reports the median per-call time.
The table takes the median of those five trial medians. Inputs are deterministic. Results pass
through `black_box`. The benchmark includes result allocation and destruction when the API owns
the result. Construction outside the timed closure is excluded.

## Fixtures and limits

- Influence lists use a permutation of distinct IDs and a repeating sequence of positive weights.
  Output capacity is reused. The byte test uses eight entries.
- Smoothing uses triangulated 8×8 and 24×24 grids with four alternating bone IDs.
- The 100×100 grid has unit spacing. The radius query uses side 1 at the centre.
  Brush samples start at vertex 5050 with radius 6. The normals test has no split vertices.
- Measurements cover CPU kernels on synthetic data. They exclude Blender, application I/O,
  rendering, model loading and end-to-end latency. CI stores timing artifacts without a speed gate.

## Bounded operations

Measured 2026-12-26 on Windows x86-64, Intel Core i9-13900KF, Rust 1.95.0.
Run the [synthetic benchmark](../tools/measure/examples/bounded.rs) twice with
`RAYON_NUM_THREADS` set to 1 and 8.

```sh
cargo run --release --locked --manifest-path tools/measure/Cargo.toml --example bounded
```

Times are median microseconds per call across 11 batches after warmup. Each small batch has
100 calls and each large batch has one. Heap columns show one extra warmed call with eight
workers. They count allocations including resizes and the peak additional live bytes requested
from Rust's global allocator. Resizes replace the old size. The count excludes input fixtures,
thread stacks, allocator overhead and any process memory outside this allocator.

| Grid | Operation | 1 worker (µs) | 8 workers (µs) | Peak bytes | Allocations |
| --- | --- | ---: | ---: | ---: | ---: |
| 8×8 | One search per point | 11.69 | 11.67 | 0 | 0 |
| 8×8 | Two searches per point | 23.04 | 23.16 | 0 | 0 |
| 8×8 | Measure 8 pairs | 0.18 | 0.19 | 192 | 2 |
| 8×8 | Build stencil | 2.78 | 2.83 | 7,952 | 16 |
| 8×8 | Smooth 1 channel | 1.64 | 1.64 | 448 | 1 |
| 8×8 | Smooth 8 channels | 2.67 | 2.70 | 3,584 | 1 |
| 8×8 | Smooth 32 channels | 5.38 | 5.26 | 14,336 | 1 |
| 128×128 | One search per point | 5,306.10 | 4,764.80 | 0 | 0 |
| 128×128 | Two searches per point | 10,101.60 | 9,490.60 | 0 | 0 |
| 128×128 | Measure 128 pairs | 1.10 | 1.10 | 3,072 | 6 |
| 128×128 | Build stencil | 1,697.80 | 1,547.20 | 2,093,072 | 36 |
| 128×128 | Smooth 1 channel | 493.60 | 431.70 | 130,048 | 1 |
| 128×128 | Smooth 8 channels | 1,063.60 | 739.20 | 1,040,384 | 1 |
| 128×128 | Smooth 32 channels | 3,718.10 | 2,742.50 | 4,161,536 | 1 |

Each query cell has two triangles on each of two parallel sheets. One sample per cell searches
a prebuilt tree with radius 0.25. The optional second predicate excludes the first sheet.
A second search cost about 0.29 µs per point on the larger fixture. Use [two independent
queries](WORKFLOWS.md#find-a-competing-surface) until a caller profile justifies a combined
traversal. Only large smoothing calls use the worker pool.

The smoothing grid has horizontal and vertical edges, a duplicate first row of approved
split vertices and a fixed last row. Pair measurement uses zero radius. Timed smoothing
includes resetting the input and three passes at strength 0.5 on a prebuilt stencil.
Scratch space is eight bytes per active point per channel, independent of pass count.
