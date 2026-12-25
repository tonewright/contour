# Migration plan

## First consumers

The [isolated Blender and library trials](docs/INTEROPERABILITY.md) exercised the math and skin
packages from Git. The production applications still use their existing implementations.

1. Pin the same Contour revision in the Blender scene converter and Overtone mesh adapter.
   Replace `overtone-linear` with `contour-math`. Import `heaviest` directly from `contour-skin` in
   the scene converter. Keep glTF and GLB handling in Inlay.
2. Re-export the influence and pose functions from the Overtone mesh adapter while callers move.
   Keep game decoding, palettes and buffer validation there. Compare synthetic scene bytes, weight
   packing and pose output before removing the old implementations.
3. Repeat the comparisons on the production integration. Keep the existing weight cutoff explicit
   and compare the saved GLB with the old writer at that same cutoff. Check the installed add-on
   through its open and save commands, including a model with shape keys and eight influences.
   Keep the decoded scene budget in the host and test the refusal path for oversized scenes.

## Surface tools

- Compare representative weld, transfer, sculpt and deformation results and timings. Include seams,
  disconnected pieces and large meshes. Verify incremental transfer after a weld changes.
- Give consumers control over influence capacity and distance tolerances where required. Preserve
  the existing defaults with regression tests.
- Move each consumer to its tested revision independently. Remove duplicate source in Overtone only
  after the last caller has moved. Keep Timbre and Overtone Plan orchestration in their own applications.
