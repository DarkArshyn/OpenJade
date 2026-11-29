# Prince collision primitives against the balcony

Date: 2026-11-27.

## Captured result

The targeted GOG capture recorded 10,583 preparation/test snapshots. All 5,291 test-entry snapshots associate Prince resource `CC000431` with balcony resource `30000CD9`. Three type-2 primitives were observed, with flags `0x41`:

| Local center (X, Y, Z) | Radius | Diameter | Test-entry records |
| --- | --- | --- | --- |
| (0, 0, 0.50) | 0.50 | 1.00 | 1,764 |
| (0, -0.10, 1.60) | 0.20 | 0.40 | 1,764 |
| (0, -0.10, 1.20) | 0.20 | 0.40 | 1,763 |

Values are rounded from captured float32 data and expressed in game units, not established meters. Captured radii at context `+0x54` remain equal to the source scalar for every sample. The values at the primitive data pointer are the center XYZ and radius at `+0x0C`.

These are three spherical primitives evaluated along their movement between two transformed centers. This does not establish a single fixed character capsule. It also does not establish that these are the only primitives used in every gameplay state or collision path.

## Transformation verification

The capture hooks the call at `006C7362` after `006C6FD0` and the call at `006C739D` immediately before `006C3240`. It records the primitive, current/previous matrices, inverse obstacle matrix and resulting centers. Recomputing each local center through its captured matrix and then the obstacle inverse agrees with the captured centers with maximum Euclidean error **0.00000381212888071408**, across 10,582 center comparisons.

The assembly at `006C6FF2` pushes the primitive-data pointer as the third argument to `0079A990`; the decompiler omitted that argument in its displayed signature. Ignoring the local center fails by up to 1.6031223 units. The corrected comparison uses the observed center data, without a fitted offset.

The two centers describe movement between transforms; they must not be read as the endpoints of a stationary body capsule. The preparation also constructs their midpoint and a radius-expanded bound.

## Capture qualification and limits

The user confirmed New Game, waiting for the balcony camera, then brief Up, approximately one second Up, brief Down and approximately one second Down. Exact physical key durations are not independently measured here. The capture reached its completion marker; all thirteen call-site hooks reported success, and no shape-capture exception log was generated. The research proxy was restored and its SHA-256 verified as `e53ee384d005e9189e62b2cb4619a1e4b69c9fe0dfeb2554e2eef492fb8ab5a6`.

This identifies the tested geometry and dimensions. It does not yet attribute each emitted triangle-42 contact to a particular sphere or validate a general collision solver. The next focused check is that attribution, including the selected triangle, normal and correction for each primitive.

## Evidence

Private capture, probe, launcher, analyzer, targeted native exports and SHA-256 manifest: `reports/prince-shape-20261127/`. `shape-summary.json` contains unrounded values and per-group counts. The original GOG executable SHA-256 is `6587d499f4ea6d0895179f74487045bc2c82a9d4e08a0a5046c1fb88ee3b6ec9`.

Related observations: [source triangle geometry](2026-11-27-prince-contact-geometry.md) and [triangle-42 correction](2026-11-27-prince-triangle42-application.md). No runtime collision implementation was added by this measurement.