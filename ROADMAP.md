# Migration plan

## First consumers

1. Pin the same Contour revision in the Blender scene converter and Overtone mesh adapter.
   Replace `overtone-linear` with `contour-math`. Import `heaviest` directly from `contour-skin` in
   the scene converter. Keep glTF and GLB handling in Inlay.
2. Re-export the influence and pose functions from the Overtone mesh adapter while callers move.
   Keep game decoding, palettes and buffer validation there. Compare synthetic scene bytes, weight
   packing and pose output before removing the old implementations.
3. Exercise an actual Blender round trip and the opt-in model library tests in their host environments.
   Confirm that the Blender dependency tree can build without any Overtone checkout.

## Surface tools

- Compare representative weld, transfer, sculpt and deformation results and timings. Include seams,
  disconnected pieces and large meshes. Review explicit map types at `Shape::of` call sites.
- Give consumers control over influence capacity and distance tolerances where required. Preserve
  the existing defaults with regression tests.
- Move each consumer to its tested revision independently. Remove duplicate source in Overtone only
  after the last caller has moved. Keep Timbre and Overtone Plan orchestration in their own applications.
