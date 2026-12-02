# Prince collision mask: initial caller and bit-level limits

Date: 2026-11-29.

## Initial caller

A new 45-second GOG startup capture records the stack at the hardware watchpoint immediately after the first nonzero mask write. At `00484F50`, the return address is **0059DABB** and the next three stack words are object `153EF590`, set bits `00002CC4`, clear bits `00000220`. The watched collision structure is `153EF5F0`, loaded from resource `0A00000F` with mask zero. Allocation addresses are session-specific.

The matching native call sequence is:

| Address | Operation |
| --- | --- |
| `0059DAA6` | Load the object pointer from global `00ABC930` into EAX |
| `0059DAAB` | Push clear bits `0x0220` |
| `0059DAB0` | Push set bits `0x2CC4` |
| `0059DAB5` | Push object EAX |
| `0059DAB6` | Call mask modifier `00484F20` |
| `0059DABB` | Return address captured by the watchpoint |

Thus the caller supplies a literal constant, rather than constructing six independent conditions. The modifier writes at `00484F4C`:

`new_mask = (old_mask & ~0x0220) | 0x2CC4` (16-bit result).

The measured initial result is `0000 -> 2CC4`. Later observed calls temporarily add `0020`, then replace the mask with `2CC4`. The previous scan searched only instructions already recognized by Ghidra; this direct call was outside that coverage. It was not evidence of an indirect call or absence of an immediate constant.

## Individual bits

The independently verified consumer tests intersection with the resolved collision-property word. The following table states the precise selection contribution; gameplay category names are not established.

| Bit (zero-based) | Mask | Verified selection contribution | Gameplay meaning |
| --- | --- | --- | --- |
| 2 | `0004` | Accepts a property word containing bit 2 at the intersection test | Unknown |
| 6 | `0040` | Accepts a property word containing bit 6 at the intersection test | Unknown |
| 7 | `0080` | Accepts a property word containing bit 7 at the intersection test | Unknown |
| 10 | `0400` | Accepts a property word containing bit 10 at the intersection test | Unknown |
| 11 | `0800` | Accepts a property word containing bit 11 at the intersection test | Unknown |
| 13 | `2000` | Accepts a property word containing bit 13 at the intersection test | Unknown |

Any one shared bit makes the intersection nonzero. This passes only this predicate, not all collision checks. Clearing `0220` removes bits 5 (`0020`) and 9 (`0200`); their gameplay names also remain unknown. Contact-record flags with numerically identical values are a separate field and provide no semantic naming evidence.

The previous triangle-42 rejection capture returned property word zero. It therefore cannot distinguish these six categories: all six intersections are zero. Naming them requires tracing property definitions and observing nonzero property words with independently identified behavior. No individual category name or collision implementation is claimed here.

## Validation and evidence

The runtime stack and static call sequence agree on target, arguments and return address. The original research proxy was restored and its SHA-256 checked: `e53ee384d005e9189e62b2cb4619a1e4b69c9fe0dfeb2554e2eef492fb8ab5a6`.

Private evidence: `reports/prince-mask-caller-20261129/`, including the watchpoint capture, probe, launcher, hashes and `validated-callsite.asm`. The exploratory disassembly before `0059DAA6` began at an unverified boundary and must not be used; a function created at return address `0059DABB` is only a partial tail, not a verified function entry.

Related: [first mask write](2026-11-29-prince-mask-first-write.md), [resource loading](2026-11-29-prince-mask-loader.md), [measured rejection predicate](2026-11-28-prince-contact-exit-conditions.md). No runtime code changed.
Follow-up: [containing setup body and property-table investigation](2026-11-29-prince-property-context.md).
