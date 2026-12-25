# Working in Contour

This guide applies to people and AI coding agents in this repository.

## Start with the caller

1. Inspect `git status --short` and the affected code, tests and Cargo manifests. Preserve other work.
2. Read [the contracts](docs/BOUNDARIES.md) and [design decisions](DECISIONS.md) for the operation.
   For an imported algorithm, check [source history](docs/PROVENANCE.md) before assuming a behavior is accidental.
3. Identify the smallest crate that owns the behavior. Use a separate worktree for concurrent edits.
   Follow each consumer's own instructions when working in its repository.

## Keep the library independent

- Keep math and skin usable with the standard library alone. Avoid local path dependencies outside this
  workspace. Pin shared Tonewright dependencies by revision and keep them limited to the crates that need them.
- Accept numeric data and slices. Keep Blender objects, glTF accessors, game layouts, UI, file handling
  and coordinate conversion at the caller. Never add application fixtures to library tests.
- Preserve first encounter order, tie breaks, accumulation order and byte totals. Explain changes to
  tolerances, rounding, singular cases or empty inputs in the public API and changelog.
- Document public APIs with units, input lengths, failure modes and a runnable example where useful.
  Keep unsafe operations local. State the safety invariant and test the scalar and vector paths for parity.
- Keep SPDX notices. Record the source revision and intentional differences for extracted code.
  Never include private meshes, dumps, personal paths, access tokens or machine-specific settings.

## Verify the change

Use the smallest synthetic case that exposes the behavior. For geometry, consider a degenerate triangle,
a split seam or a singular transform. For weights, consider repeated bones and ties at the cutoff.
Use exact comparisons for identifiers and packed bytes. Justify tolerances for floating-point checks.

Use [the performance guide](docs/PERFORMANCE.md) when changing hot loops. Preserve the small-input
case in the benchmark. Keep the [input contract](docs/VALIDATION.md) in sync with error behavior.
For new public code, add coverage of real call paths.

Run the applicable [verification commands](CONTRIBUTING.md#verification). Compare affected consumer
outputs when that workspace is available. Report what actually ran, skipped checks and remaining risks.
Distinguish a local compatibility test from a production migration. Keep changes to other repositories,
pushes and releases within the user's authorization.
