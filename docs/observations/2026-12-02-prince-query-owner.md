# Query-owner slots and the inactive sampled fallback

> Correction (2026-12-03): the sampled Prince variable block has size 0x12D4. Reads at +1404 and +1470 are outside that block and do not establish behavior-field values or an inactive branch. The owning behavior of these native readers remains unresolved. The snapshot interpretation below is withdrawn; see [bounds and loading verification](2026-12-03-prince-behavior-bounds.md).

Date: 2026-12-02. Read-only static analysis of the GOG executable and reuse of existing Prince context snapshots.

## Caller and argument construction

The identified direct caller of `00583970` is `0063D980`, at `0063DD5D`. Its first argument is an object pointer despite the decompiler's inferred float type. It obtains the behavior data by reading object +18, control +04, then behavior state +44.

The caller loops over three indices, 0 through 2. For index i it reads:

| Field relative to behavior data | Role established by instructions |
| --- | --- |
| +07EC + 4*i | Object reference passed as argument 3 of `00583970` |
| +02A8 + 4*i | Nonzero condition required alongside that object reference |
| +1404 | Base passed to `004A1FA0(3, base, i)` to obtain argument 4 |

The condition offset is +02A8, derived from +07EC minus 0x544; the decompiler's `[-0x151]` is an index in four-byte integers, not a byte displacement. Assembly `0063DD2F..0063DD77` confirms the three-element loop and the four arguments. The owner object is argument 1; the output is a local scalar. A nonzero output sets bit mask 0x04 in behavior field +01B4 and terminates the loop. No gameplay name is assigned to this bit.

## The type-3-capable query is only a fallback branch

`00583970` first calls `0048DD10`. Only when this returns zero and behavior field +1470 is nonzero does it reach `0048D550`. This latter query excludes the resolved argument-3 object. Its origin is the object's position plus the transformed argument-4 vector; it supplies scalar float 0.1, flags 0x02 and capacity 10.

The behavior owner and excluded object need not be identical. The temporary mask change on the owner must therefore not be conflated with the mask taken from the excluded object. Result processing also compares returned objects against fields +0A34, +0198 and argument 3. This fallback finishes with output zero, independently of whether it found candidates. The caller's nonzero result and +01B4 mask 0x04 therefore must not be attributed to this fallback query; the other branch supplies output one.

## Existing snapshots constrain this route

The bounded check reused all 201 `prince-action-deep-context-*.txt` files in the existing `prince-action-deep` capture. It reconstructed address-indexed words from memory rows, checked overlapping rows for conflicts (none), and followed the owner/control/behavior-state chain to the behavior data. It did not interpret missing memory as zero.

- Field +1470 is covered and equals zero in all 201 snapshots.
- Field +1404 is also covered and equals zero in all 201 snapshots; this is only its first word, not a conclusion about the full array or helper semantics.
- The three object-reference slots +07EC/+07F0/+07F4 and conditions +02A8/+02AC/+02B0 are not covered in these snapshots. Their values remain unknown.
- No word equal to `0063D980` occurs in the reconstructed memory; these partial snapshots do not establish that the function is absent from the behavior or that it never executes.

Thus the necessary +1470 condition is false at every sampled instant. This does not prove it cannot become nonzero between samples or in another scenario. It does mean this evidence does not justify claiming an active `CC000423` query through this fallback during the captured menu sequence. The snapshots are not 201 independent executions of the queried branch.

## The other excluded-object resolver

`0049DC70` directly indexes the global array at `00A99474`. Therefore `0049DC70(0)` in `00561340` returns the contents of `00A99474`. The instructions at `0049DC70..0049DC7B` confirm this. This narrows the source of the excluded reference but does not identify its resource key. An association with the Prince still requires a same-session global value and registry mapping or a verified writer.

## Next investigation

Prioritize the writers of `00A99474` and the origin of the object handles stored at behavior +07EC/+07F0/+07F4. For this fallback specifically, find what populates +1470 before requesting a fresh capture. Static incoming references for `0063D980` were empty in this export; indirect behavior dispatch remains unresolved. Follow the behavior/function table instead of assuming a direct native caller or assigning a gameplay name.

If later instrumentation is needed, record the owner key, all three object slots and conditions, +1470, the initial query result, resolved exclusions and effective mask. This should distinguish branch inactivity from property rejection. No new menu manipulation is required by the present findings.

## Evidence and scope

Executable SHA-256: `6587d499f4ea6d0895179f74487045bc2c82a9d4e08a0a5046c1fb88ee3b6ec9`. Private exports, assembly, capture coverage with input SHA-256 values, checker and manifest: `reports/prince-query-owner-20261202/`.

Related: [query origins and exclusions](2026-12-02-prince-query-origins.md), [shape ownership](2026-12-02-prince-shape-capture-users.md). These findings refine candidate selection; they do not validate a live type-3 collision or justify integrating a new collision behavior into Vulkan.
