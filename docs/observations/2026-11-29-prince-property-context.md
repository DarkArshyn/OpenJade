# Prince mask caller: collision setup context and property-table boundary

Date: 2026-11-29. Follow-up to the [initial caller capture](2026-11-29-prince-mask-caller.md). Static analysis of the same hash-checked GOG executable; no new game capture or runtime change. Repository baseline: `bf53866`.

## Containing body and setup evidence

The candidate entry at `0059D8F0` follows padding and establishes a `0x12C` stack frame. Disassembly from that boundary reaches the known call at `0059DAB6` and a balanced return at `0059EB67`. This recovers a coherent containing body, unlike the earlier partial tail created at return address `0059DABB`. The caller/dispatch entry that invokes `0059D8F0` has not yet been resolved; its exact lifecycle trigger is unknown.

The body loads context through globals `00ABC928`, `00ABC920` and the object at `00ABC930`. It includes conditional resource-resolution calls, many context-field initializations, and the already measured set `2CC4` / clear `0220` operation. It then calls `00485060` three times; this address is a direct jump to `006C3B00`.

| Call site | Logical primitive selector | Supplied local vector |
| --- | --- | --- |
| `0059DAEE` | 0 | `(0, 0, 0.5)` |
| `0059DB1F` | 1 | `(0, -0.10000000149, 1.60000002384)` |
| `0059DB4D` | 4 | `(0, -0.10000000149, 1.20000004768)` |

`006C3B00` maps the logical selector through a byte table, checks the enabled-primitive mask, and dispatches on the selected primitive's type. Its type-2 branch writes the supplied vector into the primitive center. The selector is therefore not necessarily the primitive array index; selector 4 must not be described as a fifth sphere.

These vectors match the three source/captured sphere centers in the [primitive investigation](2026-11-27-prince-collision-primitives.md). Together with the earlier object-specific watchpoint, this supports describing the body as participating in Prince collision configuration. This is stronger than interpreting the mask constant alone. It does not establish which animation state invokes the body, whether it executes only once, or that these particular setter calls ran in the earlier trace: only the mask call was dynamically attributed there.

## Property lookup is a different data path

The existing `006C3ED0` export reads the table at argument-1 `+4`: count at table `+0`, key-array pointer at `+4`, and 16-byte entry-array pointer at `+8`. It finds the key read at argument-2 `+4` using linear or binary search. A match returns the entry and writes the key's low 16 bits at entry `+0x0E`. It does not allocate this table or construct the property word tested by the filter.

Do not confuse that key stamping with writing the property word at entry `+0`. Do not assume the lookup key is the numeric triangle index or archive resource ID without resolving the caller's element and table provenance.

Two nearby/related candidates were inspected to bound the search:

- `006C3C40` compares shared triangle vertex indices and populates neighbor slots. Its inspected body does not establish construction of the lookup property table.
- Callback `00689C50`, referenced by the already analyzed collision loader `0068A050`, reads a primitive definition with a 16-byte selector mapping and type-dependent primitive data. This supports the selector indirection above, but does not identify the lookup table constructor. Similar offsets in different structures must not be conflated.

No nonzero property has yet been tied to an original resource, triangle and observed filter result by this follow-up. The earlier zero-property capture remains insufficient for naming individual categories. No animation-to-mask causal relationship is established.

## Next concrete measurement and prerequisites

First inspect the existing lookup caller inputs and captured obstacle/shape identity, then trace writes to that shape's `+4` table pointer and the resulting entry-array pointer. Reuse the existing original collision resource and geometry instead of scanning unrelated game assets.

If existing evidence cannot recover the construction, extend the targeted probe to retain, for each selected contact: frame/contact identity, actor and obstacle identity, original resource identity where resolved, geometry element and triangle index, lookup key, table/entry address, returned property word, active mask and rejection result. Capture table contents once per identity, with bounded lengths. For construction, observe allocation/loading before the first lookup rather than repeating the mask watchpoint.

Expected acceptance: a nonzero entry matched to original source bytes and the selected triangle, with `(property_word & mask)` reproducing the captured predicate; if none is exercised, report the absence and choose a new scenario only from the observed table/geometry. A passing predicate does not prove a contact is finally applied.

Prerequisites for a later dynamic run: the separate research game copy, matching executable hash, verified probe build/install/restore path, and a specified user input sequence if movement is required. No user manipulation or game launch is required for the present static findings. No new capture is requested until its target and missing fields are fixed.

## Evidence

Private exports, function-boundary bytes, analysis scripts and hash manifest: `reports/prince-property-context-20261129/`. Ghidra used read-only project mode. This report distinguishes native static findings from the earlier runtime measurements and does not publish native code exports.

Follow-up: [source property table and balcony group key](2026-12-02-prince-property-table.md) resolves the loader and the selected zero word; a nonzero live contact remains unverified.
