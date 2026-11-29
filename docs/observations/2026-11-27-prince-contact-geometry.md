# Captured Prince contacts versus original balcony geometry

Date: 2026-11-27. Numerical comparison of the partial corrected contact capture with original collision resource 30000D19.

## Source and method

The bounded `prince_ground.inspect` checks the owner 30000CD9, indirection 30000D18, resource layout (84 vertices and 130 triangles), identity basis and original owner translation. Collision geometry SHA-256 is `32c19b2ce96d828d0f60d417a9a623d43edde1d682466e0c8e7db32337d23ba2`.

Vertices are transformed by the serialized owner transform, without fitted offset or scale. For each contact record, compare its triangle identifier, stored contact normal and captured actor-root position with the source triangle. Compute signed plane distance and barycentric coordinates of the orthogonal projection. Inside tolerance is 1e-5 on barycentric weights. Distinguish preprocessing (stage 20), candidates before selection (21) and records retained after selection (22).

## Selected floor contacts

| Triangle | Source vertex indices | Retained records | Positions inside corresponding triangle | Maximum absolute plane distance |
| --- | --- | ---: | ---: | ---: |
| 10 | 13, 14, 1 | 758 | 758 | 2.384185791e-7 |
| 11 | 13, 1, 2 | 4 | 4 | 2.384185791e-7 |
| 12 | 13, 2, 6 | 590 | 590 | 2.384185791e-7 |

All three source normals are (0, 0, 1), matching every retained contact normal exactly. The floor height is 1.342055320739746. All **1,352 retained records** place the root inside the corresponding original triangle at that height within the reported tolerance.

This validates the selected support surface against original geometry in the available capture. Candidate records often do not contain the root projection; they must not be conflated with selected contacts. Candidate normals can also differ from the face normal, so no universal normal interpretation is claimed for those records.

## Triangle 42

Triangle 42 uses vertices [34, 33, 14]. Its original normal is approximately (-0.973099947, -0.230299994, 0): it is a vertical face, not one of the horizontal floor triangles.

World vertices:

```text
(-101.774095058, -6.408874512, 1.938933849)
(-103.118237019, -0.729665518, 1.938933849)
(-103.118237019, -0.729665518, 1.342055321)
```

All 586 recorded stage-20 contacts for this triangle have the exact stored source normal. Their actor-root signed distance to its plane ranges from approximately 0.411486262 to 0.494981091; none of the orthogonal root projections lies inside the triangle. The root is not necessarily the tested collision primitive, so this does not invalidate the contacts or establish a collision radius.

Flags occur as 0x800010A1 (292), 0x000010A1 (147) and 0x000000A1 (147). The first two contain bits excluded by the inspected 00690260 direct-application mask 0x800F3000. Thus all 586 records must not be counted as applied corrections. The unmasked records still require an application-boundary comparison.

No triangle-42 record is retained by the second-phase selection in this capture. Its geometric identity is now established; its exact contribution to final horizontal correction remains unvalidated.

## Limits and next boundary

The [capture qualification](2026-11-27-prince-contact-objects.md) still applies: interrupted capture, no completion marker and unconfirmed exact inputs for the corrected retry. The checks establish geometric agreement for available records, not complete collision behavior or a playable controller.

Next, identify the Prince collision primitive and compare the actual applied correction for the unmasked triangle-42 contacts. Do not infer a radius from the root-to-plane distance or substitute the visible body mesh for the collision primitive.

## Reproduction

Private detailed results and the comparison script are under `reports/prince-contact-geometry-20261127/`. `comparison.json` contains original world vertices, normals and per-contact distances/barycentric tests. The script retains the local decoded scene-bundle path; it requires that original-resource input and the archived contact capture. No game geometry is included in this public note.