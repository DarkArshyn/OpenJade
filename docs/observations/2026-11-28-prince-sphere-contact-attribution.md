# Triangle 42 contact attribution to the Prince collision sphere

Date: 2026-11-28.

## Result

All 666 triangle-42 contacts appended during the instrumented tests originate from the lower sphere: local center `(0, 0, 0.5)`, radius `0.5`. They occur across 167 frames. Both upper spheres are tested but append no contacts in this captured path.

| Primitive local center and radius | Test calls | Appended contacts |
| --- | --- | --- |
| (0, 0, 0.5), radius 0.5 | 1,472 | 2,730 |
| (0, -0.1, 1.6), radius 0.2 | 1,472 | 0 |
| (0, -0.1, 1.2), radius 0.2 | 1,471 | 0 |

All appended records identify Prince `CC000431` against balcony `30000CD9`. Triangle counts are 10: 1,816; 11: 15; 12: 233; 42: 666. Counts are records, not distinct impacts or applied corrections.

## Method and filtering

The existing call-site hook at `006C739D` records the active primitive and the scene contact count before calling `006C3240`. On return it records the newly appended range, including each contact index, triangle, flags, normal, correction, frame, test serial and retry value. This establishes the emitting primitive directly rather than choosing a sphere by geometric proximity. It covers appended records, not arbitrary modifications to earlier records.

Triangle-42 flags at emission are `800010A1` (334), `000010A1` (166), and `000000A1` (166). The first two classes fail the previously inspected `800F3000` application mask.

After preprocessing, 166 stage-20 triangle-42 records pass that mask. Every one matches an emitted triangle-42 record by frame and array index; all candidate matches have the same lower-sphere identity. This joins the eligible records to their sphere, but is not a new instruction-level validation of the final displacement. See the earlier [correction application measurement](2026-11-27-prince-triangle42-application.md).

## Capture qualification

The user confirmed New Game, waiting for the balcony camera, brief Up then approximately one second Up, brief Down then approximately one second Down, followed by released controls. Exact physical key durations are not independently measured. The capture reached its completion marker, all thirteen hooks reported success, and no capture exception file was produced. The original research proxy was restored and its SHA-256 checked : `e53ee384d005e9189e62b2cb4619a1e4b69c9fe0dfeb2554e2eef492fb8ab5a6`.

## Limits and next step

This validates attribution for this sequence and collision path. It does not prove that upper spheres never collide elsewhere. No Rust collision solver was added. The next independent check is to reproduce the sphere/triangle contact geometry from the captured centers and original triangle vertices, distinguishing face, edge and vertex contacts before implementing response.

## Evidence

Private raw records, probe, launcher, analyzer, `attribution-summary.json` and SHA-256 manifest are archived under `reports/prince-sphere-contacts-20261128/`.

Related: [primitive dimensions and transformations](2026-11-27-prince-collision-primitives.md), [original triangle geometry](2026-11-27-prince-contact-geometry.md).