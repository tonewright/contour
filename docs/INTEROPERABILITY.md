# Blender and model library checks

On 2026-12-25 we tested the first consumer pair, `contour-math` and `contour-skin`, on Windows.
The scene converter and mesh decoder ran in isolated workspaces. Production dependencies stayed
unchanged. The input files stayed local and the tests wrote separate outputs.

| Component | Revision |
| --- | --- |
| [Contour](https://github.com/tonewright/contour/tree/252a4d78dd2e2fcf6cb752945468e882178f96b4) | `252a4d78dd2e2fcf6cb752945468e882178f96b4` |
| [Overtone source](https://github.com/tonewright/overtone/tree/c06f30c32b35530fa82322230571513e02091671) | `c06f30c32b35530fa82322230571513e02091671` |
| [Inlay 0.8](https://github.com/tonewright/inlay/tree/b55320047f39bf8844a760d6f5078b73ea56d224) | `b55320047f39bf8844a760d6f5078b73ea56d224` |

## Blender round trips

Each Blender version imported the same 14 library GLBs and three generated fixtures. Ten models
came from Wuthering Waves and four from Zenless Zone Zero. The sample covered skinned triangles,
multiple UV sets, more than four weights per vertex and shape keys. The fixtures covered the
original scene, a splice and a variant with scenes last.

| Blender | Direct writer at zero cutoff | Built-in exporter with all influences |
| --- | ---: | ---: |
| 4.5.9 LTS | 17/17 | 16/17 |
| 5.1.2 | 17/17 | 16/17 |

A pass in this table requires matching bone names, active groups, triangle order, positions,
UV layers, shape keys and weights after reimport. Compare positions in world space at triangle
corners so splitting a vertex at a seam is harmless. Compare groups by bone name. Use exact
identifiers and absolute and relative tolerances of `1e-5` for floats to allow for float32
transforms. The largest direct errors were `1.75e-6` or less for positions and shape keys,
`2.99e-8` or less for weights and zero for UVs. Bone parents matched exactly and bone head
positions differed by less than `1e-6`.

### Comparing writers

We built three release binaries on the same `nightly-2026-10-05` toolchain. The first used the
original Overtone writer. The second replaced only the math and skin implementations. The third
also used Inlay directly in the scene converter. Both candidates matched the original GLB
**byte for byte in all 68 cases each** (17 scenes × 2 Blender versions × 2 weight cutoffs).
The isolated direct build required no Overtone checkout.

An earlier comparison across builds had equal binary payloads but different JSON spelling of
signed zero in accessor bounds in 20 of 68 cases. Use matching toolchains when testing byte
identity. The original writer produced the same geometry as the direct path, including the
inputs to Blender's normal reconstruction.

### What differed

- **Small weights.** Both built-in exporters dropped the same 24 influences on one real mesh.
  Filtering weights at or below `0.0001` and renormalizing reproduced the output within `1.03e-7`.
  The direct writer preserved all 24 at a cutoff of zero. Keep the existing caller policy during
  migration. Selecting positive float weights and rounding to byte weights are separate steps.
- **Normals.** The two exporters wrote identical normal vectors at all 613,761 triangle corners
  per version. Blender's reconstructed corner normals changed on reimport. The largest absolute
  component difference from the original Blender mesh was `0.0126` for the direct path and
  `0.000675` for the built-in path. The pass counts above exclude shading. Keep a separate check
  for shading if changing vertex splitting or the importer.

## Library scan

The scan covered all 311 GLBs outside hidden folders in two configured libraries, 102 from
Wuthering Waves and 209 from Zenless Zone Zero. It exercised the Rust scene reader independently
of the Blender sample.

| Geometry checked | Count |
| --- | ---: |
| Meshes | 2,907 |
| Vertices | 22,852,080 |
| Triangles | 32,555,799 |
| Weighted vertices | 22,583,300 |
| Vertices with more than four influences | 853,584 |
| Shape keys across meshes | 11,824 |

310 scenes loaded whole. One 582,599,984-byte GLB would require an estimated 1.23 GiB of decoded
geometry under the adapter's accounting. The 1 GiB limit correctly refused it. A separate check
selected up to eight mesh nodes per pass in memory. All 175 meshes passed in 22 batches.
The full scene still exceeds the limit. The reader also reported 65 notices about material
appearance and seven about object motion.

For every decoded mesh, check triangle indices, finite positions and shape-key lengths and
values. Validate joint references and weights. On each weighted vertex, select up to eight
influences, check the normalized sum within `1e-12`, pack to exactly 255 and compare the identity
pose to the input within `1e-12 × max(1, |coordinate|)`. No row exceeded eight influences.

## Legacy mesh buffers

The opt-in WWMI checks decoded 21 meshes and read 20 blend buffers, five with four influences
and 15 with eight. All available UV streams had stride 16. The old test required exactly two
four-UV meshes in every library. The corrected test checks the declared stride of each complete
stream. A synthetic test covers both stride 16 and stride 20. With ignored tests included,
Overtone passed 171 tests and the isolated Contour consumer passed 161.

## Repeating the checks

1. Build the original writer and the candidate with the same toolchain and dependency revisions.
   Feed each writer identical Blender mesh loops, corner normals, UVs, rig, weights and shape keys.
   Compare both at zero and at `0.0001`. Save each result in a separate directory.
2. Run Blender in background mode with factory settings and automatic script execution disabled.
   Reset the scene between files. Disable display bone shapes for the direct path. Use a fresh
   Blender process for reimport. Compare the outputs against the first import and read the GLBs
   again through Inlay and the scene adapter.
3. Run the library scan against local copies or read-only inputs. From Overtone, run
   `cargo test --locked -p overtone-mesh --lib -- --include-ignored --test-threads=1`
   with its local library configured. Record the inventory alongside the results.

These are local integration results. CI uses synthetic geometry. This run did not exercise the
installed add-on's UI, material rendering, animation playback or the surface editing tools.
