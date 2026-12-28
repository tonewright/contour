# Geometry benchmark record

Measured on 2026-12-28 using release builds on a shared Windows x86-64 Intel Core i9-13900KF,
Rust 1.95.0. Baseline [ee23c0c](https://github.com/tonewright/contour/commit/ee23c0c95d93a7692081a8148b5bc6661da62195)
and Contour 0.2.0 used the same [harness](../tools/measure/src/main.rs) and measurement lockfile.

## Results

Median microseconds per operation. Lower is faster. Compare each pair of columns within its own run.
The eight-worker run used process affinity mask `0x5555` and the single-worker run used `0x1000`.
Worker count affects Rayon calls. Other differences between runs reflect CPU scheduling and system load.

| Operation | Baseline, 8 | 0.2.0, 8 | Baseline, 1 | 0.2.0, 1 |
| --- | ---: | ---: | ---: | ---: |
| Select 8 of 8 | 0.0231 | 0.0254 | 0.0219 | 0.0247 |
| Pack 8 weights | 0.1373 | 0.0761 | 0.1333 | 0.0730 |
| Select 8 of 512 | 201.80 | 11.95 | 190.91 | 11.33 |
| Smooth 64 points, three passes | 25.67 | 12.69 | 75.08 | 12.73 |
| Smooth 576 points, three passes | 172.49 | 160.76 | 237.97 | 240.25 |
| Build a 19,602-triangle index, including input clone | 3,303.53 | 3,182.13 | 3,198.07 | 2,989.07 |
| Radius 40 query on a flat grid | 473.90 | 25.35 | 457.65 | 24.35 |
| One brush stroke including setup | 2,380.26 | 1,199.50 | 2,184.20 | 1,095.94 |
| Compute normals on 10,000 vertices | 93.52 | 80.06 | 87.72 | 77.37 |
| Sample a prepared brush | — | 2.32 | — | 2.22 |

The extraction baseline predates the 0.1.0 release. These measurements cover the cumulative
changes since extraction. Selection from long influence lists and radius queries were faster
in both configurations. Selecting eight of eight took 2–3 ns longer per call than the
baseline. The prepared brush excludes graph construction.

The table uses the final run with lower overall host load. Parallel work was sensitive to scheduling.
For example, the 576-point control took 233.83–241.73 µs with one worker and
141.88–164.07 µs with eight in the 0.2.0 trials. Use the timings to size workloads
and repeat on an idle host before drawing conclusions about parallel speedups.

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
We repeated the comparison twice and report the median of the final five trial medians.
Inputs are deterministic. Results pass through `black_box`. The benchmark includes allocation
and destruction of owned results. Construction outside the timed closure is excluded.

## Fixtures and limits

- Influence lists use a permutation of distinct IDs and a repeating sequence of positive weights.
  Output capacity is reused. The byte test uses eight entries.
- Smoothing uses triangulated 8×8 and 24×24 grids with four alternating bone IDs.
- The 100×100 grid has unit spacing. The radius query uses side 1 at the centre.
  Brush samples start at vertex 5050 with radius 6. The normals test has no split vertices.
- Measurements cover CPU kernels on synthetic data. They exclude Blender, application I/O,
  rendering, model loading and end-to-end latency. CI stores timing artifacts without a speed gate.

## Bounded operations

Run the [synthetic benchmark](../tools/measure/examples/bounded.rs) with
`RAYON_NUM_THREADS` set to 1 and 8. CI includes both outputs in the measurements artifact.

```sh
cargo run --release --locked --manifest-path tools/measure/Cargo.toml --example bounded
```

These measurements used the same compiler, platform and CPU masks as the comparison above.
Each process warms up, then times 11 batches of 100 calls for the small grid or one call
for the large grid. The table gives the median of five process medians per worker count.

The last two columns give the highest peak live bytes and allocation counts observed in
a separate warmed call per run with eight workers. The global allocator counts resizes,
including any concurrent worker allocations. It excludes prebuilt fixtures, thread stacks
and allocator overhead. Resizing replaces the old allocation size in the byte count.

| Grid | Operation | 1 worker (µs) | 8 workers (µs) | Peak bytes | Allocations |
| --- | --- | ---: | ---: | ---: | ---: |
| 8×8 | One search per point | 12.22 | 12.12 | 0 | 0 |
| 8×8 | Two searches per point | 24.63 | 23.70 | 0 | 0 |
| 8×8 | 8 coincident pairs | 0.15 | 0.15 | 192 | 2 |
| 8×8 | 8 diagonal pairs | 0.16 | 0.16 | 192 | 2 |
| 8×8 | Build stencil | 2.96 | 2.91 | 7,952 | 16 |
| 8×8 | Smooth 1 channel | 1.67 | 1.65 | 448 | 1 |
| 8×8 | Smooth 8 channels | 3.14 | 3.05 | 3,584 | 1 |
| 8×8 | Smooth 32 channels | 5.88 | 5.47 | 14,336 | 1 |
| 128×128 | One search per point | 5,162.00 | 5,142.40 | 0 | 0 |
| 128×128 | Two searches per point | 9,867.60 | 9,924.30 | 0 | 0 |
| 128×128 | 128 coincident pairs | 0.90 | 0.80 | 3,072 | 6 |
| 128×128 | 128 diagonal pairs | 1.00 | 0.90 | 3,072 | 6 |
| 128×128 | Build stencil | 1,860.20 | 1,794.00 | 2,093,072 | 36 |
| 128×128 | Smooth 1 channel | 514.10 | 215.50 | 137,648 | 5 |
| 128×128 | Smooth 8 channels | 1,169.50 | 636.10 | 1,040,384 | 1 |
| 128×128 | Smooth 32 channels | 4,007.70 | 2,663.50 | 4,161,536 | 1 |

Each query cell has two triangles on each of two parallel sheets. One sample per cell searches
a prebuilt tree with radius 0.25. The optional second predicate excludes the first sheet.
Both paths use the same tree and allocate no memory during queries. Use [two independent
queries](WORKFLOWS.md#find-a-competing-surface) until a caller profile justifies a combined
traversal. Only large smoothing calls use the worker pool.

The smoothing grid has horizontal and vertical edges, a duplicate first row of approved
split vertices and a fixed last row. Contact tests measure coincident points at zero radius
and diagonal offsets of `[2, 2, 1] / 16384` at a radius of `3 / 16384`. All pairs must qualify.
Timed smoothing includes resetting the input and three passes at strength 0.5 on a prebuilt
stencil. Scratch space is eight bytes per active point per channel, independent of pass count.

### Variation under load

The first two runs showed substantial contention. The tables above use the third run,
when CPU use was lower. These are the medians for three passes over the 128×128 grid
with 32 channels. CPU use covers the entire host during the bounded benchmark.

| Run | CPU use, 1 worker | Time, 1 worker | CPU use, 8 workers | Time, 8 workers |
| --- | ---: | ---: | ---: | ---: |
| 1 | 94.6% | 7.85 ms | 94.5% | 4.98 ms |
| 2 | 74.5% | 4.33 ms | 93.7% | 6.58 ms |
| 3 | 59.2% | 4.01 ms | 58.6% | 2.66 ms |

In the final run the five process medians ranged from 3.95 to 4.07 ms with one worker
and from 2.61 to 3.26 ms with eight. The 32-channel pass used a single 4,161,536-byte
scratch allocation in each measurement.
