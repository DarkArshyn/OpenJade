# Prince animation velocity and rendered displacement

Date: 2026-11-26. Scope: the existing GOG action-16 capture, not a general collision validation.

## Result

The velocity returned by `006CE640` predicts the same-frame rendered Prince displacement in 136 positive-dt action-16 updates. Compare, without a fitted phase, scale or time offset:

    predicted_delta = output_velocity * captured_dt
    observed_delta = rendered_position - post_animation_position

The maximum Euclidean displacement difference is **0.000007645912650012542 source unit**. At frame 2094, the predicted XY delta is approximately (-0.000274658208, -0.000218868252), versus observed (-0.000274658203, -0.000218868256). Position values are stored as float32; the residual is reported rather than claimed to be zero or attributed conclusively to rounding.

This extends the [root-motion blend comparison](2026-11-26-prince-root-motion.md) from animation output to the rendered actor position. It does not independently reconstruct the intervening collision solver or prove that the formula holds on slopes, against walls, or across different actions.

## Native chain

- `006AE3F0` obtains the movement component through `*(object + 0x14) + 4`, reads its vector at +0x08/+0x0C/+0x10 and scales it by the float at +0x20 before passing it to `006CE640`.
- `006CE640` derives animation velocity as described in the preceding observation, then calls `006CCAD0` with the movement component and resulting vector.
- `006CCAD0` writes the component vector at +0x08/+0x0C/+0x10 after division by the component float at +0x20. Thus this storage must not be assumed to be the already-scaled velocity passed to the animation update.
- A conditional path, `(component_flags & 0x40004) == 4`, can add the projection of the previous scaled vector along a direction pointed to by component +0x24. Activation and exact values of this branch for the captured Prince were not instrumented.
- `006AE520` and `006AE5D0` call `006AE3F0`; they are the next static targets for tracing the scheduling relative to movement and collision handling.

These are observations of the original executable, not names or structures imported from historical engine sources. The semantic meaning of the +0x20 scalar remains unverified; it is not labelled mass or time scale.

## Method and limitations

Use the four-stage capture from the previous observation. A 512-byte stage record contains the frame, stage, action, dt, velocity and object matrix. Match stage-3 action-16 records to the render-time records from `prince-root-motion.bin` by frame. Discard zero-dt samples. Compare the three-dimensional position difference with the output velocity times the dt recorded at entry to the same update.

The source capture has 139 action-16 update pairs; 136 have positive dt and a matching rendered frame. No additional game session was launched for this comparison. The preceding user-confirmed input sequence is the source of this evidence; exact physical key timing remains unmeasured.

The next validation boundary is the movement-component update and collision response. No controllable-Prince runtime implementation or collision parity is claimed.

## Reproduction and private evidence

Private results and scripts are in `reports/prince-root-probe-20261126/` (ignored by Git):

- `velocity-application.json`: per-frame predicted and observed vectors and errors.
- `measure_prince_velocity_application.py`: analysis; currently selects the local `C:/OpenJade/reports/prince-root-probe-20261126` evidence directory explicitly.
- `native/prince-movement-20261126/` and `native/prince-movement-callers-20261126/`: targeted original-executable decompilation, assembly and references.
- `archive-manifest.json`: hashes of the archived evidence and analysis files.