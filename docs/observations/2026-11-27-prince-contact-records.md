# Prince contact records and correction selection

Date: 2026-11-27. Targeted static analysis following the [live correction capture](2026-11-27-prince-contact-corrections.md).

## Established record fields

The scene holds a record array at +0x2A4 with count +0x25C. The inspected routines use a **0x40-byte stride**.

| Offset | Verified use in inspected code |
| --- | --- |
| +0x00 | Object receiving a correction |
| +0x04 | Other object involved; may be null |
| +0x14, +0x18, +0x1C | Translation correction applied by 00690260 |
| +0x20, +0x24 | Components used for an additional horizontal adjustment in a conditional path; do not label the whole vector a verified normal yet |
| +0x30 | Flags used to filter and classify records |
| +0x3C | Float used to select and interpolate the second-phase correction |

No triangle index is established by this layout. In particular, unknown fields must not be interpreted as resource IDs or triangle indices without tracing their writers.

## First correction phase

`00690260` calls `0068FBB0` before applying records. That preprocessing can combine, replace and suppress records. For eligible non-parented objects, 00690260 adds the vector at record +0x14 to object translation and updates the animation references when applicable. Further conditional adjustments exist after this pass.

Consequently, summing a record array captured only at the outer phase exit would not reliably reconstruct each applied correction: records may already have changed, and later adjustments may add more displacement. The next probe must observe records at the application boundary, preserving order and the phase's retry index.

## Second correction phase

`006E7710` builds two transforms through `006E5E60`, iterates candidate objects through `006E7590`, then calls `006E61F0`.

`006E61F0` considers newly added records, selects a flag class (0x40, 0x80 or 0x100000), excludes records with 0x2000 set and selects the lowest +0x3C float among qualifying records. With a positive selected value t, it sets position to:

    position = (1 - t) * transform_A.translation + t * transform_B.translation

It retains the selected record and propagates the resulting position correction to the animation references where eligible. This is evidence of a geometry-dependent interpolation path, not a fixed vertical offset. The meaning and range of t must be verified at runtime before calling it a time of impact or distance fraction.

## Validation boundary and next probe

The previous live capture establishes corrections at the outer phase boundaries. The static analysis above identifies their consumers but does **not** identify the actual other objects or triangles in that capture.

Record the Prince's correction application with both object pointers, full 0x40-byte record, pre/post position, selection flags and interpolation transforms. Resolve object pointers through the loaded original-resource registry. Trace geometric contact creation separately to locate the triangle identifier or vertex pointers. Do not reuse the previously established initial ground triangle as the explanation for every subsequent contact.

No additional game session was run for this analysis. Collision fidelity remains unvalidated, and no runtime collision implementation was added.

## Evidence

Private original-binary exports are archived under `reports/prince-contact-records-20261127/`, with hashes in `manifest.json`. The exports cover 00690260, 006E7710, 006C71F0, 0068FBB0 and 006E61F0 from the existing GOG executable analysis. Public findings distinguish field uses established from the binary from semantic labels still requiring runtime evidence.