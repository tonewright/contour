# Roadmap

## First release

- Verify that a separate Cargo project can build the documented examples from the release revision.
- Run the full test matrix, review the dependency report and record differences from the
  [benchmark baseline](docs/BENCHMARKS.md).
- Follow the [release checklist](RELEASING.md) for the version, tag and release notes.

## Candidate API changes

- Let callers specify the close-contact distance for seam transfer. Keep the current
  [distance defaults](docs/BOUNDARIES.md#surface-defaults) for existing callers.
- Evaluate alternative influence limits for surface operations. Compare peak memory, throughput
  and packed results against the current eight-entry representation.
- Add examples for incremental edits that split or merge welded points. Compare their output
  with a complete rebuild to check invalidation rules.

These are proposals. See the [changelog](CHANGELOG.md) for implemented changes.
