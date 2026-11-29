# Collision mask writers and property lookup

Date: 2026-11-28.

## Verified field identity

The context field `+0x10` used during the captured contact rejection is assigned by `006C71F0` through three successive pointer reads. All offsets below are **byte offsets**, and `read_ptr32` reads a 32-bit pointer from the original x86 process:

```text
p         = read_ptr32(object + 0x18)
block     = read_ptr32(p)
collision = read_ptr32(block + 0x04)
mask      = read_u16(collision + 0x14)
```

This is address-based pseudocode, not C pointer arithmetic. The three pointer reads locate the collision structure; the final read retrieves its 16-bit mask. In particular, `block + 0x04` means four bytes, not four elements of a typed pointer.

The following routines reach that same collision structure and write its 16-bit field `+0x14`:

| Routine | Observed operation |
| --- | --- |
| `006D6120` | Resets the field to zero when object flags select this collision setup path. This is a static path observation, not a measured initialization event for the menu Prince. |
| `00484F60` | Replaces the mask with its supplied 16-bit argument. |
| `00484F20` | Writes `(old_mask & ~clear_bits) | set_bits`. |
| `0064A520` | Copies the 16-bit value from state-block `+0x56` into collision `+0x14`, alongside other movement/collision state. |

These are verified writers of the relevant field, not yet verified producers of the captured value `0x2CC4`. A literal-immediate search over Ghidra's analyzed instructions found no `0x2CC4` scalar. This does not exclude computed values, data reads, unrecognized code or wider copy operations.

## Property lookup is keyed

`006C3ED0` uses a property table attached at shape `+4`. It selects an entry by matching the key at the supplied element `+4`, with a linear search for fewer than eleven entries and binary search otherwise. Entries are 16 bytes. It returns the selected entry and writes the low key word into entry `+0x0E`. The returned first word is what the response tests against the actor mask.

Thus the previous shorthand "triangle property bits" means the property entry resolved for the triangle's context. It is not evidence that those bits are stored directly beside the triangle indices in `30000D19`. The original-resource mapping and selected key still require a targeted capture.

## Resource search scope and limitations

The two existing decoded Prince/menu bundles were scanned for the byte pair `C4 2C` in records no larger than 64 KiB. Candidate occurrences and their payload hashes are archived, but none has been established as the mask field. Two-byte coincidences in compressed animation or geometry data are not semantic evidence. No resource format was changed based on these matches.

The gameplay meanings of individual bits in `0x2CC4` remain unknown. Next measurement: capture the relevant writer arguments and return addresses for the Prince, including state restoration, and the actual property-table key selected during triangle-42 tests. No Rust runtime behavior was changed.

## Evidence

Targeted native exports, instruction-search scripts and bounded resource candidates: `reports/prince-mask-writers-20261128/`. Related: [measured rejection conditions](2026-11-28-prince-contact-exit-conditions.md).