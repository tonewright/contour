# Roadmap

See [0.1.0](CHANGELOG.md) for the first release and [Releasing Contour](RELEASING.md)
for the verification process.

## Candidate API changes

- Evaluate a configurable close-contact distance for `seam::touches` triangle projections.
  [Explicit vertex pairs](docs/WORKFLOWS.md#smooth-approved-split-vertices) already accept a radius.
- Evaluate alternative influence limits for surface operations. Compare peak memory, throughput
  and packed results against the current eight-entry representation.
- Add examples for incremental edits that split or merge welded points. Compare their output
  with a complete rebuild to check invalidation rules.

These are proposals. See the [changelog](CHANGELOG.md) for implemented changes.
