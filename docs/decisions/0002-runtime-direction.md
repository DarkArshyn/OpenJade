# Architecture direction and evidence-driven roadmap

Date: 2026-11-29. Code baseline: `fde2cd2`. Status: owner-authorized principles and proposed migration; **not an implemented redesign**.

This is the canonical planning document. The [developer guide](../../README-dev.md) owns commands and current workflows; the [engine guide](../../engine/README.md) owns current runtime usage; [observations](../observations/) own dated experimental evidence. This document separates today's architecture from proposed responsibilities and acceptance gates. No dates or completion percentages are forecast.

## Priorities and enduring principles

P0 is Prince animation and collision research while preserving existing previews.<br>
P1 is consolidation and reproducible validation.<br>
P2 is internal data and architectural boundaries.<br>
P3 is native original-resource loading<br>
P4 is a reusable runtime<br>
P5 is a first playable area and then Sands of Time<br>
P6 is evidence-based expansion to other Jade games. These are arbitration priorities, not mandatory serial phases.

Documentation must not block P0.

- Reimplement Jade behavior independently, not a general-purpose engine or the original executable's memory layout. Use legally obtained game resources, observable behavior, independently established formats and usable public specifications. Historical proprietary sources are not implementation templates.
- Preserve source values and unknown fields needed for fidelity. Unknown bit names do not prevent implementing a verified operation; they do prevent invented gameplay labels and unsupported generalization.
- Keep decoded source data, resource definitions, live state and GPU representation conceptually distinct. Proprietary layouts and research packages are not permanent internal contracts.
- Prefer small, reversible changes driven by demonstrated needs. No speculative ECS, external physics replacement, scripting language or multigame framework.
- Keep research tools, prepared packages and old diagnostic fixtures while useful. The final runtime must not require Python, PowerShell or C# conversion before loading Jade resources.
- Record understanding, implementation and validation separately. Preserve Windows/Linux/macOS evidence without implying untested portability, performance or fidelity.
- Original inputs remain read-only. Private captures, native disassembly, extracted assets and historical sources remain outside published artifacts. Public documentation must preserve honest provenance.

These principles belong here alongside their rationale. No AGENTS.md was found in the inspected repository. Creating one merely to duplicate this policy would introduce a second authority; it is not necessary now. If agent discoverability becomes a problem, propose a short root AGENTS.md linking here and to existing contribution/encoding rules, rather than copying the roadmap. Creating that instruction file is a separate owner decision.

## Current architecture and concrete pressure points

The [workspace manifest](../../engine/Cargo.toml) has four members, not the proposed eleven components. `jade-assets` and `jade-render` have no declared external dependencies. `jade-render-vulkan` depends on both, ash and window integration; `jade-viewer` depends on assets, Vulkan and winit. This declared graph has no crate cycle.

| Current code | Observed responsibility | Risk and bounded response to consider |
| --- | --- | --- |
| [Scene and loader](../../engine/crates/jade-assets/src/lib.rs), `Scene`, `Scene::load` | Packed render vertices, texture slots, camera, draws, actor and effect instances; sidecars discovered by basename | Loading, render transport and live state share one object. Introduce explicit definitions/instances only when a second loading path or simulation consumer requires them; retain the package adapter. |
| [Actor](../../engine/crates/jade-assets/src/actor.rs), `Actor`, `Reader`, `render_vertices_for_camera` | Bone/track data, sheath cached state, idle sequencing, skinning and lighting | Shared immutable clips and per-instance controller state are not separate contracts. A future second actor must not share mutable playback caches inadvertently. Characterization tests precede any split. |
| [Native UI](../../engine/crates/jade-assets/src/native_ui.rs), `NativeMenu`, `tick` | UI loading, menu state and settings behavior in the asset crate | The crate name understates its responsibility. Move no files solely for naming; define state/event ownership when gameplay integration needs it. |
| [Vulkan presenter](../../engine/crates/jade-render-vulkan/src/window.rs), `Presenter`, actor evaluation and `advance` calls around lines 484-565 | Actor pose/light evaluation and advancing vegetation, cloth and particles during rendering | Simulation scheduling is coupled to presentation. A future simulation step should feed render snapshots, preserving existing time/random semantics and measured performance. Do not assume a universal 60 Hz tick. |
| [Viewer](../../engine/apps/jade-viewer/src/main.rs), `App`, event handling and menu ticking | Window/input, elapsed time, menu events, persistence and diagnostics | Gameplay ownership could accumulate here. Keep this application a diagnostic client; extract reusable behavior only when independently specified. |
| [Render diagnostics](../../engine/crates/jade-render/src/lib.rs) | `AdapterInfo` and `ProbeReport` | This is not yet a backend-neutral scene/render API. A full abstraction or second backend is not justified solely by its name. |
| [Scene exporter](../../src/export_engine_scene.py), `convert` | Consumes prepared scene JSON/OBJ, camera samples and texture inputs, emits package and provenance | Preparation is not a clean archive-to-runtime dependency resolver. Preserve its evidence and use it as a differential oracle within its known scope. |
| [Actor reader](../../engine/crates/jade-assets/src/actor.rs), [UI reader](../../engine/crates/jade-assets/src/native_ui.rs), [particle decoding](../../engine/crates/jade-assets/src/rain.rs) | Several local binary-reading implementations | Centralizing bounds/endianness/error context is a candidate, not permission to merge different format assumptions. Preserve rejection behavior with malformed-input fixtures. |

