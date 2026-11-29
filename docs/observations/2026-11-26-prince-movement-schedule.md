# Prince movement scheduling and position integration

Date: 2026-11-26. Static analysis of the original GOG POP.EXE. No new live capture or runtime implementation is claimed.

## Verified ordering

In the normal branch of `006BAD80`, the observed call order includes:

1. `006467C0`, then `006AE5D0`: the latter iterates eligible scene objects and calls `006AE3F0` for animation evaluation.
2. `00463C90`: object behavior dispatch, including `004630F0`.
3. `00695CC0`, then `006B48D0`: iteration over movement components, calling `006B4740` for eligible objects.
4. `006B1C60`, `006E7710`, then `006AF550`: subsequent processing, including candidate/contact handling and movement-component response.

Do not collapse the behavior-dispatch stage into animation. It occurs between animation and movement in this static chain. Eligibility flags and the branch taken by the Prince must still be measured live.

The other animation wrapper, `006AE520`, temporarily sets the animation timestep to zero, evaluates `006AE3F0`, then restores it. Its callers include action selection; it is not an independent positive-time movement step.

## Position integration

`006B4740` reads the movement component at `*(object + 0x14) + 4`. When its high flag bit is set, it saves the scaled vector `component[+0x08..+0x10] * component[+0x20]`, runs flag-dependent processing (including `006B3F50` and `006CB820`), then calls `006B4200`.

In `006B4200`:

- The position is reached through the pointer at component +0x04.
- The current scaled velocity is reconstructed from +0x08/+0x0C/+0x10 and +0x20.
- When an earlier velocity pointer is supplied, the vector used is `(current_scaled_velocity + earlier_scaled_velocity) * 0.5`. The constant at executable VA 007A5938 was read directly as float32 0.5.
- Normally this vector is multiplied by dt. A separate flag/pointer branch uses it directly as displacement.
- The displacement is added to position, with additional branches for target overshoot clamping or projection onto a supplied direction. Their activation for the Prince is not established here.
- Parent-relative conversion and animation-reference updates follow the position write. The displacement is also propagated to primary/secondary playback reference translations when the transition predicate permits it.

The +0x20 scalar is still not labelled mass, inverse mass or time scale: its semantic origin remains unverified.

## Collision boundary

`006B1C60` processes candidate objects through `006C71F0` and `00690260`, with a retry loop bounded at six iterations. Its fallback contains position corrections and corresponding updates to the object animation reference and primary/secondary playback translations. This statically establishes that correction handling is coupled to animation reference maintenance; it does not establish that this fallback ran during the captured balcony movement.

`006AF550` later iterates paired records and calls `006AEA40` or `006AF160` under flag-dependent conditions, using the same movement component. Detailed contact generation, normals and response remain unvalidated.

## Relation to existing measurements

The [136-frame velocity/application comparison](2026-11-26-prince-velocity-application.md) remains valid for the recorded trajectory. It does not select among the integration branches: averaging identical pre/post vectors, for example, cannot be distinguished from using the current vector alone by final position.

The next bounded capture should record, for the Prince only:

- component flags, +0x20 scalar, input/output vector around `006B4740`;
- the earlier-vector argument and position before/after `006B4200`;
- position and animation references before/after the subsequent contact phase;
- the responsible contact object/triangle only when a correction is observed.

No arbitrary collision shape, gravity, speed or response coefficient has been introduced into OpenJade.

## Evidence

Private decompilation, assembly and caller references are archived under `reports/prince-movement-schedule-20261126/`; `manifest.json` records their hashes. These outputs originate from the existing read-only Ghidra project for GOG POP.EXE, SHA-256 `6587d499f4ea6d0895179f74487045bc2c82a9d4e08a0a5046c1fb88ee3b6ec9`.