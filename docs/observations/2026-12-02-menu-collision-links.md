# Menu collision references: balcony group and Prince nonzero shape property

Date: 2026-12-02. Source inspection and targeted native static analysis only.

## Scope and method

The inspection enumerated 109 version-10 GAO records in the existing decoded menu bundle `FF000CB9`, resolving candidates against that bundle and the already used Prince bundle `FF0C0226`. It did not scan the full game archive. Record presence is not proof of active scene membership.

The native list loader at `00689AD0` supports a four-byte single-key representation and a longer representation containing four header bytes followed by a key array whose count is the first byte. Both forms resolve shapes through `00688EA0`. The longer form preserves the activation byte; the measured lists have header bytes `01 FF 00 00`.

The inspection looked for bounded list layouts resolving to supported shape headers (types 1, 2, 3 or 5) and a resolvable property table or sentinel. It then searched GAO payloads for those list keys. This is a candidate-reference search, not a complete GAO optional-field decoder; unresolved external resources, alternate layouts and runtime-generated shapes are outside coverage. Serialized GAO flags were not equated with runtime object flags.

## Known reference chains

| Owner | List | Shape | Property selector | Result |
| --- | --- | --- | --- | --- |
| `30000CD9`, Menu3D_FarahRoom_Balcony.gao | `30000D18` | `30000D19`, type 5 | One group, 130 triangles, key 368 | Low property word zero |
| `CC000431`, Prince.gao (separately resolved known actor) | `0A00005F` | `CC000423`, type 3 | Primitive key 54 | Low property word `0020` |

Among the 109 menu GAOs, only the previously verified balcony link matched these bounded list candidates. The union of the two bundles supplied two candidate lists, including the Prince's list. The Prince source payload ends with `0A00005F` at byte offset 4560. Its list explicitly references `CC000423`.

No triangle group selecting a nonzero property was found within this scope. This is a negative bounded result, not a claim that the full game or all runtime scene objects lack such groups.

## Nonzero property found on the Prince shape

`CC000423` is 34 bytes, begins with table reference `CC000228`, has type byte 3 and flags byte `15` (hex), and stores selector **54** at source offset 6. The native loader's type-1/2/3 path places this selector at the primitive-data field read by the lookup's non-mesh fallback. This resource is not a type-5 triangle group; no triangle number can legitimately be attached to this result.

Table `CC000228`, key 54, entry byte offset **576** contains low word **0020**. Its intersections are:

- `0020 & 2CC4 = 0000`.
- `0020 & 2CE4 = 0020`.

Shape SHA-256: `13960d7a1e7ecc613fb5143db0aee0e4ec6d05ba89c54b20780a95be58d4c452`.

The temporary actor mask `2CE4` was observed in the earlier [mask-write trace](2026-11-28-prince-mask-origin-progress.md). The arithmetic above does not establish that this mask was tested against the Prince's own shape, that a self-contact occurs, or that the change is caused by an animation state. No semantic name is assigned to bit 0020.

## Next validation boundary

Do not change original group keys or repeat triangle-42 contact capture to manufacture a nonzero case. A useful next measurement is a bounded runtime inventory of the loaded objects' collision lists and actual property lookups, retaining both participants, shape identity/type, group or primitive selector, live property word, mask and branch outcome. Start with existing object-binding captures to establish whether `CC000423` is installed and what consumes it. Only then choose a dynamic scenario if the existing captures lack those fields.

That separates three possibilities still open: additional collision resources loaded outside these bundles; runtime changes to a property/list; or no eligible nonzero triangle group in this menu scene. The desired resource/triangle/nonzero-filter validation remains incomplete. The generic filter operation and the zero-property balcony result remain valid independent findings.

## Evidence and checks

The script was rerun with both bundles, verified the Prince's terminal reference, list target, shape type/table and selected table entry, and saved per-object candidate coverage and source hashes. `00689AC0` did not yield a usable export; the coherent list-loader instruction region begins at `00689AD0`. Ghidra used read-only mode. No new game session, Rust change or GPU test occurred.

Private evidence: `reports/menu-collision-links-20261202/`. Related: [table loading and balcony key](2026-12-02-prince-property-table.md), [Prince setup context](2026-11-29-prince-property-context.md).

Follow-up: [existing-capture ownership check](2026-12-02-prince-shape-capture-users.md) confirms the shape is installed on the Prince; an executing consumer remains unobserved.