These are maintainability risks inferred from the inspected code, not demonstrated runtime failures. Existing optimization of asset math and CPU/GPU overlap must survive later ownership changes. No restructuring is needed to continue native collision measurements.

## Environment and loading boundary

The owner's reference inputs are GOG files extracted with innoextract into `C:\OpenJade\game\TSoT-GOG`, **not a conventional Windows installation**. The inspected directory contains `prince.bf`, `POPData.BF`, `POP.EXE`, `PrinceOfPersia.EXE`, `Sound/`, `Video/`, support directories and additional extracted content. Presence of these files does not establish an installed, runnable game or registry entries.

Current previews consume prepared packages. Future native loading should accept a configurable, platform-independent data root, discover/validate the required files and report missing or unsupported inputs. Do not hard-code this local path, require registry discovery, flatten/rewrite the source tree or write caches/profiles beside original files. Extracting a GOG installer remains distinct from manually extracting/converting Jade resources; the native-loading goal removes the latter requirement.

Dynamic GOG measurements use a separately prepared research copy with a specific executable hash, probe and restoration procedure. Existing captures are evidence of those runs, not proof that the unmodified extracted tree runs on every host. Any new capture must check its executable, dependencies and instrumentation prerequisites. This documentation mission did not launch the game or validate a new execution environment.

## Prince research boundary

