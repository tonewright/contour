# Changelog

## Unreleased

- Extracted seven Rust packages for transforms and spatial queries, skinning, weight editing,
  sculpting, falloff, sparse solves and delta mush.
- Isolated math and skinning from file formats and application dependencies.
- Shared the weld key between weight editing and delta mush. The point lookup returned by
  `Shape::of` uses Tacet’s `FxMap` for compatibility with Overtone’s incremental transfer cache.

See [source history](docs/PROVENANCE.md) for the starting revision and [migration notes](ROADMAP.md)
for compatibility work.
