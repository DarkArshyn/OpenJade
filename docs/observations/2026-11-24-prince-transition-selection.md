# Prince transition 1 to requested action 4 (2026-11-24)

This extends the [turn/movement capture](2026-11-24-prince-forward-capture.md).
Only original game resources, captured state and native executable analysis were
used. No historical engine sources or runtime movement implementation were added.

## Transition selection resolved

The bounded descriptor `2D000ACD` (action 1) contains a 14-entry map: count at
byte 52, kind 5 at byte 56, sorted destination keys at byte 60 followed by the
same number of 32-bit values. Its total size is exactly `60 + 14 * 8 = 172`.
Destination 4 maps to **0A000010**. The low word selects action **16**.
Action table `2D000ACC` then resolves descriptor `2F000003`, clip `4E00063C`.

Native lookup `006BD170` consults the current action/subchannel's transition map
through `00424ED0`. Selector `006BD270` retains the requested action as pending,
stores the selected transition word and starts its intermediate action.
The captured frame 2045 agrees exactly: request 4, previous action 1, selected
16, pending 4, transition word 0A000010. This links an original-resource entry
to the observed native selection, rather than guessing an animation order.

At frame 2106 a new request for action 3 replaces that path: current action
becomes 3 and pending becomes FFFF. Thus this capture does not demonstrate
transition 16 completing normally into action 4. It shows an interruption.
At frame 2115, requested action 1 selects transition 17 with word 0A080011.
The action-3 descriptor has no destination-1 map entry; the origin of that return
transition override must be traced separately. Do not attribute it to that map.

## Unsupported clips narrowed to their final track

Both rejected clips contain 39 tracks. Isolating only the first 38 transform
tracks in a private diagnostic copy allows the existing bounded decoder to read
them completely:

| Clip | Transform duration, source units | Last-track offset | Remaining bytes | Last-track flags |
| --- | --- | --- | --- | --- |
| 33000AD6 | 5 | 2307 | 76 | 4014 |
| 2D000AD6 | 38 | 7437 | 172 | 4013 |

The final non-transform track includes instruction/event-form payloads. Its full
encoding, references and execution semantics remain unverified. The ordinary
decoder still rejects the full clips; no runtime path silently drops the tail.
This isolates the next format target without claiming complete clip support.

## Root displacement comparison: simple model rejected

For 61 captured frames (2045 through 2105), source translation from clip
`4E00063C` was sampled at the accumulated captured dt multiplied by the observed
rate 12. No phase, scale or offset was fitted. Applying its displacement through
the initial actor orientation produces a maximum position error of
**0.321328 source units**. The actor's orientation changes during this interval.

Integrating successive source deltas through each captured orientation reduces
but does not eliminate the discrepancy: maximum error is approximately
**0.118165 units** using the current basis, or **0.118202** using the preceding
basis. These are diagnostic comparisons using observed orientation, not an
independently reconstructed movement controller. They reject direct root-curve
application as a sufficient explanation of the captured motion.

The discrepancy does not identify its cause. Blend treatment, motion processing
and collision are candidates to investigate, not established explanations. No
correction factor, guessed speed or extra translation was introduced into Vulkan.

## Next target and evidence

Follow native actor-motion accumulation and its transfer to the object transform
during action 16, including the active blend. Separately identify the explicit
return-transition source and decode the two final event tracks before implementing
locomotion. Physical key timing remains unverified in the original capture.

Private results: `reports/prince-transition-20261124/`. The transition validator
checks source map bounds/entries, action-to-clip links, captured selected/pending
states and source/capture hashes. The position experiment is explicitly recorded
as a failed model, not a successful motion validation. Raw decompilation and game
resources remain private. The original installation was not modified.
