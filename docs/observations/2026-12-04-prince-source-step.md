# Keyboard-controlled original Prince step in Vulkan

Date: 2026-12-04.

## Delivered scope

An optional `.step` package connects Up-key hold/release to an original animation clip in jade-viewer after Camera02 completes. It advances once, pauses on release, clamps to the final pose, and resets when returning to the menu. Losing focus clears the held input. The existing menus and packages without this sidecar retain their previous behavior.

The exporter uses the original 62-bone skeleton and all decoded tracks of `4E00063C`, preserving actor-root channels as an additional parent transform. The six-tick clip plays at the action-16 rate 12 observed in the [forward capture](2026-11-24-prince-forward-capture.md). No movement speed is fitted. The output uses the existing bounded actor encoding; the loader also checks compatible skeleton parentage, clip duration and rate.

This is deliberately **not a native locomotion implementation**. Raw root displacement differs from the native transition-blended displacement. Input hold/pause is a preview policy, not a recovered controller rule. It has no turning, walk loop, collision response, mouse control or original action-transition blending. At the endpoint the pose remains fixed. Secondary equipment joints use the source clip/skeleton transforms during this preview; the idle procedural sheath controller resumes after reset. It is not suitable for validating collision fidelity or advertising a playable Prince.

## Validation

- jade-assets: 69 active unit tests passed, with 16 pre-existing private-data tests ignored in that run.
- Added private-source integration test: `original_step_pause_terminal_and_reset` passed. It checks inactive input, distinct moving poses, pause, final-pose clamping, reset and original terminal root Y near -1.744988.
- Viewer built successfully. Vulkan smoke exercises the step through the same advancement method, resets it and resizes the window; 80 presented frames, zero validation errors on AMD Radeon RX 9070 XT.
- A profiled smoke run recorded 48 CPU samples: frame interval median 5.646 ms / p95 10.952 ms; simulation median 0.726 ms / p95 0.820 ms. GPU commands: 47 samples, median 0.336 ms / p95 0.504 ms. This short run includes menu transitions/resizing and does not establish long-session performance parity or exact original visual fidelity.
- Physical keyboard use is wired through winit; the automatic smoke invokes the advancement method rather than injecting OS keyboard events.

Source clip SHA-256: `6a9bde17ff1387b174a99db93c7cc37a36c6a1f83a1578d3e1967908fc573ab3`.
Private prepared scene, export provenance and timing output: `reports/menu-prince-step-20261204/`.

## Next implementation boundary

The next visible milestone is continuous locomotion with native transition mixing and a bounded balcony collision response. The initially considered action-3 clip `2D000AD6` has an unsupported instruction tail. The follow-up below uses the observed action-4 locomotion clip `2D000AD2` instead. Any further investigation should target that integration need rather than expanding the unrelated query call graph. Existing movement-integrator and contact evidence remains the specification input; this preview does not replace it.
## Directional input follow-up (2026-12-04)

The preview now tracks the four arrow keys independently. Opposite keys cancel; combinations produce normalized diagonals. The viewer projects the camera right/forward axes onto the horizontal plane, normalizes them, and transforms the resulting world command into actor-placement coordinates. This is an explicit prototype input policy, not a recovered native input/controller mapping.

The actor follows each new heading by rotating the existing forward source clip. Root displacement is accumulated incrementally in the requested direction; changing heading does not rotate already accumulated travel around the starting point. Only the root translation channel is sampled for displacement, avoiding two extra full skeleton evaluations per frame. Body pose and equipment orientation follow the same heading; authored local tracks remain unchanged.

This does **not** add separate left/right/back animation resources. Their verified selection and blending remain outstanding. Playback still stops at the half-second clip endpoint, including when a key is held. A turn at that endpoint does not restart locomotion. Escape and a new menu transition reset the preview. Native controller fidelity, collision response and continuous walking remain outside this integration.

Validation:

