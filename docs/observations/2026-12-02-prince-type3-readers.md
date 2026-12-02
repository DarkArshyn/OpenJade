# Type-3 target-shape readers and query filtering

Date: 2026-12-02. Static analysis of the hash-checked GOG executable, read-only Ghidra export. No new native capture.

## Candidate consumers identified

Three inspected query functions read a candidate target object's shape list through object +18, one pointer dereference, then block +08. This is the component path previously captured for the Prince's list `0A00005F` and shape `CC000423`. They enumerate candidate objects and enabled list elements; they are not the moving-sphere versus balcony-triangle path instrumented earlier.

| Reader | Type-3 branch | Inspected upstream wrapper |
| --- | --- | --- |
| `006C8BE0` | Transforms query inputs into target-local space, normalizes direction, calls `00686860`; successful result can retain target and property pointer | `00488B70`; analyzed references also include `00489210` and `006E8A70` |
| `006C9DD0` | Related query path, type-3 geometry call to `00686860` | `004895A0`; additional references from the `00488Exx/00488Fxx` region |
| `006CB080` | Transforms query input, calls `006856E0` with primitive data and two scalar fields; successful result increments count and stores target while output capacity permits | `0048D550` |

These are address-based operational descriptions, not recovered original API names. Geometry helper semantics and complete query coverage have not been independently validated here.

The wrappers supply the world through global `00AF5650`. `00488B70` dispatches different mode values, some enabling the property prefilter and some not. `004895A0` normalizes a supplied vector and passes its original length into its query path. `0048D550` forwards query arguments and an output-array/capacity pair to `006CB080`. A reference to a wrapper does not establish that the menu executed it against the Prince.

## A nonzero intersection skips the candidate in these paths

Before testing non-mesh shape geometry, the readers may call `006C3ED0(shape, 0)`. This uses the primitive selector, hence source key 54 for an unchanged `CC000423`. Where the property pointer is non-null and its low word intersects the query mask, the branch advances to the next shape rather than testing its geometry.

- `006C8BE0`: the prefilter is gated by parameter 11 and an existing shape property table. The mask is zero for a null/nonqualifying parameter-2 object; otherwise it comes from that object's collision mask at +14.
- `006C9DD0`: the analogous gate is parameter 13; the nonqualifying-object branch uses parameter 9 as the fallback mask. This differs from the preceding function and should not be generalized away.
- `006CB080`: the gate is parameter 8 mask 0x02 (bit index 1); its mask is zero for a null/nonqualifying parameter-2 object, otherwise the object's collision mask.

For source word 0020, mask 2CC4 produces zero intersection, whereas 2CE4 produces 0020. In these query prefilters, the latter would skip the form when the gate is enabled. Passing this prefilter does not prove a hit. This is not a reason to invert the separately observed balcony contact predicate: the two call paths use the intersection for different decisions.

## When the Prince can be a target

The inspected candidate enumeration explicitly excludes an object equal to parameter 2. Thus if parameter 2 is the Prince, this path cannot test him as its own target. To reach `CC000423`, the Prince must survive the other object/category, activation and broad-phase gates and must differ from the excluded object; the list element must be enabled. Existing source and ownership evidence establishes installation, not satisfaction of those runtime gates.

Do not assume the temporary mask captured on the Prince is the mask used by another object's query against him. No self-contact, menu invocation, effective key-54 lookup, animation-state trigger or final geometric hit has been captured by this investigation.

## Next precise validation

Trace callers of the wrappers for query origin, excluded object and mode, prioritizing those active during the menu/Camera02 interval. If new instrumentation is required, resolve `CC000423` through the same-session registry, restrict logging to candidates whose shape pointer matches it, and record query reader/caller, excluded object, target object, gate, effective mask, property pointer/word, skip decision and geometry result. Log before the skip branch so an excluded property is not mistaken for an unused shape.

A bounded no-input menu/Camera02 observation is the first useful scenario only after the relevant callers are identified; the previous Prince-as-mover sphere/triangle capture should not be repeated for this purpose.

## Evidence

Private decompilation, assembly, reference lists, hash-gated exporter and manifest: `reports/prince-type3-readers-20261202/`. The public result summarizes static control/data flow only. No runtime source, architecture, original game files or captures were modified.

Related: [captured ownership](2026-12-02-prince-shape-capture-users.md), [source shape property](2026-12-02-menu-collision-links.md).

## Caller-tracing refinement

[Caller analysis](2026-12-02-prince-query-origins.md) establishes that `006C9DD0` also excludes parameter 10 and obtains its candidate collection from parameter 2, which must be non-null. Several callers explicitly pass the Prince as the second exclusion. The earlier parameter-2 exclusion condition is necessary but not sufficient; these callers cannot test his shape. This refines the candidate enumeration description without establishing a live menu query.
