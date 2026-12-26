# Roadmap

See [0.1.0](CHANGELOG.md) for the first release and [Releasing Contour](RELEASING.md)
for the verification process.

## Candidate API changes

- Let callers specify the close-contact distance for seam transfer. Keep the current
  [distance defaults](docs/BOUNDARIES.md#surface-defaults) for existing callers.
- Evaluate alternative influence limits for surface operations. Compare peak memory, throughput
  and packed results against the current eight-entry representation.
- Add examples for incremental edits that split or merge welded points. Compare their output
  with a complete rebuild to check invalidation rules.

These are proposals. See the [changelog](CHANGELOG.md) for implemented changes.
