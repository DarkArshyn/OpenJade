# Meaning and validity of triangle-42 flags 800010A1

Date: 2026-11-28.

## Main finding

`800010A1` is not an alternative penetration correction. `00690B30` can return successfully after OR-ing `0x80001000` into the flags at `00690D9C`, without initializing its correction output. The caller `006C26A0` nevertheless passes its local correction buffer to `0068F540`, which copies it into record `+0x14..+0x1C`. Consequently that field is not a newly computed response on this early-return path.

Across all 334 triangle-42 records with this flag in the existing capture, the twelve correction bytes equal those of the immediately preceding emitted record. This is consistent with reused local-buffer contents and explains why fitting a sphere-penetration formula to these values failed. It is not proof that an arbitrary previous record should be reused as gameplay behavior.

## Flag construction

| Bits | Verified construction in the inspected path |
| --- | --- |
| `0x01` | `00686110` sets this after its sphere-diameter segment intersects the triangle via `00685DC0`; consistent with the independently established face cases. |
| `0x20` | `006C26A0` ORs this after a successful current-position sphere/triangle test. |
| `0x80` | `00690B30` assigns this in the middle normal/up-direction threshold category (as opposed to `0x40` or `0x100000`). |
| `0x80001000` | Early-exit marker written at `00690D9C`, before correction construction. |

Their union is `0x800010A1`. These are operational descriptions, not recovered original enum names.

Two inspected routes reach that early exit: a collision-property mask condition involving collision structure `+0x16` bit 4 and the triangle property mask; or a nonpositive previous-center/contact-point signed projection in the normal direction. The assembly compares the dot product to the native threshold at `007A5D80`. The existing capture lacks the exact entry contact point and collision-property state needed to distinguish those routes for each record. No per-record route claim is made.

`0x1000` also has a separate use in `0068F540`: among matching side-contact candidates, it marks one based on squared correction magnitude. Therefore `000010A1` must not be conflated with the `800010A1` early exit, and `0x1000` alone does not establish an uninitialized correction.

## Application and implementation consequence

The previously inspected application mask `800F3000` rejects `800010A1`. Its correction bytes must be treated as invalid for geometric reconstruction or a future response implementation. The current-position face formula remains applicable to the separately verified unmasked `000000A1` records. This resolves the apparent mismatch for the 334 marked records without adding any correction constant.

No Rust runtime behavior was changed. A narrower native entry capture would be needed to identify which early-exit condition fires in each case.

## Evidence

Targeted GOG decompilation and assembly for `006C26A0`, `00690B30`, `0068F540`, `00686110`, plus the byte-comparison script and result, are archived under `reports/prince-contact-flags-20261128/`. The analysis uses the existing [sphere-attribution capture](2026-11-28-prince-sphere-contact-attribution.md) and explains the limitation recorded in the [geometric reconstruction](2026-11-28-prince-triangle42-geometry.md).