- 69 jade-assets unit tests and three jade-viewer tests passed (private-fixture tests excluded from the ordinary run).
- Two original-resource integration tests passed separately: pause/end/reset and eight directions across 30/60/144/240 updates per second. The latter compares equal terminal displacement, commanded heading, no positional jump during a heading change, and no movement with neutral input.
- Held-key tests cover diagonal normalization, release of one key while retaining another, opposing keys and clearing input.
- Vulkan smoke exercised diagonal movement through the advancement API, with 80 presented frames and zero validation errors. It does not inject physical keyboard events.
- Short-run CPU frame interval median/p95: 5.585/11.238 ms; simulation 0.741/0.913 ms. GPU commands median/p95: 0.345/0.532 ms. The short mixed smoke workload is not a long-session performance guarantee.

Private timing log: `reports/menu-prince-step-20261204/direction-smoke-timing.txt`. The existing package and launch command are unchanged.

## Continuous source clips follow-up (2026-12-04)

The new optional package `reports/menu-prince-walk-20261204/` replaces final-pose freezing with distinct start, looping walk, stop and rest clips. The previous finite package remains available for regression checks.

| Action | Descriptor | Clip | Stored rate | Duration (ticks) |
| --- | --- | --- | --- | --- |
| 16, start | `2F000003` | `4E00063C` | 12 | 6 |
| 4, walk | `2D000ADD` | `2D000AD2` | 15 | 10 |
| 17, stop | `2F000004` | `4E00063B` | 15 | 11 |
| 1, rest | `2D000ACD` | `2D000AD4` | 5 | 20 |

These IDs and timings are read from resource `2D000ACC` and its descriptors. The action-4 clip has 38 transform tracks followed by an unsupported 172-byte instruction track at offset `0xCD2` (header `4013/FFFF/136/0`). The exporter checks this exact bounded layout and decodes only the transform prefix, retaining the opaque tail in the private provenance manifest. The general animation decoder remains strict. This is not an event interpreter, and the instruction track's meaning is not claimed.

Earlier [transition observations](2026-11-24-prince-transition-selection.md) and [root-motion captures](2026-11-26-prince-root-motion.md) motivate the start/walk/stop sequence. The implementation uses elapsed time and source clip endpoints, carries unused time across boundaries, and accumulates each root displacement once. Release selects stop then rest; a renewed command selects start. These input interruption decisions are a prototype policy. The complete native conditional controller is not reproduced.

Important distinction: action 4's descriptor stores rate 15, but the existing root-stage capture contains rates approximately 12.014–12.810 for that action. The prototype uses the descriptor rate, not a recovered dynamic rate law. Raw root displacement is not native blended/integrated/collision-corrected displacement. Transition blending, animation-specific turning, procedural sheath updates during locomotion, instruction events and collision response remain unimplemented. No left/right/back animation selection is claimed merely because the same forward clip is steered in eight directions.

Validation:

- Original-resource integration test passes for eight headings at 30/60/144/240 updates per second over five seconds, covering multiple walking cycles, equal travel, stop/rest, restart and reset. One-second updates agree with 240 Hz updates within 0.001 source units.
- The walk endpoint is `(0, -3.44423246383667, 0)` in source coordinates. Each cycle contributes this displacement instead of resetting the actor position.
- Vulkan smoke presents 80 frames with zero validation errors, including several source walking cycles, menu reset and resize. It exercises the advancement API, not physical keyboard events; it does not establish visual parity with GOG.
- Short-run frame interval median/p95: 5.591/11.328 ms; simulation: 0.727/0.830 ms; GPU commands: 0.326/0.524 ms. This mixed workload is not a long-session performance guarantee.

Private provenance and opaque instruction bytes: `reports/menu-prince-walk-20261204/locomotion-manifest.json`; timing evidence: `smoke-timing.txt` in the same directory. The next fidelity task is the measured playback-rate modulation and source transition blending, followed by verified turn selection and contact response. Continuous playback alone does not validate native locomotion.
