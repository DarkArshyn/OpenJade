# Prince collision resource and the mask initialization gap

Date: 2026-11-29.

## Verified identity and bytes

A bounded 45-second startup capture intercepts the original resource read at `0068A0C4` in loader `0068A050`. Contact-time registry lookup links Prince `CC000431` to collision resource **0A00000F**, whose live mask is `2CC4`.

The captured resource is 126 bytes and matches the previously extracted Prince bundle byte for byte. SHA-256: `d168e93623b04d98cdacfe419619d3a08ffa55b457db6dff4d6d8c9eb3b70760`. It contains no little-endian `C4 2C` pair.

The resource contains the three sphere definitions already measured, plus a fourth type-1 definition; presence in the resource does not establish its participation in the captured sphere/triangle path. The final ten bytes at offset 116 are `FF FF 0F 00 00 00 00 00 00 00`. The loader reads the trailing 16-bit fields and writes the mask at structure `+0x14` through `0068A542`; the candidate mask words in this zero tail are zero, not `2CC4`.

## Conclusion and remaining work

The resource identity and unchanged input bytes are established. The observed live value cannot be explained as a direct serialized `2CC4` read from this resource. The complete runtime initialization remains unresolved: loader return state and subsequent writes still need observation. This capture does not identify the writing instruction, prove its timing, or name the individual mask bits.

The earlier setter trace remains useful: its first observed mutation starts with `2CC4` already present. Future instrumentation must cover the interval between resource loading and that first setter, including wider copies and writes not expressed as a simple word store at base `+0x14`.

## Evidence

Private raw resources, registry links, probe, launcher, native loader export and byte-comparison result: `reports/prince-mask-loader-20261129/`. The original research proxy was restored and its SHA-256 verified. No game inputs were requested for this startup capture, and no Rust runtime behavior was changed.

Related: [earlier write measurements](2026-11-28-prince-mask-origin-progress.md).