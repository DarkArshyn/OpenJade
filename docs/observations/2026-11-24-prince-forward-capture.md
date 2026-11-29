# Prince turning and forward-movement candidates (2026-11-24)

This follows the [controls text investigation](2026-11-24-prince-controls-text.md).
A native GOG capture records 5,238 consecutive actor samples, view matrices,
action selection and playback rates. The user reports a press to turn followed
by a hold of approximately one second to move. This was not the originally
requested single 0.3-second pulse.

## Input measurement limitation

The process retained foreground focus, but the probe's physical Up-key sample
remained zero. Therefore no precise press/release timestamps or verified mapping
to input action 39 are claimed. Animation/position measurements remain usable.
Input action identifiers from the localization file and animation-table indices
below are distinct namespaces and must not be conflated.

## Two observed sequences

| Frame | Selected animation action | Rate | Observation |
| --- | --- | --- | --- |
| 1814 | 1 | 5 | Initial waiting pose |
| 1828 | 7 | 15 | First sequence begins |
| 1848 | 9 | 15 | Transition within first sequence |
| 1852 | 8 | 15 | First sequence continues |
| 1896 | 1 | 5 | Returns to waiting |
| 2045 | 16 | 12 | Second sequence begins; requested action was 4 |
| 2106 | 3 | 74.4225 at this sample | Actor origin has moved |
| 2115 | 17 | 15 | Return transition; requested action was 1 |
| 2220 | 1 | 5 | Returns to waiting |

The first sequence changes the first matrix basis direction by approximately
177.158 degrees in the XY plane, with unchanged origin between frames 1814 and
1896. Combined with the user's observation, this supports a turning sequence;
it does not prove a general 180-degree turn rule or exact turn target.

The second sequence moves the origin from
`(-103.263077, -4.799004, 1.342055)` to
`(-104.639915, -5.514196, 1.342055)`.
The displacement is `(-1.376839, -0.715192, 0)` source units over the measured
sequence. This is not a speed calibration against held-key duration.

The idle-enable field remains 1 in the listed samples while the actor state
changes with the movement/turn actions. Movement priority therefore cannot be
implemented simply by assuming this gate becomes zero on input. The relevant
state/controller selection must be traced independently.

## Original action resources

Original action table `2D000ACC` resolves these entries:

| Animation action | Descriptor | Clip |
| --- | --- | --- |
| 1 | 2D000ACD | 2D000AD4 |
| 3 | 2D000AD7 | 2D000AD6 |
| 7 | 4E000436 | 33000AD5 |
| 8 | 33000AD2 | 33000AD6 |
| 9 | 33000AD8 | 33000AD6 |
| 16 | 2F000003 | 4E00063C |
| 17 | 2F000004 | 4E00063B |

The existing bounded decoder reads `33000AD5` (38 tracks, 2 units),
`4E00063C` (38 tracks, 6 units) and `4E00063B` (40 tracks, 11 units).
They include actor-root channels at target FFFF, which the current body-only
runtime exporter deliberately excludes.

The turning candidate has a nontrivial root rotation and zero root translation.
Clip `4E00063C` has a root translation ending near `(0.000339, -1.744988, 0)`;
`4E00063B` has zero terminal root translation. This identifies authored actor
motion worth tracing, but does not establish how the controller scales, rotates,
limits or combines it with other motion. The native actor displacement is not
equal to that raw clip displacement in this captured route.

The decoder explicitly rejects `33000AD6` and `2D000AD6` with unsupported track
encoding. Those failures are retained; no tracks were silently skipped. Action
3's observed rate also differs markedly from its stored rate of 15, so replaying
all clips at their stored rate would not reproduce the measured state.

## Next bounded investigation

Trace the native input/controller state that requests action 4, the transition
selection that substitutes action 16, and the actor-motion update during that
transition. Decode the rejected locomotion channels with original-resource and
native-reader evidence. Only then connect the resulting motion to continuous
balcony collision and the Rust input system. No movement speed or mouse behavior
should be invented from this capture.

No runtime movement code changed. Private evidence summaries and hashes are in
`reports/prince-forward-20261124/`; raw captures remain in the recorded local
working directory. The original installation was not modified. The research
proxy was restored to SHA-256
`e53ee384d005e9189e62b2cb4619a1e4b69c9fe0dfeb2554e2eef492fb8ab5a6`.
