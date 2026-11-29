# Prince root movement during transition 16

Date: 2026-11-26. Original GOG executable observation; no historical engine sources used.

## Capture

The user confirmed completing the requested input sequence. Input timing is not inferred from that confirmation. The capture contains several action episodes, including a transition 16 interrupted by action 3 and a later transition 16 that completes into action 4.

All five call-site hooks installed successfully. The probe recorded 18,846 snapshots, including 5,263 complete outer update pairs and 4,160 primary evaluation pairs. No snapshot exception file was produced. The research proxy DLL was restored to SHA-256 `e53ee384d005e9189e62b2cb4619a1e4b69c9fe0dfeb2554e2eef492fb8ab5a6` after capture.

## Observed stages

- Stage 0: entry to 006CE640, including incoming velocity and object matrix.
- Stage 1: before 006CE0C0, the primary animation evaluation.
- Stage 2: after 006CE0C0.
- Stage 3: return from 006CE640, including outgoing velocity.

During action 16, primary playback mode is zero. The primary evaluation temporarily changes object translation. The outer update restores translation: maximum stage-0 to stage-3 translation difference is zero across all captured outer pairs. The output velocity changes instead. This is not evidence that the character remains stationary: the render-time capture and later update entries contain changed positions.

Static analysis of 006CE640 agrees with this observation: in mode zero with a velocity pointer and nonzero dt, it restores position, performs a correction through 0068F400, divides the resulting displacement by dt, and calls 006CCAD0. The outgoing-animation branch goes through 006CDF10, which evaluates the outgoing playback and interpolates translation before reference corrections. These corrections must not be replaced by an invented speed constant.

## Numerical comparison

For 136 complete action-16 updates with positive dt, compare:

    candidate_velocity = primary_world_displacement * alpha / dt
    alpha = min(1, (elapsed_counter / 15360 + dt) / duration)
    duration = ((secondary_byte_55 & 63) + 1) / 60

Use alpha = 1 when the captured transition flag is clear. The observed transition word is 0A000010, giving duration 11/60 second. No fitted phase or scale is used.

Maximum velocity-vector difference: 0.0008350405891219229.
Maximum equivalent displacement difference per update: 0.000005845283915431837.

This is close numerical agreement for the captured scenario, not bit-exact validation or proof of a universal movement formula. The outgoing animation transform and individual reference corrections were not recorded separately. Floating-point cancellation is a possible contributor to the residual, not an established explanation.

At frame 2094, primary displacement is approximately (-0.007247925, -0.005741119, 0). Alpha is approximately 0.038181817. Native output velocity is approximately (-0.039236888, -0.031266894, 0). The transition attenuates the initial movement; simply applying the unweighted clip translation misses this behavior.

## Remaining boundary

Trace the output velocity through 006CCAD0 and the subsequent movement/collision update to the final actor position. Capture the outgoing transform and corrections if exact reproduction requires them. No runtime movement implementation is claimed by this report.

## Evidence and reproduction

Private evidence is archived under `reports/prince-root-probe-20261126/`, excluded from Git. It contains the probe source, call-site installation log, binary capture, numerical results, analysis scripts and targeted original-binary disassembly. `evidence-manifest.json` records SHA-256 hashes of the captured files. No game data or native disassembly is included in this public observation.

The analysis scripts expect a `prince-root-probe-20261126` directory below their working directory. From `reports/`, run:

```shell
python prince-root-probe-20261126/measure_prince_root_stages.py
python prince-root-probe-20261126/measure_prince_root_blend.py
```

The capture launcher is retained for provenance, not as a portable clean-checkout command: it requires the separate local research game copy. Original game inputs remain read-only.

See [transition selection](2026-11-24-prince-transition-selection.md) for the preceding source-resource and action-selection evidence.
