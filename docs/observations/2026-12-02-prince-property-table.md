# Balcony collision property table: source loading and selected key

Date: 2026-12-02.

## Loading chain

`00688EA0` reads the first resource word as a reference and registers `00688C50` to resolve the shape's table field at `+4`. `00688C50` reads a count, allocates a four-byte key array and a sixteen-byte entry array, then fills both from the referenced resource. This matches the table consumed by `006C3ED0`.

The property resource layout in the inspected PC data is: count u32, count keys u32, then count entries of 16 bytes. The loader transfers three u32 fields, two bytes and a final u16 per entry. The later filter uses the low u16 at entry offset zero; do not treat all remaining bytes as zero or as the same mask. Lookup stamps a key at entry +0x0E, which is distinct from the tested property word.

## Original-resource result

The previously verified geometry `30000D19` begins with reference **CC000228**. That resource contains **59 sorted unique keys** and is **1184 bytes**, exactly `4 + 59*4 + 59*16`.

- Geometry SHA-256: `32c19b2ce96d828d0f60d417a9a623d43edde1d682466e0c8e7db32337d23ba2`.
- Table SHA-256: `efb2a1997e62e4700f30d07a3e614438dc14897d228acbab2265743edbd72bf2`.

The geometry has one group containing 130 triangles. Its serialized group header is count u16 = 130, auxiliary u16 = 0, property key u32 = **368 (0x170)**. The loader preserves this key at runtime group +4; `006C3240` selects the group for context +0x88, and `006C3ED0` reads that field as its search key. Thus the group key, not triangle index 42, selects the property.

The entry for key 368 begins at table resource offset **1152**. Its low property word is **0000**, so `0000 & 2CC4 == 0`. Its first u32 is **00030000**, demonstrating why a nonzero entry is not necessarily a nonzero filtering word.

This source-derived result is consistent with the earlier runtime capture's zero property word and rejection. The earlier capture did not retain the lookup key/table bytes, so this is not a new byte-for-byte proof of the live table or evidence that no runtime mutation can occur.

## Nonzero properties exist, but are not selected here

| Table key (decimal) | Resource byte offset | Low property word | Intersection with 2CC4 |
| --- | --- | --- | --- |
| 47 | 464 | 2000 | 2000 |
| 48 | 480 | 0800 | 0800 |
| 49 | 496 | 0400 | 0400 |
| 50 | 512 | 0004 | 0004 |
| 55 | 592 | 0040 | 0040 |
| 58 | 640 | 0080 | 0080 |

These are source entries and arithmetic results, not observed contacts or semantic names for the six categories. The balcony's group selects none of these keys. Assigning one to triangle 42 for testing would alter original behavior and is not proposed.

The focused inspection considered only the two already used decoded bundles and shapes referencing `CC000228` with the supported type-5 geometry layout. Exactly one matching shape was decoded: `30000D19`. No matching candidates were rejected by the bounded parser. Its 1240 trailing bytes remain outside this group inspection. This is not a complete scene/archive inventory or proof that other shapes cannot select nonzero properties.

## Next investigation

The immediate next target is identifying another original shape/group using a nonzero table key, starting from the scene's known collision references and resolving only those resources. Do not repeat the same balcony capture expecting a different category. Once a candidate is identified, instrument its lookup to link resource, group, triangle, key, live entry word, actor mask and branch outcome in one record. Verify table construction/loading in that run if mutation remains possible.

No animation-state relationship is established by this loading result. The known set/clear caller and sphere-center configuration remain separate evidence.

## Validation and evidence

The focused source parser checked exact table length, sorted unique keys, the balcony group header and the zero selected word. Static exports were read-only and hash-gated. No new GPU test, gameplay capture or collision runtime integration was performed.

Private evidence and script: `reports/prince-property-table-20261202/`, including resource hashes, entries, scoped scan coverage and native exports. Existing source resources remain unchanged and outside publication.

Related: [setup context](2026-11-29-prince-property-context.md), [captured rejection](2026-11-28-prince-contact-exit-conditions.md), [triangle geometry](2026-11-28-prince-triangle42-geometry.md).

Follow-up: [menu collision-reference inspection](2026-12-02-menu-collision-links.md) finds no nonzero triangle group in the bounded source scope, but resolves a nonzero property on the Prince's type-3 shape.
