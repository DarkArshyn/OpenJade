# Targeted Prince local-query capture: no calls in the no-input scenario

Date: 2026-12-04.

## Completed capture

The second attempt completed after the user confirmed the requested menu/New Game/no-input sequence.

All 14 call-site patches reported a verified original E8 target and successful installation: the three selected calls, ten property-lookup calls in the two query readers, and the menu-message observation. The executable SHA-256 was checked before launch. The research copy's original D3D9 proxy was restored and its SHA-256 verified afterward (`e53ee384d005e9189e62b2cb4619a1e4b69c9fe0dfeb2554e2eef492fb8ab5a6`). The original game directory was not changed.

| Observation | Result |
| --- | --- |
| Present observations | 7,713 |
| `0053475C -> 004EE300` | 0 calls |
| `004EE389 -> 0048D550` | 0 calls |
| `004EE418 -> 00489210` | 0 calls |
| Property records within the selected queries | 0 |
| Observer exceptions reported | 0 |
| Parsed trace | 377,520 bytes, no incomplete trailing record |

The menu reader received message type 50, identifier 999, payload `0B0044C9`, at frame 1235 / 9172 ms after probe initialization. The capture then continued for approximately 45 seconds. Eight menu-message records were retained. This probe records presentation indices and wall-clock time; it does not measure animation time or independently identify the exact end of Camera02.

Same-run registry snapshots at the menu marker and later contain Prince `CC000431` (`13F5F590`), model `CC000230` (`13F76D50`), native entry resource `BB000019` (`1534B240`), balcony `30000CD9` (`12416800`) and Camera02 animation `30000CF1` (`0159D140`). Loaded presence is therefore corroborated, but execution of the enclosing `005332E0` entry is not independently counted by this probe.

## Interpretation and limits

The selected branch did not execute during this completed no-input scenario. There is consequently no query return, candidate property or filtering result to connect to an original resource. This is not a zero-result collision query, proof that the branch never executes, or evidence that the scene lacks collisions.

The outer wrapper preserves the four stack arguments visible in assembly, including the argument omitted by one earlier decompiler signature. Property wrappers call the original lookup once and record its result before returning to the caller's filter. Their recording is scoped to the selected local/ray calls, so the lack of property events does not imply absence of property lookups elsewhere. Because neither query executed, the data-bearing paths of these wrappers remain unvalidated by this run; patch installation alone does not validate their observations.

The successful [existing-trace audit](2026-12-03-menu-query-trace-coverage.md) still describes separate Prince/balcony contacts. They must not be used as substitute outputs for this branch.

## Next investigation

Determine whether `005332E0` is dispatched in the no-input/menu and controlled-movement states, then inspect the gates preceding `0053475C`. Static control flow immediately before the call includes the `0x1000A` test and an optional `004EFB40` result; upstream branches also matter. The current trace does not identify which gate prevented entry. Record those conditions before selecting a movement scenario, rather than assuming that a forward press necessarily activates the query. No semantic names are assigned to those bits.

## Evidence

Private source, compiled research proxy, launcher, complete recordings, analysis and hashes: `reports/prince-query-live-20261204-r2/`. Trace SHA-256: `2f8ddbfe5efdd021ac276b6aaa225a89040c817baa82cfd82a68e1ecd83e8388`.