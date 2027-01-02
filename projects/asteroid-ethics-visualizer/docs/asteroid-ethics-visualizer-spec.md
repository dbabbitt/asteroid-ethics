---
jira: DOC-VIS
status: Draft
priority: Medium
---

# asteroid-ethics-visualizer — specification

Companion to [asteroid-ethics-visualizer-plan.md](asteroid-ethics-visualizer-plan.md), [asteroid-ethics-visualizer-affordances.md](asteroid-ethics-visualizer-affordances.md), and [asteroid-ethics-visualizer-inventory.md](asteroid-ethics-visualizer-inventory.md).

## 1. Overview

### 1.1 Purpose
Provide an interactive, near-real-time browser-based visual animation of multi-party robot dispute negotiations and mining scenarios from the Asteroid Ethics simulation engine so that the ethical resolution process (argumentation ethics, first possession, proportional force, settlements) is clear and educational rather than opaque text.

### 1.2 Scope
Includes consumption of a structured JSON event stream from the `ae` binary, free-2D spatial rendering of the asteroid surface and robots, negotiation overlays with auto-generated rule annotations, playback controls, side-by-side comparison, export, complete visual fidelity to all representable elements present or implied in the event stream, a distinct catalog representation for every robot kind, affordance type, action kind, and colony unit act in the affordance research, and a contract inventory that joins emitted event fields and ids to parse and render rules. A representation may be a manipulator pose, other iconography, or a movement sequence.  
See section 7 for explicit exclusions.

### 1.3 Target use case
- Viewer / Educator: watches a run, pauses, steps through events, and understands why a dispute resolved a particular way.
- Researcher / Project Maintainer: selects seeds, compares rule variants, inspects events, and exports clips.
- Animator / Integrator: consumes the structured event stream produced by the Rust binary.

## 2. Requirements

### 2.1 Functional requirements

| ID | Requirement | Priority |
|----|-------------|----------|
| FR-1 | The visualizer shall consume a structured JSON event stream from `ae sim` or `ae colony` containing at minimum timestamp/step, robot ID, action type, holdings, force level, and outcome/verdict. | Must |
| FR-2 | The visualizer shall render a free 2D asteroid surface with resource deposits, robot positions and movement, and visual distinction between robots. | Must |
| FR-3 | The visualizer shall display the argumentation layer (proposals, objections, self-application, verdict) so a user can identify which argument prevailed and why without reading raw terminal output. | Must |
| FR-4 | The visualizer shall support play, pause, single-step, variable speed, seed selection, and side-by-side comparison of two rule sets. | Must |
| FR-5 | Educational annotations shall be auto-generated from the model’s rule names and shall be toggleable. | Must |
| FR-6 | The visualizer shall support export of a short sequence as video/GIF or a reproducible event log. | Should |
| FR-7 | Every element stated or implied in the structured event stream that can be shown must be shown: land/terrain when present, robot morphology (arms/manipulators, legs/drive units) when described, any object that is threatened or used must be shown brandished or used accordingly, and every catalog representation for robot kinds, affordance types, action kinds, and colony unit acts. | Must |
| FR-8 | The event stream shall be delivered via a local WebSocket (preferred) or Server-Sent Events transport, with an optional JSONL file recording for offline replay. | Must |
| FR-9 | The stream shall begin with an init/scene message describing world geometry, deposits, robot morphology, robot kind, the 68 catalog representations, and initial state, followed by per-step or per-action event/delta messages. | Must |
| FR-10 | The visualizer shall represent each of the 6 robot kinds, 12 affordance types, 10 action kinds, and 40 colony unit acts catalogued in the affordance research with its own distinct representation (68 catalog entries). A representation shall be a manipulator pose, other iconography, or a movement sequence, as assigned in the affordance research. Init shall carry the full catalog on every run. Each event shall highlight the catalog entries for the acting robot kind, the action kind, any colony unit act, and the affordances that act requires. | Must |
| FR-11 | Verification shall inventory emitted event fields, object ids, deposit ids, robot ids, catalog ids, argument presence, and outcome presence, join that inventory to StreamConsumer parse rules and SceneRenderer placement rules, and reject any stream whose emitted ids cannot be parsed and rendered. Object ids shall be `drill-{robotId}` or `ore-{robotId}` for an init robot. The inventory research defines the four inventories, run matrix, and coverage matrix. | Must |

