# Owning model of the weapon-query helpers and its +1470 variable

Date: 2026-12-03. Static native analysis and targeted extraction of one actor container.

## Registration and ownership established

The three helpers are not registered separately in the native OFC dispatch table. The verified chain is:

`32000875.ofc -> 00519360 -> 0063D980 -> 00583970`

The call to `0063D980` is at `005195F0`, in code not previously disassembled by the saved Ghidra project. A bounded raw relative-call search found it; disassembly from the registered entry `00519360` confirmed it. The earlier absence of analyzed incoming references was not evidence of an unused function. The downstream helper `00583570`, called by `00583970`, calls `005706F0` at `00583919`.

`0045EEF0` associates an OFC resource key with a native entry by scanning the key/address table at `007F28C0`. `00462AB0` returns 0x3C7, giving 967 entries. The table maps `32000875` to `00519360`. The model's variable-definition tail also uses `32000875` in its first function slot. No direct registration is claimed for the three helpers.

## Original resource chain

One targeted candidate, archive container `FF021EB2` (`ACT_SandGuard_01_wow_ff021eb2.bin`), contains:

| Resource | Confirmed relation |
| --- | --- |
| `32001825` | Named `ACT_SandGuard_02.gao`; contains instance key `32002177` at payload offset 2637 |
| `32002177` | Eight-byte instance pair: model `320007AF`, variable overrides `32002176` |
| `320007AF` | Model resource list: `.ova` `320007AE` and `.ofc` `32000875` among its entries |
| `320007AE` | Model variable definition, 464 descriptors, default-buffer size 0x1828 |
| `32002176` | 56 instance-variable descriptors, with name-based overrides |

This establishes a model used by the named SandGuard object, not the Prince model. It does not prove that the model is exclusive to this actor or identify an original human-readable model name. The discrepancy between container suffix 01 and contained object suffix 02 is preserved as stored.

## +1470 resolves to an effect object in this instance

Model descriptor index 288 defines offset 0x1470, one element, serialized type 0x28 and flags zero. Its name identifier/hash is `27316C2C`. The default word at resource payload +3180 is zero.

The instance override with the same name identifier is descriptor index 37. Its own packed offset is **0x1B4**, not 0x1470. It has one element of type 0x28. Its serialized value at payload +0544 is **2E005831**, whose resource name is **GFX_SwordSparks.gao** in the same container.

Therefore this field is not a Prince collision flag and is not necessarily zero in its actual owning instance. The object name and the previously inspected placement calls support a sword-sparks effect association. Exact visible emission, lifetime and runtime activation are not measured here.

## Generic initialization explains the different offsets

`0045EDD0` allocates the instance's initial/live buffers using the model's declared size. When overrides exist, `0045EC00` first copies model defaults, resolves the override reference values with `0045EB20`, then matches model and instance variables by the name identifiers held in their name tables. It copies from the override's packed offset into the model descriptor's destination offset.

`0045EB20` includes serialized type 0x28 among the reference types passed to `0045E800`. `00463240` subsequently copies initial values into the live buffer. Thus the independently established source chain for this instance is:

`override +0544: key 2E005831 -> reference resolution -> initial buffer +1470 -> live buffer +1470`

The actual runtime pointer and a live execution of this actor were not captured. The result establishes the input key and the generic initialization path; it does not invent an allocation address.

The word preceding serialized name hashes is not always equal to descriptor count (it is 0x850 for this override resource). The inspected loader iterates by descriptor count. The bounded checker uses that count rather than incorrectly advancing by the preceding word; this matters for reading the default-data location.

## Implication for the menu investigation

The earlier Prince +1470 snapshot interpretation was withdrawn in the bounds report. This result identifies the missing owner and explains a concrete nonzero value in another actor. It does **not** establish that the SandGuard is present in Menu3D, that this query runs during Camera02, or that it hits Prince shape `CC000423`. No enemy/effect behavior should be integrated into the menu on this evidence alone.

Next useful check: determine whether the already captured menu contains any object using model 320007AF or function 32000875. If absent from the bounded loaded-resource evidence, return to query callers actually present in that scene rather than launching a SandGuard capture to validate the menu.

## Evidence

Private native table, exports, relative-call evidence, scripts, variable matching and hashes: `reports/query-model-owner-20261203/`. Targeted extraction manifests remain in `reports/query-sandguard-stored-20261203/` and `reports/query-sandguard-decoded-20261203/`.

Stored container SHA-256: `39472db59ecd2cb338dff48c10e224def91503507e14e34e92966fb7a01190cd`. Decoded SHA-256: `be35f2cb5a2c01bc05923ac1f1a3bb1cc20ea58d7880b91fa93ec2871957a6ee`. Executable SHA-256: `6587d499f4ea6d0895179f74487045bc2c82a9d4e08a0a5046c1fb88ee3b6ec9`.

Related: [bounds correction](2026-12-03-prince-behavior-bounds.md), [native writers](2026-12-02-prince-query-writers.md).