| Capability | Understanding | Runtime implementation | Validation and remaining limit |
| --- | --- | --- | --- |
| Menu actor and equipment | Source-backed skeleton, selected clips/controllers and light terms established within diagnostic scope | Prepared actor, sheath, idle sequence and balcony placement present | See [engine actor workflow](../../engine/README.md#prince-actor-diagnostic); not a controllable character |
| Animation to movement | [Transition/root blend](../observations/2026-11-26-prince-root-motion.md) and [velocity application](../observations/2026-11-26-prince-velocity-application.md) measured | Research only for locomotion | 136 positive-dt updates: displacement residual at most 0.000007645913 source unit; no universal movement/solver claim |
| Contact geometry | [Original primitives](../observations/2026-11-27-prince-collision-primitives.md), [sphere attribution](../observations/2026-11-28-prince-sphere-contact-attribution.md), [triangle reconstruction](../observations/2026-11-28-prince-triangle42-geometry.md) | Research only for continuous collision | Triangle-42 captured contacts are face cases. Synthetic edge/vertex fixtures do not validate native edge/vertex response. Geometric residual is not zero or conclusively explained. |
| Correction application | [Native adjustment](../observations/2026-11-27-prince-triangle42-application.md) measured | No general solver | 147-frame XY comparison residual at most 0.000005795548; Z and other contacts outside that formula |
| Rejection/filter state | [Per-record branch capture](../observations/2026-11-28-prince-contact-exit-conditions.md), [initial mask caller](../observations/2026-11-29-prince-mask-caller.md) | No runtime collision change | 766 records reject through zero property intersection; set 2CC4 / clear 0220 captured. Individual bit categories unknown. |

Each number applies to its linked capture, not a new test or a tolerance chosen for future code. A later implementation must reproduce the recorded inputs and account for residuals; it must not silently fit constants or phase offsets. Preserve contact-record validity, property selection, coordinate spaces and correction order before claiming collision support.

## Proposed internal data model

These are responsibilities, not final Rust types, crate names or a new serialized schema.

| Layer | Proposed contents and boundary | Acceptance example |
| --- | --- | --- |
| Source bytes | Read-only archive/file access, resource keys, edition/version identity, byte ranges | Same selected bytes and hashes as the existing extractor; bounded failure on truncated input |
| Decoded records | Format-specific fields, raw unknown values, reference keys and source provenance | Decode results comparable to independent tools without inventing missing semantics |
| Resource definitions | Immutable meshes, textures/mips, materials, skeletons/clips, collision primitives, scene templates | Prepared and native adapters resolve to equivalent definitions for a bounded slice |
| Live instances | Transforms, animation cursors, controller state, collision masks, particle state, event queues | Two instances share definitions without sharing mutable controller state |
| Render snapshot | Camera, draw data, material state and current deformations | Fixed simulation state renders repeatedly without advancing simulation |
| GPU realization | Vulkan buffers/images/descriptors, upload lifetimes, synchronization | Recreating a swapchain does not reload original resources or reset gameplay state |
| Research interchange | Existing .ojscene/.ojui and sidecars | Old comparison packages remain usable during migration |
| Optional cache | Regenerable decoded/derived data keyed by source identity, decoder/schema version and options | Cache deletion does not change behavior; stale cache is rejected/rebuilt |

Resource identity must include sufficient archive/edition context; a numeric key alone must not silently alias a resource from another title. Reference resolution needs explicit missing/cyclic/unsupported outcomes. Exact handle representation, cache schema and load/unload policy remain open.

Coordinate conventions, units, matrix composition, time units, animation sample semantics and color encodings must be explicit at adapters. Do not convert every source into a guessed common convention. Keep unknown collision property bits as raw typed values until their category semantics are proven; do not reuse contact flags as that type.

## Incremental migration proposal

1. **Characterize first:** retain current package outputs, provenance, numerical comparisons, UI persistence tests and frame-time scenarios. Select one resource slice with a known dependency chain; do not build a universal schema first.
2. **Bounded native byte access:** implement BF/BIG index access and recognized decompression only after a separate approved implementation proposal. Compare stored and decoded bytes against existing tools, including malformed input, bounds and unsupported versions.
3. **One dual-input slice:** let a prepared-package adapter and a native decoder provide the same bounded resource definition, initially a simple textured mesh or another independently specified slice. Compare geometry, dimensions, mips, references and transforms before pixels.
4. **Expand dependency closure:** move menu resources one verified family at a time. Detect missing dependencies instead of silently substituting captured values. Retain explicit diagnostic fallbacks, never present a hybrid path as fully native loading.
5. **Separate instance stepping when needed:** move ownership of live state and timing out of presentation behind a small interface, with event/order and frame-time regression checks. Preserve stateful cloth, particles and actor controllers; a fixed-time renderer test alone cannot establish live timing fidelity.
6. **Close the menu path:** launch the menu from the configured original data root without required exports or optional cache, then exercise navigation, Camera02 and balcony actor. Keep the prepared path for differential diagnosis.

Steps 2-4 and 5 can progress independently where their contracts are verified. No migration must delay the next Prince capture. At each slice, compare old and new paths, keep rollback possible and remove obsolete preparation only after equivalent coverage exists. No step is implemented by this document.

## Component choices: retained, revised and deferred

| Proposal | Assessment |
| --- | --- |
| jade-formats / jade-assets | Useful boundary between decoding and resource management; begin as modules if sufficient. Assets should not become the owner of every simulation system. |
| jade-runtime | A reusable instance/event/simulation responsibility is justified by current presenter coupling; crate creation and public API await a bounded extraction proposal. |
| jade-render / jade-render-vulkan | Preserve Vulkan isolation; grow contracts from actual snapshot consumers, not a hypothetical renderer abstraction. |
| jade-core | No demonstrated need for a new common crate. Share small primitives only when ownership and multiple consumers are clear. |
| jade-platform | Platform concerns already exist in viewer/backend. A separate crate is optional, not a portability prerequisite. |
| jade-audio | Needed functionality eventually; implementation/library selection requires a separate proposal and supported-resource evidence. |
| jade-games | Isolate TSoT behavior conceptually first; do not introduce multigame dispatch or wrappers without a second verified use case. |
| jade-viewer / openjade | Keep viewer as diagnostics. A separate executable becomes useful once a reusable loading/runtime path exists, not before. |
| ECS, physics engine, new scripting language | Deferred: none is required by current evidence; substituting an off-the-shelf solver could lose native behavior. |

The proposed eleven-component layout is therefore not adopted mechanically. No new crate, dependency, runtime behavior or Cargo change is authorized by this documentation mission.

## Roadmap and acceptance gates

Understanding and reimplementation remain two parallel tracks in every phase. Each gate needs linked evidence, implementation scope and a recorded environment; passing one does not imply game completeness.

| Phase / objective | Prerequisites and dependencies | Main risk | Verifiable acceptance gate |
| --- | --- | --- | --- |
| 0: Prince and menu research (current P0/P1) | Existing source identities, native captures and working diagnostics | Overgeneralizing one contact or idle scenario | Record movement/contact stages with original geometry; classify unsupported branches; compare fixed menu, Camera02 and balcony at matched framing; inventory present/missing/unverified effects. Integrate only independently specified behavior. |
| 1: Consolidate foundations (P1/P2) | Audit actual loaders and consumers; preserve existing tests | Premature abstraction or duplicate formats | Document ownership, provenance and error contracts for one selected resource slice; map current adapters and tests; separate proposed from implemented boundaries. This document is a planning baseline, not completion of that gate. |
| 2: Native loading and reusable runtime (P3/P4) | Bounded archive/decompression checks, resource identities, definitions/instances, event/time contract | Hidden export dependencies; render-driven simulation | Start the TSoT menu from configurable original files with no mandatory exports/cache. Verify resource parity, menu actions, Camera02, actor/effects and persistence; compare equivalent simulation traces at 30/60/120 Hz presentation with declared tolerances and measured frame times. |
| 3: First playable area (P5) | Source-backed scene hierarchy, character controller, collision response, input and required event behavior | Placeholder scripts or collision response presented as fidelity | Load one named original area; execute a documented movement/turn/stop/contact/entry route; compare native transitions, positions and camera behavior; unsupported interactions reported explicitly. |
| 4: Complete TSoT (P5) | Validated area loading and reusable resource/runtime mechanisms | Declaring completion from menu or one level | Track required traversal, combat, time powers, characters, interactions, saves, localized audio/BIK and progression. Validate a reproducible full progression plus save/load, language and regression scenarios before claiming completion. |
| 5: Other Jade games (P6) | Mature TSoT path and independently documented version differences | Treating archive version as game compatibility | For each title, validate archive and resource variants separately, identify shared code versus adaptations, then demonstrate an explicit scene/behavior milestone. No compatibility claim from an archive open alone. |

BIG v34 (BG&E), v37 (TSoT) and v38 (WW/T2T) are version distinctions supplied by the owner's research direction. The inspected [current reader](../../src/OpenJade.Big.psm1) accepts only little-endian v37; [format notes](../formats/BIG.md) delimit that support. This mission does not independently validate v34/v38 resources or those title mappings. A shared v38 header never proves shared animation/material/gameplay formats.

Cross-cutting gates: retain documented Windows/Linux/macOS checks; exercise long sessions, repeated transitions, resizing and CPU/GPU/presentation timings; verify all menus, setting confirmation/revert/defaults and profiles at multiple resolutions. Uncropped 16:9 composition and refresh-independent behavior are acceptance targets, not completed support. Audio/theme/UI sounds and language-dependent BIK playback need their own decoding, looping, volume and sequence evidence. They remain behind immediate Prince/collision research.

Use the bounded Prince table above as the initial understanding/implementation/validation matrix. Extend it with links as other gates become active, rather than creating a second chronological observation log. A future F3 inspector may expose resource/state/timing data, but is not a new immediate workstream.

## Decisions requiring a separate proposal

Before functional work: choose the first native resource slice; define its minimum internal contract and ownership; specify the simulation/event clock boundary; decide whether modules suffice or a crate extraction is necessary. Cache policy, asynchronous loading, audio/video dependencies, original scripting support, additional backends and multigame boundaries remain open. Approval of this roadmap does not approve those implementations.

## Next concrete Prince investigation

Resume at `0059DAB6`, without recapturing the already established initial set/clear values. Establish the real containing-function entry and lifecycle context, then trace construction and selection of the nonzero property entries returned through `006C3ED0`. Link property key, source resource/triangle, instance mask and branch result within the same contact record. The previous triangle-42 capture has property word zero and cannot distinguish any selected bit.

First reuse existing native exports/captures and resource tables. Only if missing evidence requires it, prepare a targeted capture with a specified scenario. Acceptance: identify at least one source-backed nonzero property entry and reproduce its filter result from captured inputs, or explicitly record why the current scene provides none. Name individual categories only with behavioral evidence. In parallel, the already verified generic intersection operation can be specified without naming bits; a runtime solver still requires correction ordering and untested contact-feature coverage. This avoids turning semantic naming into an artificial blocker.

## Review validation

This mission inspected the four Cargo manifests, scene/actor/UI readers, presenter scheduling, viewer event handling, exporter and referenced collision observations against the clean `fde2cd2` checkout. It inventoried the extracted data root without modifying it. Validation completed: all five changed Markdown documents decode as UTF-8 with LF endings, all 191 local links/anchors checked resolve, and git diff --check passes. The final changed-file list contains only those five documentation files. No new native capture, Rust/GPU test, platform validation, game launch or performance measurement is claimed. Existing numerical and platform results retain their original date and scope.
