# Mask 2CC4: measured writes and remaining initialization gap

Date: 2026-11-28.

## Observed writes

A new GOG session instrumented the analyzed direct callers of `00484F20`, `00484F60` and state restore `0064A520`. Recording does not require the frame-ready flag, so initial observed writes are included at frame zero. The Prince identity filter is the same as in prior captures.

| Frame | Return address | Before | Set / replacement | Clear | After |
| --- | --- | --- | --- | --- | --- |
| 0 | `0052AAF8` | `2CC4` | set `0020` | `0000` | `2CE4` |
| 0 | `0052C4E5` | `2CE4` | replace `2CC4` | n/a | `2CC4` |
| 1396 | `004F56E5` | `2CC4` | set `0000` | `0220` | `2CC4` |

The last clear is a no-op because neither bit `0020` nor `0200` is set. No state-restoration event was logged for the filtered Prince. This is coverage of the instrumented direct call sites, not proof that no other writes occurred.

The user confirmed the requested New Game / Up / Down sequence. Capture completed and the original research proxy SHA-256 was verified after restoration.

## Loader candidate

The native instructions at `0068A510..0068A542` read a word from a stream pointer, optionally swap its bytes, and write it to a structure field `+0x14`. Neighboring reads fill `+0x10`, `+0x12`, `+0x16`, `+0x18` and `+0x19`. This is a concrete candidate for the earlier initialization missing from the setter trace. Its destination and source stream have not yet been captured for the Prince; it is not yet proven to supply `2CC4`.

## Bit meaning: established versus unknown

`0x2CC4 = 0x2000 | 0x0800 | 0x0400 | 0x0080 | 0x0040 | 0x0004` (bit indices 13, 11, 10, 7, 6, 2).

The verified operational role is a 16-bit selection mask tested against the resolved collision-property word. A zero intersection causes the already measured property rejection when the relevant collision-state bit is set. Individual gameplay meanings of these six bits are **not established**. Their numerical overlap with contact-record flags does not establish shared semantics; these are different fields.

Next required measurement: the `0068A542` destination and source bytes during Prince loading, linked to the loaded resource identity, followed by the property definitions/usages for the six selected bits. No enum names, original-resource origin or full initialization chain is claimed yet. No runtime change was made.

## Evidence

Raw write log, full capture, hook results, probe and launcher, targeted static exports and region assembly: `reports/prince-mask-origin-20261128/`. Related: [candidate mask writers](2026-11-28-prince-collision-mask-writers.md), [captured rejection predicate](2026-11-28-prince-contact-exit-conditions.md).