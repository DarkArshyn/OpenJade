# Menu query callers with a verified Prince owner

Date: 2026-12-03. Existing captures and original resource lists.

## Confirmed ownership

Following the [menu model presence check](2026-12-03-menu-model-presence.md), return to the Prince model rather than the unobserved SandGuard branch.

| Registered resource | Native entry | Original model-list byte offset | Captured descriptor |
| --- | --- | --- | --- |
| `BB000019.ofc` | `005332E0` | `CC000230 + 104` | `167EB240` |
| `BB000020.ofc` | `00564530` | `CC000230 + 160` | `167EB320` |

Both key/address pairs occur in the native registration table at `007F28C0`. Both resource keys occur in the original `CC000230` model list and in the `prince-action-deep` registry. The original eight-byte instance resource `CC000427` contains model `CC000230` and override resource `CC000426`.

In context 000, Prince resource `CC000431` resolves to object `153EF590`. Its control pointer at `+0x18` is `153F07F0`; control `+4` points to behavior instance `153A5F20`. The registry entry for model `CC000230` uses that instance address as its slot, containing `15406D50`. That model descriptor points to variables descriptor `167E80E0`, identified as `BB000032`. The captured OFC descriptors contain native pointers at `167EB250` and `167EB330` respectively. These observations establish loaded ownership, not execution of each query branch.

Use the verified Prince variable extent `0x12D4`; see the [bounds correction](2026-12-03-prince-behavior-bounds.md). Do not transfer SandGuard offsets to this model.

## Selected paths and exclusions

- `005332E0` calls `004EE300` with its current owner. That helper passes the owner as the excluded object to `0048D550`: radius word `3ECCCCCD` (approximately 0.4), flags `2`, output capacity `3`. If the result is zero, it calls `00489210` with the same excluded object, displacement `(0, 0, 3F99999A)` (approximately 1.2 along Z), and mode `1`. The origin includes an additional Z term read from native constant `007A912C`; its numeric value is not established here. Both underlying paths enable the previously identified non-mesh property filtering. This is a useful owner-verified path for studying the Prince's queries against other objects.
- `005332E0` also reaches `004895A0` directly at `005357D3`. Its first object is resolved from `330057FD`, and its second excluded object from Prince key `CC000431`, with mode `1`.
- `00564530` consumes records through `00460920`. For record word 12 equal to `2`, it calls `005F0AA0` at `0056466D`. The helper checks that record type and contains the diagnostic string `Prince->ProcessEventMessages`. Its query at `005F10A2` likewise resolves `330057FD` as the first object and `CC000431` as the second exclusion, with mode `1`. Loading the handler does not prove that the event branch issuing this query occurs in the menu.

The exclusions and wrapper modes follow the [query origin analysis](2026-12-02-prince-query-origins.md). Native call arguments must be checked against assembly: the decompiler can incorrectly attach pending stack arguments to the preceding resolver call.

These paths do not demonstrate a query against Prince shape `CC000423`: the owner is excluded in the local/ray helper, and the Prince is explicitly the second exclusion in the two collection-query calls. No functional names are assigned to property bits.

## Next bounded investigation

Prioritize `005332E0 -> 004EE300 -> 0048D550 / 00489210`. First check existing execution logs for these call sites. If they do not capture the required data, a targeted capture should record entry owner and resource key, query origin, radius or displacement, effective filter mask, candidate object/shape/property, and returned result. Separate menu idle, Camera02 and controlled balcony movement. Do not equate loaded code with a branch hit.

The expected outcome is an observed Prince-owned query linked to an original scene resource and its actual filtering result. A zero-hit capture would leave activation unresolved, not establish that the branch is globally inactive. This route can clarify environmental queries; a query targeting the Prince still requires a different, non-excluding caller.

## Evidence

Private exports, checkers and SHA-256 manifest: `reports/menu-query-owners-20261203/`. Resource-list matching used the already decoded sources from the Prince sheath research manifest. No broader archive scan, new game run or engine change was required.