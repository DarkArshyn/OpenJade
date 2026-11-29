# First observed write of Prince mask 2CC4

Date: 2026-11-29.

## Exact write

A hardware write watchpoint on the loaded collision structure's two-byte mask identifies **00484F4C**, `MOV word ptr [EAX + 0x14], CX`, inside `00484F20`, as the write changing zero to `2CC4`.

The debug exception reports EIP `00484F50`, the instruction immediately after the completed write. Registers: EAX `1530F5F0` (collision structure), EDX `00002CC4` (set-bits argument), ECX `FFFF2CC4` (low word written). The clear-bits argument was not retained and cannot be reconstructed from ECX after the AND/OR sequence.

## Measured order

1. Resource `0A00000F` returns from loader `0068A050` with structure `1530F5F0`, mask `0000`, loader thread 4724.
2. Thread 8640 executes the reset at `006D6193`; the watchpoint reports EIP `006D6197`, mask still zero.
3. The same thread executes `00484F4C`: mask becomes `2CC4`, with set-bits argument `2CC4`.
4. Later measured calls temporarily change `2CC4` to `2CE4` and restore it, as previously observed.

Addresses of allocations and thread IDs are session-specific. This establishes a runtime assignment after loading, not a serialized nonzero mask.

## Why the earlier trace missed it

The previous instrumentation replaced only known direct call sites of the setter. It did not log the first invocation, although the hardware watchpoint observes the setter's actual write. An indirect or otherwise uninstrumented invocation is consistent with this coverage gap; its exact caller is not yet established because this watchpoint log does not retain the return-address stack.

An initial experiment watched only the loading thread and recorded no writes despite the later nonzero mask. The second experiment armed existing process threads from a helper thread, and observed the writes on a different thread. Both were bounded 45-second startup sessions without requested input. The original proxy was restored and its SHA-256 verified after the final session.

## Remaining question

The writing instruction and set-bits value are now measured. The upstream caller supplying `2CC4`, its clear-bits argument and the semantic names of individual property bits remain unresolved. Next capture should retain the setter's entry arguments and return address independently of direct-call-site coverage. No Rust runtime change was made.

## Evidence

Probe source, launchers, loaded-resource logs, per-thread arming results and watchpoint registers are archived in `reports/prince-mask-first-write-20261129/`. Related: [resource loading](2026-11-29-prince-mask-loader.md), [earlier setter trace](2026-11-28-prince-mask-origin-progress.md).
Follow-up: the [initial caller capture](2026-11-29-prince-mask-caller.md) resolves the direct call at `0059DAB6`, set `2CC4`, clear `0220`. Individual gameplay category names remain unknown.