### 2.2 Non-functional requirements

| ID | Requirement | Priority |
|----|-------------|----------|
| NFR-1 | End-to-end latency from event emission to visual update shall be < 200 ms under normal load on a modern laptop. | Must |
| NFR-2 | The same seed and options shall produce identical visual sequences. | Must |
| NFR-3 | Delivery platform is browser-based; the visualizer runs on the same machine as the Rust binary or consumes a recorded log. | Must |
| NFR-4 | Showcase (4 robots, 8 shifts) and colony-scale runs shall render without dropping frames. | Must |
| NFR-5 | High-contrast mode and keyboard controls for playback shall be available. | Should |
| NFR-6 | Strict type checking and linting of the visualizer codebase shall be the primary verification mechanism for structural invariants. | Must |
| NFR-7 | The contract inventory shall run as a review harness and as Vitest and cargo checks over the inventory run matrix, and those checks shall fail on a join mismatch. | Must |

## 3. Design

### 3.1 Configuration structure
Configuration is supplied by the `ae` binary via the event stream and by optional command-line flags on the visualizer host. Secrets are not required. Runtime prerequisites are a modern browser and the ability to reach a local WebSocket or SSE endpoint (or to load a JSONL file). Verification entry points are the browser console, network panel, and the visualizer’s own debug overlay.

### 3.2 Data model

| Field | Type | Description |
|-------|------|-------------|
| schema_version | string | Version identifier of the event schema. |
| seed | integer | Random seed used for the run. |
| options | string | Rule-variant options (e.g. `--preempt first`). |
| world | World | Description of free-2D space and terrain features. |
| deposits | Deposit[] | Resource deposits with position and type. |
| robots | Robot[] | Robots with id, kind, position, morphology, status, holdings. |
| sceneObjects | CatalogObject[] | The 68 catalog entries: 6 robot kinds, 12 affordance types, 10 action kinds, 40 colony unit acts. Each entry names a representation: manipulator, icon, or movement. |
| step | integer | Simulation step or shift number. |
| action | ActionKind | Closed enumeration: mine, claim, threaten, propose, strike, settle, fault, brandish, use, move. |
| robotKind | RobotKind | Closed enumeration of the acting robot’s kind. |
| colonyAct | ColonyAct | Closed enumeration of the 40 colony unit acts; present on crew colony events and on non-crew or off-crew deposit snapshots when the log act maps to a unit act (e.g. `Gathers`, `Strikes`). Omitted on world `Wears` / `Revives` / `Lands` and tick `runs down` deposit snapshots. |
| affordances | AffordanceKind[] | Affordance types the current act requires. |
| objects | ObjectUse[] | Objects involved, each marked brandished or used. Each `id` is `drill-{robotId}` or `ore-{robotId}` for an init robot, so SceneRenderer can place it. |
| catalogIds | string[] | Catalog ids highlighted by this event. |
| force_level | integer | Degree of force applied. |
| argument | ArgumentStep | Proposal, objections, self-application, rule names. |
| outcome | Verdict | Final or intermediate outcome. |
| text | string | Human-readable act line from the sim log. |
| holdings | map | Per-robot ore snapshots after the act. |
| positions | map | Per-robot scene coordinates after the act. |
| statuses | map | Per-robot status labels after the act. |
| deposits | Deposit[] | Optional on showcase events; required on every colony stream event as a full post-act deposit snapshot (veins, plots, homestead holdings, and any `deposit-ore-{x}-{y}` tile piles on the map after that act). |
| depositSnapshot | boolean | When true, the event is a weather, tick, or non-crew deposit refresh: `robotIds` names the log actor (who may be absent from init crew), and `colonyAct` is omitted only for world acts and tick summaries. |

Illegal states are unrepresentable: action kinds, robot kinds, affordance types, colony unit acts, and catalog representations are closed enumerations; morphology flags are explicit booleans; object use is a discriminated union of brandished vs used; catalog ids are the 68 ids in the affordance research; object ids are `drill-{robotId}` or `ore-{robotId}` for an init robot.

Catalog representations are distinct from deposits, land, and brandished/used `drill-*` and `ore-*` objects. A manipulator pose or movement sequence may play on the acting robot. World acts `Wears`, `Revives`, and `Lands` may be shown as movement sequences. Deposit ids, robot ids, and the inventory join are listed in the inventory research.

