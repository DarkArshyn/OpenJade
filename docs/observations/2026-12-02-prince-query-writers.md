# Writes to the global object reference and weapon-query slots

> Correction (2026-12-03): the sampled Prince variable block has size 0x12D4. Reads at +1404 and +1470 are outside that block and do not establish behavior-field values or an inactive branch. The owning behavior of these native readers remains unresolved. The snapshot interpretation below is withdrawn; see [bounds and loading verification](2026-12-03-prince-behavior-bounds.md).

Date: 2026-12-02. Static GOG executable analysis.

## Global 00A99474

| Write site | Confirmed assignment |
| --- | --- |
| `0067A5CB`, function `0067A590` | Zero during a broader world/object reset path |
| `0067C80C`, function `0067C7C0` | Zero when the removed object equals the global; native diagnostics identify object removal |
| `0079CFC9`, function `0079CFC0` | Zero during initialization of globals |
| `0049DC58`, function `0049DC50` | Indexed assignment: array at `00A99474`, index argument 2, value argument 1 |

The indexed write is marked DATA rather than WRITE in the exported references. Restricting the search to WRITE references would miss the setter. `0049DC70` is the corresponding indexed reader.

The identified call at `006365D3` passes index zero and the contents of `00ABC930`. Before it, the code resolves the result of `00473390` and the reference held in `00ADD04C` using the handle-1/handle-2 globals; it calls the setter only when the resolved values match. This establishes the conditional assignment to the current object, not its resource key. The enclosing function is not defined in this analysis project; the instruction region was read without inventing a function entry. The initialization of `00ADD04C` and a same-session identification of the assigned object remain unresolved.

## Three object slots: creation and clearing

`00570C70` loops over i=0..2. For each nonzero source at behavior +1810+4*i, it resolves the existing reference at +07EC+4*i. When that resolves to null, it obtains a shape-channel object using +17B4+4*i, obtains its position, resolves the source object and +0A34, and calls `00474820(source, position, resolved +0A34)`. The returned object is stored at `00570DE1` into +07EC+4*i, covering +07EC, +07F0 and +07F4.

`00474820` calls `0067D360` with the world and source, then performs positioning, world registration, behavior callbacks and attachment-related processing before returning the object. These slots are associated with weapons: this interpretation is supported by native diagnostics in the creation path and the explicit hide/destroy diagnostics in `00570AD0`, rather than merely by the collision query's location. It does not identify which named weapon occupies each slot in the menu.

`00570AD0` walks the same three slots. Its destroy path clears the slot after `00474980` returns 1000; otherwise it returns before clearing it. Hide and successful destroy processing clear the corresponding activation condition at +02A8+4*i. The destroy path also clears +07E4 after completing the loop. Thus the references have an explicit creation/removal lifecycle; they are not simply three permanent targets selected by the query.

The resource identities at +1810+4*i and the owners executing these routines have not been established by a new live capture. Indirect writes, bulk initialization and other behavior instances are not ruled out by the explicit instruction search.

## +1470: writer still unresolved

The scan of defined instructions found only reads/comparisons of this offset. A second search for little-endian bytes `70 14 00 00` over addresses `00401000..007A5000` found exactly four occurrences, all belonging to the known readers at `00570735`, `005707E3`, `00583AF9` and `00583CB9`. No direct constant-displacement write was found in that range.

This is not proof that the field is never written: pointer arithmetic, bulk copying, zero initialization, serialized behavior data or a generic variable setter may populate it without embedding that displacement in an instruction. These are investigation possibilities, not confirmed mechanisms.

The readers resolve +1470 through the object-handle convention and pass the result to `004735C0` with position/orientation vectors. Therefore it is used as an object reference, not merely a boolean activation flag. Its exact object identity and source remain unknown. The previously checked 201 snapshots contain zero here; they cannot identify a nonzero writer.

## Next concrete investigation

Trace the resource-backed behavior-data construction to map the field at +1470 to its serialized definition and generic initialization/relocation, retaining the existing same-session object/state/data pointer chain. In parallel, resolve the source entries +1810/+1814/+1818 and the reference stored at `00ADD04C`. Do not launch another movement capture solely to rediscover the sampled zero value. A write watch would become useful only after identifying the correct runtime instance and the allocation lifetime.

## Evidence

Private references, selected function exports, assembly region, byte-occurrence scan, scripts and SHA-256 manifest: `reports/prince-query-writers-20261202/`. The function exporter checks executable SHA-256 `6587d499f4ea6d0895179f74487045bc2c82a9d4e08a0a5046c1fb88ee3b6ec9`. Raw native exports remain outside public documentation.

Related: [owner and sampled conditions](2026-12-02-prince-query-owner.md), [query exclusions](2026-12-02-prince-query-origins.md).
