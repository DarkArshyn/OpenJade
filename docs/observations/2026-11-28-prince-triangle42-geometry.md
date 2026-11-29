# Geometric reconstruction of triangle-42 sphere contacts

Date: 2026-11-28.

## Result

All 666 attributed records have their closest point strictly inside triangle 42, for both captured current and previous sphere centers. No edge or vertex closest-point case occurs in this sequence. This is a geometric classification, not proof of the exact native branch taken.

| Emission flags | Records | Current closest feature | Maximum geometric correction error |
| --- | --- | --- | --- |
| `000000A1` | 166 | Face | 0.0000159533 |
| `000010A1` | 166 | Face | 0.0000159533 |
| `800010A1` | 334 | Face | 0.2438757270; formula does not reproduce these records |

Only the first class passes the previously identified application mask. The other records must not be accumulated as independent applied corrections.

## Original geometry and coordinate system

Resource `30000D19`, SHA-256 `32c19b2ce96d828d0f60d417a9a623d43edde1d682466e0c8e7db32337d23ba2`, supplies triangle indices **34, 33, 14**. Its local vertices are:

| Index | X | Y | Z |
| --- | --- | --- | --- |
| 34 | 2.2920060158 | -2.8463208675 | -4.6133646965 |
| 33 | 0.9478640556 | 2.8328881264 | -4.6133646965 |
| 14 | 0.9478640556 | 2.8328881264 | -5.2102432251 |

The captured centers at context `+0x2C` and `+0x38` are already in obstacle-local coordinates. They are compared directly with these local vertices, without reapplying the balcony transform. The captured sphere radius is 0.5.

## Independent calculation

The analyzer projects the center onto the triangle plane and checks barycentric coordinates. It also computes the closest point on each bounded edge segment, distinguishing interior edge points from segment endpoints. The minimum-distance candidate determines face, edge or vertex classification. Three elementary synthetic fixtures independently exercise those classifications; they do not validate native edge/vertex behavior.

For the applied class, the minimum barycentric weight of the current projection is at least **0.16229104**, safely inside the face. Across all records it remains at least **0.09821641**. Both endpoint projections are interior, so the projected straight segment between the captured centers also remains inside the convex triangle. This does not establish the game's continuous-time collision algorithm.

For a current center C, closest point Q and radius r, the tested geometric correction is `(C-Q)/length(C-Q) * max(0, r-length(C-Q))`. For the face cases this is equivalent to unit normal times penetration. Applied-class distances are **0.2586666441 to 0.4949840290**, giving penetration **0.0050159710 to 0.2413333559** game units.

The unit normal derived from the vertices is `(-0.9731161606, -0.2303148669, 0)`. The stored normal is `(-0.9730999470, -0.2302999943, 0)`. Substituting the stored normal in `n * (r - dot(C-A,n))` gives maximum error **0.0000143491**, but is not exact either. No coefficient was fitted, and neither residual is asserted to be solely floating-point rounding.

Using the previous center does not reproduce the applied correction: maximum error is about **0.23631**. The current center is the matching geometric input for these records.

## Remaining limits

The 334 `800010A1` records do not match the ordinary face-penetration correction despite sharing the face classification. Their construction remains to be explained. No native edge or vertex response has been validated because this capture contains no such case. No time of impact, full solver or Rust runtime integration is claimed.

## Evidence

The existing [sphere-attribution capture](2026-11-28-prince-sphere-contact-attribution.md) was reused; no new game session was required. Per-record geometry, both centers, closest points, feature labels, barycentric margins and errors are archived with the reproducible analyzer and SHA-256 manifest in `reports/triangle42-reconstruction-20261128/`.

See also [primitive transformations](2026-11-27-prince-collision-primitives.md) and [phase-boundary correction validation](2026-11-27-prince-triangle42-application.md).
