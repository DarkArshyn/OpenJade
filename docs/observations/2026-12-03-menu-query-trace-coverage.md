# Existing trace coverage for the Prince-owned local query

Date: 2026-12-03.

## Result

The existing recordings inspected here do not establish execution or a returned result for `005332E0 -> 004EE300 -> 0048D550 / 00489210`. The [loaded-owner evidence](2026-12-03-menu-query-owners.md) remains valid, but cannot be upgraded to an observed query hit. No object, triangle or property can presently be attributed to this query from these recordings.

## Bounded audit

The checker selected 45 probe sources under local `prince-*` session directories containing both file logging and patching infrastructure. It examined 1,190 associated text/binary files, totaling 490,278,854 bytes, excluding graphics payloads, resource registries, variable/context snapshots and named static data. Exact paths, hashes and exclusions are retained privately. This is a bounded session audit, not an inventory of every historical capture.

It searched function addresses `005332E0`, `004EE300`, `0048D550`, `00489210`, `006CB080`, `006C8BE0`, and the three call/return pairs:

| Call instruction | Return address | Target |
| --- | --- | --- |
| `0053475C` | `00534761` | `004EE300` |
| `004EE389` | `004EE38E` | `0048D550` |
| `004EE418` | `004EE41D` | `00489210` |

No searched address occurred in the selected logs, including four-byte-aligned little-endian words in binary files. None of the 45 selected probe sources contained an explicit hexadecimal address matching this set. A complementary search of report files named as select/event/trace logs or call CSVs also returned no match for the selected query addresses.

These facts do not prove non-execution. The probes did not directly instrument this branch; address scans cannot recover calls that were never logged, indirect dispatch encoded differently, or unrecorded return values. Binary absence is a coverage observation, not a decoded negative query result.

## What can still be linked to original resources

The existing `prince-contact-exit` recording supplies a separate, valid contact chain:

| Evidence | Observed or source-derived value |
| --- | --- |
| Stage-31 records around `006C3240` | 4,644 records, all actor `CC000431`, other object `30000CD9` |
| Original target object | `Menu3D_FarahRoom_Balcony.gao` |
| Original collision references | `30000CD9 -> 30000D18 -> 30000D19` |
| Original geometry group | One group, 130 triangles, selector 368 (`0170`) |
| Original property table | `CC000228`, selected entry offset 1152, first u32 `00030000`, low u16 `0000` |
| Recorded triangle-42 marked responses | 766 of 3,397 response calls; flags `800010A1` |
| Recorded predicate inputs for those 766 | Lookup executed, non-null result, low bits zero, mask `2CC4` |

The counts and predicate fields were checked in the existing binary records. Resource links and entry layout reuse the established [source inspection](2026-12-02-menu-collision-links.md) and [property-table analysis](2026-12-02-prince-property-table.md); no archive extraction was repeated. The original [response-call analysis](2026-11-28-prince-contact-exit-conditions.md) documents the per-contact matching and the early-exit decision.

The property selector comes from the group, not triangle number 42. The earlier capture did not retain the complete live table or lookup key, so source agreement is not a new byte-for-byte proof of the runtime table. Most importantly, these records come from the instrumented `006C739D -> 006C3240` and `00690D6F -> 006C3ED0` paths. They cannot be relabeled as results of `004EE300` or its local/ray queries.

Prince shape `CC000423` still has source selector 54 and low word `0020`, but no effective lookup or geometric hit against that shape is established here. Its source value must not be substituted for the balcony property.

## Next concrete measurement

The missing evidence requires a new, narrow probe rather than another pass through the same contact captures. Record the three call sites above, with same-session owner/resource resolution and entry/exit pairing. Preserve the local query's actual return count and bounded output array; record the fallback ray only when it executes. Resolve candidate object/shape, source selector, live property word, effective mask and filtering decision inside the relevant query reader, before rejection. Capture loaded model identity and verify patch success separately from branch activity.

Prerequisites are the hash-verified research executable, a same-run resource registry and explicit menu/Camera02/balcony phase markers. Begin with the existing no-input transition scenario; request controlled movement only if the branch needs activation. A completed run with no branch hit would constrain that scenario only. No new game session or engine modification was performed for this audit.

Private checker, file-level audit and contact cross-check: `reports/menu-query-traces-20261203/`.