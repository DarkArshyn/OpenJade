# Prince contact objects and triangle identifiers

Date: 2026-11-27. Partial corrected GOG capture.

## Capture qualification

The first identification probe compared object pointers with registry storage addresses rather than their dereferenced loaded-object pointers. Its resource-key fields are invalid and must not be used for resource identification. The corrected probe dereferences registry entries and records both pointers and resolved keys.

The corrected run was interrupted: no completion marker was present when work resumed, and neither game nor runner process remained. Its available files were preserved and the research proxy restored to the verified pre-capture hash. The requested sequence was Up then Down, but the user did not confirm this second run's actual inputs. Do not treat it as a complete or precisely timed repetition of the previous experiment.

## Resolved objects

All **8,650 recorded contacts** resolve the same pair:

- `CC000431`: `Prince.gao`.
- `30000CD9`: `Menu3D_FarahRoom_Balcony.gao`.

The names and balcony collision link are independently documented in the [initial native grounding study](2026-11-15-prince-native-ground.md). The balcony refers through `30000D18` to collision geometry `30000D19`, which has 130 triangles in the bounded decoder.

## Triangle observations

The contact field at +0x34, previously verified against the source ground triangle, has these values:

| Sampling stage | Triangle | Records |
| --- | ---: | ---: |
| After preprocessing, first phase | 10 | 1508 |
| After preprocessing, first phase | 11 | 13 |
| After preprocessing, first phase | 12 | 594 |
| After preprocessing, first phase | 42 | 586 |
| Before second-phase selection | 10 | 1541 |
| Before second-phase selection | 11 | 1243 |
| Before second-phase selection | 12 | 1813 |
| After second-phase selection | 10 | 758 |
| After second-phase selection | 11 | 4 |
| After second-phase selection | 12 | 590 |

Counts describe records, not unique impacts. The capture includes movement actions 16, 4, 3 and 17 as well as idle and turning states. Its last action resets mean it must not be treated as one uninterrupted action sequence.

The selected support is therefore not always triangle 10. Triangle 42 is observed in preprocessed records, but this alone does not prove that its correction was applied: masks and later processing still matter. Its geometric role is not established here.

## Remaining validation

Compare selected triangles 10, 11 and 12 with original-resource geometry and the captured actor positions. Trace the application of triangle-42 records with flags and call order before attributing horizontal corrections to that surface. No general collision fidelity or runtime gameplay implementation is claimed.

## Evidence

Private probe source, binary capture, logs, `resolved-contacts.json` and hashes are archived under `reports/prince-contact-objects-fixed-20261127/`. The source records are 128 bytes: resource keys at +0x10/+0x14, original 64-byte contact at +0x20, and phase at +0x04. Thus the source triangle field is at record +0x54.

See [contact record interpretation](2026-11-27-prince-contact-records.md) and [phase-boundary corrections](2026-11-27-prince-contact-corrections.md).