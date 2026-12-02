# Query callers, origin objects and exclusions

Date: 2026-12-02. Static analysis of the GOG executable, SHA-256 `6587d499f4ea6d0895179f74487045bc2c82a9d4e08a0a5046c1fb88ee3b6ec9`. No new game capture and no runtime changes.

## Important refinement: two exclusions and an object-owned candidate list

`004895A0` passes its first argument as parameter 2 of `006C9DD0`, and its ninth argument as parameter 10. The latter is a second excluded object, not a requested target. Assembly at `006C9E4C` rejects a candidate equal to parameter 10; `006C9EBC` rejects parameter 2.

This reader obtains its candidate collection from the parameter-2 object: read object +18, dereference that pointer, then dereference the resulting block to obtain the collection descriptor. Descriptor +00 is the pointer array, +04 the count. Instructions `006C9E10..006C9E49` establish this path. This collection is distinct from the shape list at block +08. Parameter 1 supplies world/result storage; it does not mean this reader scans every scene object. Parameter 2 is dereferenced before any null guard, so this path must not be described as accepting a null first object.

## Named-resource exclusions

The following callers resolve resource `330057FD` for the first object and `CC000431` (the Prince) for the second exclusion. The established resolver convention maps handles 1 and 2 through globals `00A99474` and `00A99478`, otherwise using the value directly. The runtime resolution and menu execution of these callers remain unmeasured. The name/function of `330057FD` is not established here.

| Caller | Wrapper call sites | Mode | Geometric origin and vector |
| --- | --- | --- | --- |
| `004EB470` | `004EB5A0` | 1 | Origin supplied as argument 2; vector produced by `0049EA20(0,0,-1,...)` |
| `004F35C0` | `004F36C9` | 1 | Origin and vector supplied as arguments 2 and 3 |
| `004E7330` | `004E769E`, `004E774E` | 1 | Iterated origins and argument-4 vector |
| `0050B540` | `0050B76D`, `0050B89C` | 1 | Locally constructed origins/vectors from input position and direction |
| `00597D30` | `0059804E` | 1 | Local origin/vector construction |
| `00599C90` | `0059A80C`, `0059A9A2` | 2 | Two locally constructed segments |
| `005332E0` | `005357D3` | 1 | Local segment |
| `005F0AA0` | `005F10A2` | 1 | Local segment |

The supplied fallback mask is obtained by `00484F90` on the behavior object/current object. The reader uses that fallback only if the first object's word lacks bit `0x200`; otherwise it reads that object's collision mask. The wrapper normalizes the vector and passes its original length. Do not equate the fallback mask with the effective mask without checking this branch.

For mode 1, the non-mesh property intersection filter is enabled; mode 2 disables it. Modes 1/3/4 enable this gate, 2/5 disable it, and mode 0 dispatches to another reader. This does not disable object exclusions or other category/broad-phase gates. Several large decompilations misplace arguments around `004A3D10`; call-stack instructions were checked, including the two explicit mode-2 pushes in `00599C90` and the nine arguments at `004EB5A0`.

Consequently, these named-resource query sites are not suitable for observing the Prince's `CC000423` geometry: they explicitly exclude the Prince before reaching its shape. Their presence is not evidence that the menu invokes them.

`00489700` is a separate argument-stack adapter: it snapshots `00ABC934` as the first object, reads origin/vector/mode/fallback/second exclusion from argument slots, then calls the wrapper. Its actual values and behavior invocation cannot be inferred from this static adapter alone.

## Other two wrapper families

`00561340` calls `00488B70` at `005616A8` with mode 1 and limit float 100. Its origin is the result of `00475FB0` on a selected object plus a vector from `004A1FA0`; its direction comes from `00557BF0`. The excluded object comes from `0049DC70(0)` after handle resolution. The caller saves its mask, adds `0x20` through `00484F20`, performs the query, then restores the saved mask through `00484F60`. Thus the effective filter can differ from a previously captured steady mask. No resource identity for this excluded object or active menu invocation is proven. Its inspected direct caller is `00633B00`.

All nine known calls to `0048D550` supply flags `0x02`, enabling the property prefilter:

| Caller | Excluded object | Input construction / scalar | Output capacity |
| --- | --- | --- | --- |
| `004EE300` | argument 1 | argument-3 position with Z offset / float 0.4 | 3 |
| `004F0C80` | argument 1 | argument-3 position plus scaled argument-4 vector / float 0.3 | 3 |
| `0050B540` | argument 1 | local position plus Z offset / float 0.4 | 3 |
| `00593070` (three sites) | argument 1 | position plus scaled direction; successive Z adjustments / float 0.48 | 3 |
| `00593620` | argument 1 | locally offset position / float 0.4 | 5 |
| `005941D0` | argument 1 | locally offset position / float 0.4 | 3 |
| `00583970` | resolved argument 3 | object position plus transformed argument-4 vector / float 0.1 | 10 |

These are scalar values passed by the callers, not a completed independent specification of the geometry helper. In the first six rows, if argument 1 is the Prince, self-exclusion prevents testing his shape. `00583970` is more discriminating: the behavior object (argument 1) and excluded object (argument 3) can differ. It temporarily adds `0x20` to argument 1, while the query takes its mask from the excluded object; the two must not be conflated. The query also requires earlier branches, including a zero result from `0048DD10` and a nonzero behavior field +1470.

## Next investigation and limits

Follow the caller and argument construction of `00583970`, plus the object returned by `0049DC70(0)` in `00561340`. Resolve the owning behavior/resource and check existing menu captures before requesting any new observation. These routes retain a possible distinction between the behavior owner and the excluded object. No live query against `CC000423`, key-54 lookup, nonzero property rejection or successful geometric hit is established yet.

If an active route is found, record both exclusions (where applicable), candidate-list ownership, target key, mode, effective mask, property and outcome before exclusion/filter branches. This avoids mistaking an excluded Prince for an unreferenced shape. No functional names are assigned to individual mask bits.

## Evidence

Private read-only Ghidra exports of 16 callers, assembly, incoming references, exporter and SHA-256 manifest: `reports/prince-query-origins-20261202/`. The underlying reader/wrapper exports remain in `reports/prince-type3-readers-20261202/`.

Related: [type-3 readers](2026-12-02-prince-type3-readers.md), [captured ownership](2026-12-02-prince-shape-capture-users.md), [source properties](2026-12-02-menu-collision-links.md).
