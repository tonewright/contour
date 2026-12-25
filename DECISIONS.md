# Design decisions

## 1. Consumers select individual packages

Blender scene conversion needs transforms and skin weights. Both packages stay free of external
dependencies and build separately. A new operation belongs in the smallest package that can express
its inputs without introducing host types. See [the ownership table](docs/BOUNDARIES.md).

## 2. Share the weld rule at the math layer

Delta mush and weight transfer must agree on which vertices coincide. Both call the same grid function.
Keeping it in math lets delta mush build without the parallel weight passes. Exact point comparisons
remain separate because brush reach has different semantics.

## 3. Preserve existing surface behavior during migration

Callers can choose an influence count in the skin package. The higher-level passes still store eight
influences inline and retain their original tolerances. Parameterize these with tests against existing
outputs before claiming general scale or capacity support.

## 4. Keep standalone builds reproducible

Use the same pinned Tacet `fx-hash` revision as Overtone for weights and sculpt. This preserves
the map type that Overtone stores for incremental transfers. Assign identifiers during traversal. A hash table's iteration order
must never determine output. Keep Rayon confined to weights and sculpt. Verify dependency changes
with `cargo tree -p contour-skin` and `cargo tree -p contour-math`.
