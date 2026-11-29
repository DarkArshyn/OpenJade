# Prince controls: localization evidence and first playable scope (2026-11-24)

## Original text evidence

The inspected `real.ini` is the byte-preserving output of `pop4pclocal.dat`,
previously validated by the Text-DAT investigation. SHA-256:
`650147c53a7cfea81fb2f106f2d5d488a55a5c5e4c4693f3a7ec251b38b6069e`.
The file remains unchanged. Windows-1252 interpretation follows the existing
[format study](../formats/Text-DAT.md); console replacement glyphs are not evidence
that the source file is damaged.

It contains 56 distinct sections and 57 section headers: `[Keys]` occurs twice.
A future parser must accept this repeated section. The file supplies localized
strings and some metadata, rather than a complete control/level configuration.

| Evidence | Established meaning | Not established |
| --- | --- | --- |
| General, lines 3-5 | French language and EMEA region metadata | Runtime language switching, resource fallback or cinematic selection |
| P_ControlsMenu, lines 212-228 | Mouse speed, free-look and navigation labels | Sensitivity equation, axis signs or actual input bindings |
| Actions, lines 666-686 | Named action identifiers | Controller dispatch, movement speed or animation selection |
| Keys / KeysLong | Short and tutorial-oriented input labels | Reliable physical-device mapping or persisted assignments |
| MapNames, lines 534-660 | 126 named entries, SL_000 through SL_125 | Scene resource IDs, load order, transitions or loading protocol |

The source labels associate movement with actions 39 (forward), 40 (backward),
37 (left), 38 (right) and 45 (walk toggle). Camera labels include 5 (first-person),
4 (alternate view), 10 (reset), 41/42 (left/right) and 43/44 (forward/backward).
These are textual associations, not yet a verified native input-to-actor call chain.

There are conflicting mouse descriptions: `IOD_1_10` has different short and long
meanings (lines 709 and 811), and the long entry for `IOD_1_1A` also needs native
verification. Do not derive device behavior solely from the translated label.

## Existing viewer boundary

`native_ui.rs` currently stores keyboard/gamepad bindings as strings in Settings.
Its eighteen displayed actions are ordered differently from the numbered Actions
entries. Matching the visible names suggests this mapping, which still requires
native dispatch validation:

`39, 37, 40, 38, 45, 0, 7, 2, 3, 1, 6, 5, 4, 10, 43, 44, 41, 42`.

The UI's saved bindings are not currently a movement input system. Gameplay input
must consume confirmed settings and respect menu/modal focus, key release and
focus loss. Existing native idle activation must yield to movement and resume
according to observed conditions, rather than continue independently.

## First controllable milestone

Keep the first playable scope on the balcony after Camera02 completes:

1. Trace movement actions into the native Prince controller. Measure camera-relative
   direction, turning, speed and idle/walk/run selection for isolated inputs.
2. Recover the corresponding locomotion clips and verify whether displacement is
   actor motion, animation motion, controller motion or a combination.
3. Extend the original collision-based grounding to the balcony floor and boundaries.
   A single startup intersection is insufficient for continuous movement.
4. Connect confirmed keyboard bindings and mouse camera actions in Rust. Keep the
   fixed balcony camera unless original input behavior establishes an override;
   do not introduce generic mouse-look without evidence.
5. Validate start/stop/turn, wall contact, focus loss, return to menu and independence
   from presentation rate. Keep character entry into the building disabled until
   its trigger and scene/cinematic transition are independently understood.

Language support and level loading remain separate later milestones. The strings
are useful search keys for both, but are not implementation specifications.

No movement, language or loading code was added by this investigation. The next
native measurement should isolate forward movement and release after Camera02,
then turning and walk toggle. This is the shortest route from the existing idle
controller to a bounded controllable Prince without inventing game behavior.

Private audit: `reports/prince-controls-20261124/text-audit.json`. It records source
hash, section counts, action strings and the candidate UI-order mapping. No original
text resources are added to public deliverables.
