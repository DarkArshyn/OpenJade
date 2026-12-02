# CC000423 in existing captures: installed on the Prince, active consumer unresolved

Date: 2026-12-02. Reanalysis of existing captures only.

## Runtime ownership established

The source reference is now corroborated by memory captured in session `prince-action-deep`. Its registry identifies object `CC000431`, list `0A00005F` and shape `CC000423`. The context dump independently contains the pointer chain below (all offsets are bytes, pointer reads are 32-bit):

| Read | Captured result |
| --- | --- |
| Prince object | `153EF590` |
| read_ptr(object + 18) | `153F07F0` |
| read_ptr(previous result) | `153ABDF0` |
| read_ptr(previous result + 08) | `153ABE50`, list `0A00005F` |
| read_ptr(list + 04) | `153ABE60`, array of shape pointers |
| read_ptr(array) | `15406DB0`, shape `CC000423` |

The list header is `0000FF01`: one shape, activation byte FF. The registry associates the list with loader `00689AD0` and the shape with `00688EA0`. Addresses are session-specific; no pointers were joined across sessions.

The label `animation_root` in the old dump is an instrumentation label, not evidence that the shape controls animation. The pointer block contains multiple component links. The independent chain plus registry establishes that the loaded shape is installed on the Prince, rather than merely present in source data or in the registry.

The bounded registry search found `CC000423` in 48 local registry snapshots with the expected 5000-by-20-byte record layout. Snapshot count is not a count of independent gameplay validations. Text matches were used to locate candidate dumps, not treated individually as dereference or execution evidence. The concrete chain above was checked from complete hexadecimal rows, including consistency of overlapping memory ranges.

## What the contact captures actually observe

Eight existing `prince-*/*primitive.bin` files contain stage-31 records for the instrumented call to `006C3240`. Their recorded actor/other pair is always **CC000431 / 30000CD9** (Prince / balcony). Per-file counts are retained in the private summary; scenarios and durations differ.

This probe filters for the Prince as the moving actor and instruments a selected sphere/triangle path. It does not record every shape consumer, reverse actor/obstacle pairing, ray query or other type-specific dispatch. Therefore these records do not show `CC000423` being tested and do not prove that it is unused.

The inspected native path `006C71F0` reads shape lists from the **other** object (context +70), while the moving actor supplies its separate primitive structure. Consequently the installed Prince shape list must not be confused with the three moving sphere primitives measured against the balcony. The captures do not establish self-collision, a runtime lookup of property key 54, or a link between that property and an animation transition.

## Next boundary

The owner is resolved: Prince.gao. The executing consumer is not resolved by the captured events. Next, inspect the static callers that read an object's shape-list component and dispatch type 3, prioritizing queries where the Prince can be the target. Use their call sites to check whether existing event traces cover them before proposing new instrumentation.

If a new trace is needed, it should be bounded to the runtime pointer resolved for `CC000423` and record the caller, both object identities, query kind and property lookup result. Repeating the current Prince-as-mover sphere/triangle probe would not answer this question.

## Evidence and validation

Private evidence: `reports/shape-capture-users-20261202/`, including the verified owner chain, per-session registry findings, stage-31 counts, analysis scripts and the exact context/registry pair used for the chain. Context SHA-256: `670b1815f7a843fe5656380168caa3994ee7518cc16352f67162b1a85fa509a2`.

Pointer-chain assertions and the contact-record analysis completed successfully. No new game session, runtime modification, GPU validation or performance measurement occurred.

Related: [source reference inspection](2026-12-02-menu-collision-links.md), [property table](2026-12-02-prince-property-table.md).

Follow-up: [type-3 target-query readers](2026-12-02-prince-type3-readers.md) identifies static consumers and their skip predicates; runtime use against the Prince remains unverified.