### 3.3 Component design

| Component | Responsibility |
|-----------|---------------|
| StreamConsumer | Connects to local WebSocket or SSE (or loads JSONL) and yields typed events. |
| SceneRenderer | Renders free-2D world, deposits, robots (with morphology and kind), brandished/used objects, and the 68 catalog representations (manipulator, icon, or movement). |
| OverlayRenderer | Renders speech bubbles, argument log, and auto-generated rule annotations. |
| PlaybackController | Implements play, pause, step, variable speed, and side-by-side comparison. |
| Exporter | Produces video/GIF or reproducible JSONL. |

## 4. File changes

| File | Change type | Notes |
|------|-------------|-------|
| visualizer/src/types.ts | Add | Strict TypeScript types for the event schema, including robot kinds, affordances, colony acts, and catalog representations. |
| visualizer/src/stream.ts | Add | WebSocket / SSE / JSONL consumer. |
| visualizer/src/renderer.ts | Add | Free-2D scene, catalog representations, and overlay rendering. |
| docs/asteroid-ethics-visualizer-affordances.md | Add | Robot kinds, affordance types, action kinds, colony unit acts, and the 68-entry catalog with manipulator, icon, or movement representations. |
| docs/asteroid-ethics-visualizer-inventory.md | Add | Spec, emitter, consumer, and observed inventories; run matrix; coverage matrix; review harness and Vitest/cargo join checks. |
| visualizer/src/playback.ts | Add | Playback controls and comparison. |
| visualizer/index.html | Add | Browser entry point. |
| ae/src/stream.rs | Add | JSON event stream emission (WebSocket or SSE). |

## 5. Acceptance criteria

- A showcase run (`ae sim --showcase`) drives the visualizer with < 200 ms end-to-end latency per event and all four robots, deposits, and key events visible.
- A user can identify which robot’s argument prevailed and why from the visual + overlay alone, with auto-generated rule-name annotations toggleable.
- A user can pause, single-step forward and backward through an 8-shift showcase and compare a default run against a `--preempt first` variant side-by-side.
- A 30-second exported clip of a dispute resolution is reproducible from the original seed and options.
- All representable elements implied by the event stream (land, robot morphology, threatened or used objects) appear in the animation.
- Every robot kind, affordance type, action kind, and colony unit act appears with its own manipulator, icon, or movement representation, and the current event highlights the catalog entries that step uses.
- The same seed and options produce identical visual sequences whether consumed live or from a recorded JSONL.
- The contract inventory join passes for the inventory run matrix: every emitted object id renders, every required overlay is present, and live versus recorded inventories match.

## 6. Testing strategy
Static type checking (strict TypeScript) and linting prove schema conformance, closed action kinds, closed robot kinds, closed affordance types, closed colony unit acts, catalog id invariants, and morphology invariants. Targeted unit tests cover stream parsing and playback state transitions. Integration tests run a recorded showcase JSONL through the full renderer and assert visual presence of robots, deposits, objects, and all 68 catalog representations. The contract inventory harness and the Vitest and cargo inventory checks join emitter output to parse and render rules over the inventory run matrix. Manual demo steps verify latency and educational clarity. No broad runtime suites are required for invariants already proven by types.

## 7. Out of scope
- Replacing or modifying the core Lean proofs or exhaustive enumeration engine.
- Creating a full 3D game or high-fidelity physics simulation.
- Supporting arbitrary user-defined ethical rules outside the project’s model.
- Real-time multi-user collaboration or networked multiplayer.
- Automatic generation of new ethical theorems.

## 8. References
- JIRA: [DOC-VIS](https://keeper.atlassian.net/browse/DOC-VIS)
- Asteroid Ethics project: https://github.com/e2/asteroid-ethics
- See the companion [implementation plan](asteroid-ethics-visualizer-plan.md) for configuration examples and component interfaces.
- See the companion [affordance research](asteroid-ethics-visualizer-affordances.md) for robot kinds, affordance types, action kinds, colony unit acts, catalog ids, and manipulator, icon, or movement representations.
- See the companion [inventory research](asteroid-ethics-visualizer-inventory.md) for the spec, emitter, consumer, and observed inventories, the run matrix, the coverage matrix, and the review-harness and Vitest/cargo join checks.
