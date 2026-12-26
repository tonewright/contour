# Migration plan

## First consumers

Overtone now uses Contour math and skin in its mesh adapter and Blender scene converter.
The [production migration](https://github.com/tonewright/overtone/blob/0406d0520/docs/CONTOUR.md)
keeps glTF storage in Inlay and game decoding, palettes and buffer validation in Overtone.
The [Blender and library trials](docs/INTEROPERABILITY.md) cover the numerical boundary.

Check the installed add-on through its open and save commands, including a model with shape keys
and eight influences. Keep the decoded scene budget in the host and test oversized scenes.

## Surface tools

- Compare representative weld, transfer, sculpt and deformation results and timings. Include seams,
  disconnected pieces and large meshes. Verify incremental transfer after a weld changes.
- Give consumers control over influence capacity and distance tolerances where required. Preserve
  the existing defaults with regression tests.
- Move each consumer to its tested revision independently. Remove duplicate source in Overtone only
  after the last caller has moved. Keep Timbre and Overtone Plan orchestration in their own applications.
