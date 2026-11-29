# Captured early-exit conditions for triangle 42

Date: 2026-11-28.

## Result

All **766** triangle-42 `800010A1` records in this new capture take the collision-property rejection route. None takes the previous-center signed-projection route. All 766 emitted records match a captured call by frame and contact insertion index; there are zero unmatched emissions among 3,397 captured response calls.

The hook wraps both calls to `00690B30` from `006C26A0` (`006C2840`, `006C2A09`). A separate hook observes the actual return of the property lookup at `00690D6F`; it does not perform an extra lookup. The per-call record retains entry flags, output flags, return value, input point/normal, previous/current centers, property bits and mask, and native threshold.

## Observed predicate values

- Collision byte at structure `+0x16`: `0x04` in 383 calls, `0x14` in 383 calls. Bit `0x04` is set in every case.
- Property lookup actually executed: 766/766.
- Collision mask at `+0x14`: **11460 (`0x2CC4`)** throughout.
- Recorded property bits: zero throughout; null property pointers: **0/766**. A null pointer is represented with zero bits in the recorder, so the pointer must be checked before interpreting those bits.
- Thus the native predicate `property == NULL || (property_bits & mask) == 0` holds for all marked calls.
- The alternative signed projection `(previous_center - contact_point) dot normal` is **0.4949993848 to 0.5724704205**, versus captured native threshold **0**. It would not satisfy the nonpositive-side rejection in any of these cases; the earlier property branch already exits before this test.

The observed property lookup plus its predicate establishes the route without guessing from the final flag alone. The earlier explanation that there are two possible routes remains correct, but only one is exercised here.

## Scope and evidence

The user confirmed New Game, waiting for the balcony camera, brief Up plus approximately one second Up, then brief Down plus approximately one second Down. The capture reached its completion marker; all sixteen hooks reported success. The research proxy was restored and its original SHA-256 verified.

This result applies to the **new 766 records**, not retroactively to the earlier 334 records whose missing inputs cannot be recovered. Repeating the same requested sequence does not establish identical frame-by-frame execution.

`reports/prince-contact-exit-20261128/branch-summary.json` lists the classification and predicate inputs for each record. Raw capture, instrumentation, launcher, analyzer and hashes are archived alongside it. No Rust collision behavior was changed.

Next: determine the meaning and initialization of mask `0x2CC4` and the triangle property lookup result before giving this rejection a gameplay-specific name.

Related: [flag construction](2026-11-28-prince-contact-flags.md).