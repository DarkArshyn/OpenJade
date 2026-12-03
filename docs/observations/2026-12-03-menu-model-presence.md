# SandGuard model presence in existing menu captures

Date: 2026-12-03. Read-only reuse of existing registry snapshots.

## Result

The model identified in the [owning-model investigation](2026-12-03-query-model-owner.md) is not found in the inspected menu-related registry snapshots. Its associated sword-sparks resource is present, which must not be interpreted as evidence that the SandGuard model is active.

| Resource | Role | Snapshots containing key |
| --- | --- | --- |
| `320007AF` | Model resource list | 0 / 48 |
| `320007AE` | Model variable definition | 0 / 48 |
| `32000875` | Registered OFC entry leading to `0063D980` | 0 / 48 |
| `32002177` | Identified SandGuard behavior instance | 0 / 48 |
| `32002176` | Its variable overrides | 0 / 48 |
| `32001825` | `ACT_SandGuard_02.gao` | 0 / 48 |
| `2E005831` | `GFX_SwordSparks.gao` | 48 / 48 |

Every examined snapshot also contains Prince object `CC000431`, shape `CC000423` and camera-animation resource `30000CF1`. Each snapshot contains 3,721 nonzero-key records in a fixed 5,000-record export. The sparks resource has loader `0067DF50` and a nonzero captured slot value in every snapshot. These are resource/registry observations, not draw calls or execution traces.

## Scope and reproducibility

The checker enumerated existing `*registry.bin` files directly within the local research session directories, excluding the runnable game copy, synced sources and the older foundation checkout. All 48 found files match the established 100,000-byte format: 5,000 records of five u32 words (key, slot, loader, auxiliary word, captured slot value). There were no rejected-size files. It compared keys at record boundaries rather than searching arbitrary bytes or equating pointers across sessions.

The report records each path, SHA-256, control keys and exact matching rows. The probe sources examined for the action-deep and contact-exit sessions corroborate fixed-capacity registry traversal. The evidence does not establish a complete timeline, a global registry-count bound, or the absence of a later load outside the sampled interval. The 48 snapshots must not be presented as 48 independent runtime validations of the same query.

## Decision for the menu work

Do not continue the SandGuard weapon-query branch as a menu collision implementation target on this evidence. No loaded instance of this model or invocation of its entry has been established in the menu captures. The sword-sparks resource alone neither identifies its owner nor proves visible emission.

Return to callers belonging to behaviors confirmed in the menu. Before assigning offsets or designing another probe, verify the caller's registered resource, owning model and variable-buffer extent. The original task of finding an effective query against Prince shape `CC000423` remains unresolved; these negative observations narrow the search rather than validate a collision behavior.

## Evidence

Private per-snapshot results, checker and hashes: `reports/menu-model-presence-20261203/`. No original resources, captures, engine code or README files were modified by this check.