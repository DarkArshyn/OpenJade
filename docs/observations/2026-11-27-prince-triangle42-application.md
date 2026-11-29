# Triangle 42: horizontal correction application

Date: 2026-11-27. Comparison using the existing partial corrected capture; no new game session.

## Result

There are 147 frames containing an unmasked stage-20 triangle-42 record, exactly one per frame. Applying only its recorded correction leaves a maximum XY error of 0.0050055705 against the position change across 006B1C60.

The subsequent conditional adjustment in 00690260 adds record normal XY times the float at executable address 007B1E68. Reading the original PE bytes gives **-0.004999999888241291**. With this independently read constant:

    predicted_XY = contact_correction_XY + contact_normal_XY * native_constant

Maximum Euclidean XY error across all 147 frames is **0.000005795547810153899**. No coefficient was fitted to the capture.

This connects triangle 42 to the net horizontal correction in these frames. It is a phase-boundary comparison, not instruction-by-instruction validation. Z contains other contact contributions and is deliberately excluded from this specific formula.

The masked triangle-42 records are not added. Their flags include bits rejected by the inspected direct-application mask. Counts of candidate records must not be interpreted as counts of applied corrections.

## Collision primitive investigation

The inspected path 006C71F0 dispatches primitive type 2 through 006C6FD0 and 006C3240. 006C6FD0 transforms two positions and a scalar from primitive data +0x0C, constructs their midpoint and expands a bound by that scalar. This is consistent with a swept spherical primitive, but the actual Prince primitive pointer, dimensions and active flags have not yet been captured. It is not sufficient evidence to declare the Prince a capsule or assign him a radius.

The next measurement must capture the Prince primitive and its transformed parameters at the test against the balcony. The root-to-plane distances previously measured are not collision radii.

## Scope and evidence

The [partial capture qualification](2026-11-27-prince-contact-objects.md) and [source triangle comparison](2026-11-27-prince-contact-geometry.md) remain applicable. No general collision solver or runtime character movement was implemented.

Detailed per-frame comparisons, analysis script and targeted native exports are archived in `reports/prince-triangle42-application-20261127/`. The script uses the existing local archived capture. The constant comes from the same original GOG executable analyzed previously; it is not a new OpenJade tuning parameter.