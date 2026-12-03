# Behavior variable loading and correction of the +1470 attribution

Date: 2026-12-03. Original resources and read-only GOG executable analysis.

## Result: +1470 is outside the identified Prince variable block

The previously observed Prince instance is linked to definition-variable resource `BB000032`. Its descriptor/default block declares **0x12D4 bytes**. Offset **0x1470** is 0x19C bytes beyond that extent. It has no established serialized definition in this resource and must not be interpreted as a Prince variable using this instance's data pointer.

This corrects the earlier claim that 201 snapshots showed an inactive Prince +1470 condition. They showed addressable zero words at data-pointer +1470, without validating the allocation boundary or the behavior owner of the native readers. Such words do not establish a field value. The same objection applies to the reported +1404 word. The static field uses in `00583970` and `005706F0` remain valid for their actual owning behavior, which is not yet identified.

## Serialized definition layout verified here

For `BB000032`:

| Payload location | Observed content |
| --- | --- |
| +0004 | 0x13E0 descriptor bytes, 424 records of 12 bytes |
| +0008 | Descriptor array: offset u32, count/dimension word u32, type u16, flags u16 |
| +13E8 | 424 following name/hash entries |
| +1A8C | Default-buffer size 0x12D4 |
| +1A90 | Default-buffer data |

The earlier validated idle ranges fall within this extent. Their bounded byte matches are not invalidated. No descriptor with offset +1470 was found. A bounded check of uniquely available OVA resources referenced by the existing registry also found no exact +1470 descriptor; this does not exclude fields inside arrays, other resources or other behavior instances.

## Generic initialization chain

The captured registry associates `BB000032` with callback `0045F2A0`. `00460470` reads model resource pairs and dispatches `.ova` references to this callback. `004606F0` constructs the 0x58-byte instance, resolves its model reference into instance +00 and optional instance-specific variables into +50.

`0045F2A0` reads the descriptors and serialized default data, using type sizes and dimension headers. It stores the declared default-buffer size at loaded-variable-descriptor +04. Its diagnostic identifies variable loading; it is not a direct write to a hard-coded +1470 field.

`0045EDD0` allocates both instance +40 (initial variables) and +44 (live variables) using that descriptor +04 size. It either copies model defaults into +40 or invokes `0045EC00` when instance overrides are present. The latter helper's complete override semantics are not decoded by this investigation; the allocation extent is established before that branch.

`00463240` copies variables from +40 (or model defaults as fallback) to +44 using each descriptor's offset, element count, dimension headers and type size. It does not add a prefix that would relocate the Prince fields into +1470. The independent instance-duplication path `00463790` also allocates +40/+44 from the same size field.

Thus generic initialization is established for the identified block, but it does not initialize a +1470 member of that block. It would be incorrect to invent a zero default or a resource key for this offset.

## Next investigation

Resolve the owning model/function registration for `0063D980`, `00583970` and `005706F0` before applying their offsets to an object. Then follow that model's OVA definition and instance overrides. A shared native caller or a query that can target the Prince does not imply that the caller uses the Prince's variable layout.

Do not watch the Prince's allocation at +1470 or request a new movement capture based on the withdrawn attribution. The original objective remains finding a verified query against shape `CC000423`; no such live query is established here.

## Evidence

Private exports, source resource, bounded inspection script, assertions and hashes: `reports/prince-behavior-bounds-20261203/`. Executable SHA-256 checked by exporter: `6587d499f4ea6d0895179f74487045bc2c82a9d4e08a0a5046c1fb88ee3b6ec9`.

Related: [query owners](2026-12-02-prince-query-owner.md), [writers](2026-12-02-prince-query-writers.md), [bounded idle defaults](2026-11-23-prince-idle-init-return.md). No engine implementation changed.
