# Prince movement integrator: observed branches

Date: 2026-11-27. Live GOG capture of the Prince on the menu balcony.

## Input and scope

The user reports: a brief Up-arrow press, then approximately one second held; a brief Down-arrow press, then approximately one second held. This differs from the initially requested forward-only sequence. The measurements cover the entire capture, including both directions. Physical key-down timestamps and precise holding durations were not independently established.

## Results

All six verified call-site hooks installed. The added hook wraps the call at 006B4844 to 006B4200 without changing its arguments. It records the Prince only (identity field 3421BFA6), both before and after the original function. Every 256-byte entry record has a matching exit record.

Across **5,433 calls**, the same integration branches were observed:

| Decision | Observed |
| --- | --- |
| Earlier-velocity argument present | Yes, all calls |
| Average earlier and current scaled velocities | Yes, all calls |
| Multiply by dt | Yes, all calls |
| Direct-displacement alternative | Inactive |
| Direction-projection alternative | Inactive |
| Target overshoot clamp | Inactive |
| Component scalar at +0x20 | 1.0 throughout |

The selected formula is:

    displacement = dt * (earlier_velocity + current_scaled_velocity) / 2
    current_scaled_velocity = component_vector * component_scalar

Comparing that displacement with the position-pointer difference across the function gives a maximum Euclidean error of **4.888474938735676e-08 source unit**, without fitted phase or scale. The comparison uses decoded float32 inputs and double-precision analysis; it is numerical agreement, not a bit-exact arithmetic claim.

Observed current actions and call counts: 1:3608, 24:1239, 7:40, 9:18, 8:78, 16:144, 4:78, 3:18, 17:210. In particular, the same branch choices apply to all 144 recorded action-16 calls.

This resolves the branch ambiguity identified in the [static movement analysis](2026-11-26-prince-movement-schedule.md). It does not imply that all scenes, actions or collision situations select these branches.

## Remaining boundary

The capture measures position at the movement integrator boundary. It does not instrument the subsequent contact solver or establish which contact triangles alter the Prince position. The prior velocity-to-rendered-position comparison is separate evidence for the prior trajectory, not a new collision test for this capture.

Before implementing general movement, verify the pre/post-contact correction and its propagation into animation references. No collision response or runtime gameplay was added in this measurement.

## Evidence and restoration

Private evidence resides in `reports/prince-branches-20261127/`, excluded from Git: probe source and build command, hook log, 256-byte integrator records, accompanying root/selection traces, `branch-results.json`, analysis and launcher scripts, and a SHA-256 manifest.

To rerun the analysis from `reports/` with the evidence present:

```shell
python prince-branches-20261127/analyze_prince_branches.py
```

The analysis script expects `prince-branches-20261127/` below the working directory. Capture launch scripts retain their original private-session paths and are provenance artifacts, not portable clean-checkout commands.

The research game closed automatically and its proxy DLL was restored to SHA-256 `e53ee384d005e9189e62b2cb4619a1e4b69c9fe0dfeb2554e2eef492fb8ab5a6`. No snapshot-error file was observed. Original installation resources were not modified.