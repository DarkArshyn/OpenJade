# Prince position corrections after movement

Date: 2026-11-27. GOG balcony capture.

## Measurement

The probe records the Prince around three consecutive scene phases after movement integration. It compares position and available animation-reference translations, retaining pointer identity checks. No arguments or game calculations are changed.

| Phase | Paired calls | Calls with any measured change | Maximum position correction |
| --- | ---: | ---: | ---: |
| 006B1C60 | 5741 | 2604 | 0.145009994507 |
| 006E7710 | 5741 | 4458 | 0.000999689102173 |
| 006AF550 | 5741 | 0 | 0 |

## Recorded sequence and corrections

The user confirmed the requested sequence: brief Up, about one second held, brief Down, about one second held, then released inputs. Exact physical key timing was not measured. All nine hooks installed successfully.

The largest correction in 006B1C60 occurs at frame 1 in action 1: +0.1450099945 on Z, also reflected in the animation references. It must not be presented as the maximum during walking. Among changed records in actions 16, 4, 3 and 17, 281 calls to this phase change a measured field; maximum absolute position corrections by axis are X 0.0412368774, Y 0.0097594261 and Z 0.0030102730. These maxima may occur on different frames.

For 006E7710, 428 changed records occur in those actions, with maximum absolute position corrections X 0.00000762939, Y 0.000000476837 and Z 0.0008004904. Its exact role is not established by this boundary capture alone.

No measured position or reference translation changes across 006AF550. This does not exclude velocity or other state changes.

The research proxy DLL was restored to its pre-capture SHA-256 `e53ee384d005e9189e62b2cb4619a1e4b69c9fe0dfeb2554e2eef492fb8ab5a6`.

## Interpretation

These are phase-boundary differences, not a trace of every internal contact. A zero net position change does not establish that no contact was detected or that no intermediate correction occurred. Nonzero changes must be linked to a contact and its geometry before general collision behavior is claimed.

No general collision solver or playable character implementation is validated by this capture. See the [movement branch measurement](2026-11-27-prince-movement-branches.md) for the preceding integration stage.

## Evidence

Private evidence is archived under `reports/prince-contacts-20261127/`: probe source, verified hook log, binary stages, per-frame `contact-results.json`, analysis script and hashes. Run `python prince-contacts-20261127/measure_prince_contacts.py` from `reports/` to reproduce the comparison. The capture launcher retains private-session dependencies and is not a portable clean-checkout command.
