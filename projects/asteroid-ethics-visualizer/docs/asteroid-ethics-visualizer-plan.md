# asteroid-ethics-visualizer — implementation plan

Companion to [asteroid-ethics-visualizer-spec.md](asteroid-ethics-visualizer-spec.md), [asteroid-ethics-visualizer-affordances.md](asteroid-ethics-visualizer-affordances.md), and [asteroid-ethics-visualizer-inventory.md](asteroid-ethics-visualizer-inventory.md) · JIRA: [DOC-VIS](https://keeper.atlassian.net/browse/DOC-VIS)

---

## 1. Configuration examples

<!-- See spec 3.1 and 2.2 for configuration, toolchain, and static-analysis contracts -->

```json
{
  "compilerOptions": {
    "strict": true,
    "noImplicitAny": true,
    "strictNullChecks": true,
    "noUncheckedIndexedAccess": true,
    "exactOptionalPropertyTypes": true,
    "target": "ES2022",
    "module": "ESNext",
    "moduleResolution": "bundler"
  }
}
```

```json
{
  "extends": "eslint:recommended",
  "rules": {
    "@typescript-eslint/no-explicit-any": "error",
    "@typescript-eslint/no-unsafe-assignment": "error"
  }
}
```

### Reproducible setup & verification commands

```bash
# Prerequisites: Node 20+, modern browser, local ae binary
npm install
# Secret/config injection: none required
npm run typecheck   # tsc --noEmit
npm run lint        # eslint src
npm test            # vitest, including inventory join checks
npm run inventory   # review harness: spec/emitter/consumer/observed join over the run matrix
npm run dev         # local server that proxies or hosts the visualizer
# Rust emitter inventory: cargo test --test visualizer_stream
```

---

## 2. Data model definitions

<!-- See spec 3.2 for the data model contract. Catalog ids and counts are in asteroid-ethics-visualizer-affordances.md §10. Object ids, deposit ids, and the inventory join are in asteroid-ethics-visualizer-inventory.md. -->

```typescript
type ActionKind =
  | "mine"
  | "claim"
  | "threaten"
  | "propose"
  | "strike"
  | "settle"
  | "fault"
  | "brandish"
  | "use"
  | "move";

type RobotKind =
  | "sim-f"
  | "sim-d"
  | "sim-drone"
  | "colony-robot"
  | "colony-drone"
  | "colony-good";

type AffordanceKind =
  | "locomotion"
  | "manipulation"
  | "mining-work-tools"
  | "cargo-hold"
  | "power"
  | "force"
  | "visible-arming"
  | "sight"
  | "speech-argument"
  | "repair"
  | "construction"
  | "operator-guardian-link";

type ColonyAct =
  | "Goes"
  | "Uses"
  | "Marks"
  | "Leaves"
  | "Gathers"
  | "Eats"
  | "Gives"
  | "Sells"
  | "Takes"
  | "Demands"
  | "Strikes"
  | "Aims"
  | "Asks"
  | "StandsDown"
  | "Refuses"
  | "Disarms"
  | "Holds"
  | "Releases"
  | "Gags"
  | "Frees"
  | "Accuses"
  | "Cuts"
  | "Queues"
  | "Speaks"
  | "Repays"
  | "Pardons"
  | "Collects"
  | "Adopts"
  | "Hands"
  | "Abandons"
  | "Repairs"
  | "Harms"
  | "Sends"
  | "Builds"
  | "TakesUp"
  | "Scraps"
  | "Wills"
  | "Hires"
  | "Joins"
  | "Quits";

type CatalogCategory = "robot-kind" | "affordance" | "action-kind" | "colony-act";

type CatalogRepresentation = "manipulator" | "icon" | "movement";

interface Point {
  readonly x: number;
  readonly y: number;
}

interface CatalogObject {
  readonly id: string;
  readonly category: CatalogCategory;
  readonly key: string;
  readonly representation: CatalogRepresentation;
  readonly position?: Point;
}

interface RobotMorphology {
  readonly hasArms: boolean;
  readonly hasLegs: boolean;
}

interface ObjectUse {
  readonly id: string; // drill-{robotId} or ore-{robotId} for an init robot
  readonly kind: "brandished" | "used";
}

interface LandPolygon {
  readonly id: string;
  readonly kind: string;
  readonly points: readonly Point[];
}

interface World {
  readonly width: number;
  readonly height: number;
  readonly land: readonly LandPolygon[];
}

interface Deposit {
  readonly id: string;
  readonly kind: string;
  readonly position: Point;
  readonly amount: number;
}

interface Robot {
  readonly id: string;
  readonly kind: RobotKind;
  readonly owner: string;
  readonly role: string;
  readonly position: Point;
  readonly morphology: RobotMorphology;
  readonly status: string;
  readonly holdings: Readonly<Record<string, number>>;
}

interface ArgumentStep {
  readonly proposal: string;
  readonly objections: readonly string[];
  readonly selfApplication: string;
  readonly ruleNames: readonly string[];
  readonly prevailed: string;
}

interface Verdict {
  readonly kind: "intermediate" | "final";
  readonly summary: string;
  readonly ruleNames: readonly string[];
  readonly prevailed?: string;
}

interface InitMessage {
  readonly type: "init";
  readonly schemaVersion: string;
  readonly seed: number;
  readonly options: string;
  readonly world: World;
  readonly deposits: readonly Deposit[];
  readonly robots: readonly Robot[];
  readonly sceneObjects: readonly CatalogObject[];
}

interface EventMessage {
  readonly type: "event";
  readonly step: number;
  readonly action: ActionKind;
  readonly robotKind: RobotKind;
  readonly colonyAct?: ColonyAct;
  readonly affordances: readonly AffordanceKind[];
  readonly catalogIds: readonly string[];
  readonly robotIds: readonly string[];
  readonly objects: readonly ObjectUse[];
  readonly forceLevel: number;
  readonly text: string;
  readonly holdings: Readonly<Record<string, Readonly<Record<string, number>>>>;
  readonly positions: Readonly<Record<string, Point>>;
  readonly statuses: Readonly<Record<string, string>>;
  readonly deposits?: readonly Deposit[];
  readonly depositSnapshot?: boolean;
  readonly argument?: ArgumentStep;
  readonly outcome?: Verdict;
}
```

---

## 3. Component interfaces

<!-- See spec 3.3 for the component design contract -->

```typescript
interface StreamConsumer {
  connect(url: string): Promise<void>;
  loadJsonl(file: File): Promise<void>;
  onEvent(handler: (msg: InitMessage | EventMessage) => void): void;
  onStreamError(handler: (error: Error) => void): void;
  getIngestError(): Error | undefined;
}

interface SceneRenderer {
  renderWorld(world: World, deposits: readonly Deposit[]): void;
  renderRobots(robots: readonly Robot[]): void;
  renderObjects(objects: readonly ObjectUse[], positions: ReadonlyMap<string, Point>): void;
  renderCatalog(objects: readonly CatalogObject[], highlightedIds: readonly string[]): void;
}

interface OverlayRenderer {
  renderArgument(argument: ArgumentStep, outcome?: Verdict): void;
  renderVerdict(outcome: Verdict): void;
  clearArgument(): void;
  setSpeechText(text: string): void;
  getSpeechText(): string | undefined;
  clearSpeech(): void;
  setRuleAnnotationsVisible(visible: boolean): void;
  areRuleAnnotationsVisible(): boolean;
  getArgumentOverlay(): RenderedArgumentOverlay | undefined;
  getVerdictOverlay(): RenderedVerdictOverlay | undefined;
}

interface PlaybackController {
  play(): void;
  pause(): void;
  step(delta: number): void;
  setSpeed(factor: number): void;
  compare(other: EventMessage[]): void;
}

interface Exporter {
  exportJsonl(messages: readonly (InitMessage | EventMessage)[]): string;
  exportClip(messages: readonly (InitMessage | EventMessage)[]): Promise<Blob>;
}
```

---

## 4. Execution flow

<!-- See spec 1.2 and 1.3 for scope and target use case -->

```mermaid
flowchart TD
    A[Browser load] --> B[Connect WebSocket or load JSONL]
    B --> C[Receive InitMessage]
    C --> D[Render scene, deposits, robots with morphology,<br/>and all 68 catalog representations]
    D --> E[Receive EventMessage]
    E --> F[Update positions, show brandished/used objects,<br/>play manipulator, icon, or movement for kind, action,<br/>colony act, and affordances, render argument overlay]
    F --> G{Playback control?}
    G -->|play/step| E
    G -->|pause| H[Hold]
    G -->|export| I[Write JSONL or capture frames]
    I --> J[Complete]
```

---

## 5. Module exports

<!-- Lists what each module exposes for import by other components -->

- `src/types.ts` exports `ActionKind`, `RobotKind`, `AffordanceKind`, `ColonyAct`, `CatalogRepresentation`, `CatalogObject`, `InitMessage`, `EventMessage`, `Robot`, `ObjectUse`
- `src/stream.ts` exports `StreamConsumer` and `decodeWebSocketPayload`
- `src/renderer.ts` exports `SceneRenderer`, `OverlayRenderer`
- `src/playback.ts` exports `PlaybackController`
- `src/exporter.ts` exports `Exporter`
- `scripts/inventory.ts` builds the spec, emitter, consumer, and observed inventories, runs the inventory run matrix, applies every message through StreamConsumer and VisualizerState, and prints the join
- `tests/inventory.test.ts` asserts the Vitest inventory join over the run-matrix fixtures
- `rust/tests/visualizer_stream.rs` asserts the cargo inventory join over synthesized and recorded emitter streams

---

## 6. Integration tests

<!-- See spec 5 for the acceptance criteria being verified -->

```typescript
test("should render all robots and deposits when showcase JSONL is loaded", async () => {
  // Arrange: load recorded showcase JSONL
  // Act: feed to StreamConsumer + VisualizerState
  // Assert: five robots, four deposits, 68 catalog entries, F1 mining at {22,18} with ore 18.5, final used ore-F4, full restitution argument, nested rules held outcome, final settle catalogIds highlighted
});

test("should show argument overlay when argument present", async () => {
  // Arrange: representative claim event
  // Act: render through VisualizerState
  // Assert: proposal, selfApplication, rule names, prevailed party, and intermediate verdict on overlay
});

test("should set speech from event text and clear speech on init", async () => {
  // Arrange: representative init then claim event
  // Act: VisualizerState.apply init, claim, then re-apply init
  // Assert: getSpeechText undefined after init, equals claim event text after claim, undefined again after second init (clearSpeech)
});

test("should keep armed owes ore and holds loot statuses on rendered robots", async () => {
  // Arrange: representative brandish and take events
  // Act: VisualizerState.apply through each stop
  // Assert: D armed after brandish; F1 owes ore and D holds loot after take
});

test("should hide verdict rule names when FR-5 annotation toggle off", async () => {
  // Arrange: outcome-only fault or verdict overlay
  // Act: setRuleAnnotationsVisible(false)
  // Assert: getVerdictOverlay ruleNames empty while summary remains
});

test("should show brandished object when event kind is brandished", async () => {
  // Arrange: representative brandish event with ObjectUse kind brandished
  // Act: render
  // Assert: drill-D appears brandished at robot position
});

test("should support side by side when two streams compared", async () => {
  // Arrange: default vs preempt-first representative JSONL
  // Act: PlaybackController.compare plus parallel VisualizerState panes
  // Assert: divergent final objects, holdings, and rules held vs rules failed verdicts
});

test("should fail gracefully when malformed JSONL", async () => {
  // Arrange: malformed.jsonl (valid init and event, bad third line)
  // Act: StreamConsumer.loadJsonl into VisualizerState
  // Assert: throws at line 3; init scene still rendered
});

test("should match recorded representative JSONL when live WebSocket replays the same lines", async () => {
  // Arrange: showcase-representative.jsonl parsed via loadJsonlText
  // Act: same non-empty lines over WebSocket one frame per line with onEvent
  // Assert: live message sequence equals recorded parse (live vs recorded acceptance)
});

test("should show final verdict when outcome has no argument", async () => {
  // Arrange: representative final settle
  // Act: render full stream
  // Assert: final rules held verdict with no argument overlay
});

test("should show W8 verdict when fault event has no argument", async () => {
  // Arrange: representative F2 twitch fault
  // Act: stop on fault event
  // Assert: honest mistake, not aggression verdict only
});

test("should show W8 verdict when mistaken take fault has no argument", async () => {
  // Arrange: full showcase F1 takes ore from F3 by mistake
  // Act: stop on fault event
  // Assert: honest mistake F1 owes F3 verdict and used ore-F3 object
});

test("should show stand down verdict when shift4 settle has no argument", async () => {
  // Arrange: full showcase shift-4 F2 stand-down settle
  // Act: stop on outcome-only settle
  // Assert: F2 stood down; it was a fault with prevailed crew
});

test("should show contract verdict when outcome only propose has no argument", async () => {
  // Arrange: full showcase outcome-only hauling propose (agreed or release)
  // Act: stop on propose without argument
  // Assert: contract verdict on overlay only
});

test("should show argument overlay when argument has no outcome", async () => {
  // Arrange: full showcase shift-4 brandish argument without outcome
  // Act: stop on event
  // Assert: proposal, selfApplication, rule names on overlay; no verdict
});

test("should show argument overlay when shift5 refuse has no outcome", async () => {
  // Arrange: full showcase shift-5 stand-down refusal threaten
  // Act: stop on event
  // Assert: refusal argument with W7/K7 and no verdict
});

test("should clear overlay when event has neither argument nor outcome", async () => {
  // Arrange: representative claim then mine
  // Act: apply through mining event
  // Assert: overlay cleared; four miner drills rendered as used at robot positions
});

test("should show used drill and proportional force overlay when strike", async () => {
  // Arrange: representative crew stop-D strike
  // Act: stop on strike event
  // Assert: used drill-D, K7 proportional-force argument, D is stopped verdict
});

test("should render all 68 catalog representations when init is loaded", async () => {
  // Arrange: init with sceneObjects for 6 robot kinds, 12 affordances, 10 action kinds, 40 colony unit acts
  // Act: render through VisualizerState
  // Assert: every rendered catalog entry matches FULL_CATALOG research assignments, including colony-adopts/hires manipulator
});

test("should highlight catalog entries when event names kind action and affordances", async () => {
  // Arrange: catalog init plus claim event with catalogIds
  // Act: render
  // Assert: highlighted kind, action, and affordance ids
});

test("should highlight colony act when event names colonyAct", async () => {
  // Arrange: catalog init plus settle event with colonyAct Collects
  // Act: render
  // Assert: highlighted ids equal kind-sim-f, action-settle, Collects affordances, and colony-collects
});

test("should define closed action kind union at compile time and runtime", async () => {
  // Assert: ACTION_KINDS length 10; @ts-expect-error blocks explode; isActionKind guards
});

test("should reject unknown catalog category when init invalid", async () => {
  // Arrange: init with widget category on a sceneObject
  // Act: StreamConsumer.loadJsonlText
  // Assert: rejects unknown catalog category
});

test("should define catalog closed types including categories", async () => {
  // Act: types.test data models suite
  // Assert: CATALOG_CATEGORIES, isCatalogCategory, and FULL_CATALOG counts 6/12/10/40
});

test("should highlight manipulation when showcase fault is mistaken take", async () => {
  // Arrange: full showcase mistaken-take fault
  // Act: stop on fault event
  // Assert: highlighted ids equal kind-sim-f, action-fault, manipulation, and speech-argument
});

test("should reject affordances that the act does not require", async () => {
  // Arrange: mine, strike, fault, or Collects events whose affordances match catalogIds but not research §5/§7
  // Act: parse through StreamConsumer
  // Assert: rejects wrong affordance kit and duplicate affordance names
});

test("should accept research or affordances for claim Demands and breach fault", async () => {
  // Arrange: claim with speech or work tools only; Demands with cargo and force or visible-arming; breach fault with speech only
  // Act: parse through StreamConsumer
  // Assert: accepts research-consistent kits; rejects breach fault that adds visible-arming
});

test("should reject mismatched catalog ids or missing init robot kind", async () => {
  // Arrange: init robot without kind, event robotKind mismatch, or extra catalogIds
  // Act: parse
  // Assert: rejects missing kind, kind mismatch, and catalogIds inconsistency
});

test("should reject unknown catalog id or representation when invalid", async () => {
  // Arrange: init with bogus catalog id or hologram representation; event with unknown catalogIds
  // Act: parse
  // Assert: rejects unknown catalog id or representation
});

test("should reject unknown robot kind affordance or colony act", async () => {
  // Arrange: event with alien robotKind, telepathy affordance, or Wears colony act
  // Act: parse
  // Assert: rejects each unknown closed-union value
});

test("should reject init when scene objects missing or short", async () => {
  // Arrange: init without sceneObjects or with fewer than 68 entries
  // Act: parse
  // Assert: requires full 68-entry catalog on every init
});

test("should reproduce exported clip when same seed and options", async () => {
  // Arrange: showcase seed 7 JSONL and the same seed and options
  // Act: Exporter.exportJsonl then StreamConsumer.loadJsonlText, and Exporter.exportClip
  // Assert: exported JSONL init seed and options match the source; replayed holdings and final outcome match the source run; clip blob is non-empty
});

test("should apply every inventory-matrix fixture through VisualizerState", async () => {
  // Arrange: showcase seeds 7/1/42 (and preempt variants), colony seeds 7/9/47/57/99 fixtures
  // Act: StreamConsumer.loadJsonlText then VisualizerState.apply for every message
  // Assert: no parse or render throw; every object id is drill-* or ore-* and receives a position
});

test("should reject object ids the renderer cannot place", async () => {
  // Arrange: colony or showcase event whose objects id is vein-tool-Ada, hands-Hex, or aim-Ada
  // Act: VisualizerState.apply
  // Assert: inventory join fails; legal drill-* and ore-* ids still render
});

test("should inventory argument outcome and init robot ids on matrix fixtures", async () => {
  // Arrange: run-matrix fixtures
  // Act: collect observed inventory
  // Assert: showcase propose and colony argumentation acts (including Pardons) carry argument; finished showcase and colony streams end with final outcome; crew robotIds on init; colony depositSnapshot names log actor with matching catalogIds; matrix union covers required colony acts and observed deposit-ore-{x}-{y}; parse rejects non-array event deposits
});

test("should_keep_colony_tile_piles_in_sync_with_sequential_post_act_deposits", async () => {
  // Arrange: colony-seed-99 and colony-seed-57 fixtures
  // Act: VisualizerState.apply every message in order
  // Assert: seed-99 deposit-ore-22-0 until Cog gathers 22,0; seed-57 deposit-ore-25-11 on world wears Moe 12 and deposit-ore-24-2 on Bix goes 24,2; seed-99 deposit-ore-7-8 cleared on Pip gathers 7,8
});
```

---

## 7. Unit tests

<!-- See spec 2.1 and 3.3 for the functional requirements and components -->

```typescript
test("should reject unknown action kind at compile time", () => {
  // Type-level: ActionKind is closed; assigning explode fails tsc via @ts-expect-error in types test
});

test("should reject unknown catalog category when init invalid", () => {
  // Arrange: init sceneObjects entry with category widget
  // Act: parse through StreamConsumer or parseInitMessage
  // Assert: rejects unknown catalog category
});

test("should define catalog closed types including categories", () => {
  // Assert: CATALOG_CATEGORIES, isCatalogCategory, and FULL_CATALOG category counts
});

test("should parse init message and expose morphology flags", () => {
  // Arrange: valid InitMessage JSON
  // Act: parse
  // Assert: robot.morphology.hasArms and robot.morphology.hasLegs are booleans
});

test("should reject unknown robot kind, affordance, colony act, or catalog id", () => {
  // Arrange: init or event with a catalog key outside the closed unions
  // Act: parse
  // Assert: StreamConsumer rejects the message
});

test("should reject mismatched catalog ids or missing init robot kind", () => {
  // Arrange: init robot without kind; event robotKind mismatch or extra catalogIds
  // Act: parse through StreamConsumer
  // Assert: rejects missing kind and catalogIds consistency
});

test("should reject affordances that the act does not require", () => {
  // Arrange: event with affordances and catalogIds that disagree with affordance research §5/§7
  // Act: parse through StreamConsumer
  // Assert: rejects mine with locomotion, strike with speech, fault with locomotion only, Collects with locomotion only, duplicate affordances
});

test("should accept research or affordances for claim Demands and breach fault", () => {
  // Arrange: claim speech-only or tools-only; Demands cargo plus force or visible-arming; breach fault speech-only
  // Act: parse through StreamConsumer
  // Assert: accepts each kit; rejects breach fault with visible-arming
});

test("should dispatch init and event when WebSocket or SSE sends JSON lines", async () => {
  // Arrange: local WebSocket server or SSE endpoint with mixed init plus representative event
  // Act: StreamConsumer.connect
  // Assert: onEvent receives init then event
});

test("should reject connect when stream URL invalid or endpoint unreachable", async () => {
  // Act: connect with invalid URL, unsupported protocol, or refused WebSocket/SSE port
  // Assert: connect promise rejects with invalid URL, protocol, or connection failure
});

test("should surface ingest errors on WebSocket and SSE instead of throwing from listeners", async () => {
  // Arrange: event-before-init, malformed JSON after init, explode action, or second init over live transport
  // Act: connect with onStreamError registered
  // Assert: same error messages as loadJsonlText; no uncaught listener exceptions
});

test("should decode WebSocket Blob payloads as UTF-8 JSON text", async () => {
  // Act: decodeWebSocketPayload on Blob holding JSON text
  // Assert: text equals UTF-8 JSON string
});

test("should_match_recorded_representative_jsonl_when_same_messages_arrive_live", async () => {
  // Arrange: showcase-representative.jsonl via loadJsonlText
  // Act: replay non-empty lines over WebSocket
  // Assert: onEvent sequence deep-equals recorded messages
});

test("should surface live ingest error via getIngestError when onStreamError omitted", async () => {
  // Act: connect and ingest invalid live payload without onStreamError
  // Assert: getIngestError returns the same error as loadJsonlText would throw
});

test("should dispatch init then event when WebSocket sends blob init and text event", async () => {
  // Arrange: binary init frame then text event frame on one WebSocket
  // Act: StreamConsumer.connect with ordered ingest queue
  // Assert: onEvent receives init then event (mixed-frame ordering)
});

test("should dispatch init and event when WebSocket sends blob payloads", async () => {
  // Arrange: both frames binary UTF-8 on WebSocket with binaryType blob
  // Act: connect
  // Assert: onEvent receives init then event
});

test("should ignore later WebSocket frames after ingest error or disconnect", async () => {
  // Arrange: init then malformed JSON then a valid event on one socket
  // Act: connect with onStreamError
  // Assert: one ingest error; only init dispatched
});
```

### PlaybackController unit tests

<!-- See spec 6 targeted unit tests for playback state transitions, FR-4, and spec 5 pause/step -->

```typescript
test("should advance step when step forward", () => {
  // Arrange: representative JSONL
  // Act: step(1)
  // Assert: position moves from init to the first event and clamps at the last message
});

test("should hold position when paused", () => {
  // Arrange: play then pause with fake timers
  // Act: advance time
  // Assert: position stays unchanged
});

test("should change speed when set speed called", () => {
  // Arrange: fake timers
  // Act: setSpeed(2) versus speed 1 over the same elapsed time
  // Assert: speed 2 advances farther
});

test("should reject non positive speed when invalid", () => {
  // Act: setSpeed(0), negative, NaN, or Infinity
  // Assert: throws; speed factor stays 1
});

test("should step backward when delta negative", () => {
  // Act: step(-1) through representative JSONL
  // Assert: walks back and clamps at init
});

test("should reject invalid step delta when nan or fractional", () => {
  // Act: step(NaN) or step(1.5)
  // Assert: throws; position and messageAt stay unchanged
});

test("should store compare events when compare called", () => {
  // Act: compare with preempt-first representative events
  // Assert: getCompareTarget returns that event array
});

test("should compare preempt first against default when compare called", () => {
  // Arrange: default representative ends on settle with F2 17; preempt-first ends on mine with F2/F3 19.5
  // Act: compare
  // Assert: stored compare events match the preempt-first last holdings
});

test("should pause when play reaches last message", () => {
  // Act: play at high speed through representative JSONL
  // Assert: position is the last settle and isPlaying is false
});

test("should not start playing when already at last message", () => {
  // Arrange: position already on the last message
  // Act: play
  // Assert: isPlaying stays false
});

test("should pause as soon as play first reaches last message", () => {
  // Act: play from the penultimate index
  // Assert: isPlaying is false on the tick that lands on the last message
});

test("should pause when step while playing lands on last message", () => {
  // Act: step to the last index while playing
  // Assert: isPlaying is false immediately
});
```

### Exporter unit tests

<!-- See spec FR-6, spec 5 exported clip, and spec 6 -->

```typescript
test("should export jsonl when showcase stream loaded", () => {
  // Arrange: showcase seed 7 messages
  // Act: Exporter.exportJsonl
  // Assert: output starts with init, keeps seed and options, and StreamConsumer reloads the same message sequence
});

test("should export video or gif when short dispute sequence", async () => {
  // Arrange: a short showcase dispute slice
  // Act: Exporter.exportClip
  // Assert: blob type is video or gif and the blob is non-empty
});

test("should reject export when stream missing init", () => {
  // Arrange: event-only messages
  // Act: exportJsonl or exportClip
  // Assert: throws because FR-9 requires init first
});

test("should fail round trip when exported jsonl differs from source", () => {
  // Arrange: exported JSONL whose last holdings or seed were altered
  // Act: compare source and exported sequences
  // Assert: round-trip check fails
});
```

### Inventory checks

<!-- See spec FR-11, NFR-7, and asteroid-ethics-visualizer-inventory.md -->

```typescript
test("should fail inventory join when emitted object id cannot be rendered", () => {
  // Arrange: observed inventory containing vein-tool-Ada or hands-Hex
  // Act: join emitter ids to SceneRenderer.positionForObject
  // Assert: join reports the unplaceable id
});
```

```rust
#[test]
fn inventory_object_ids_are_drill_or_ore() {
    // Arrange: synthesize or load the full inventory run matrix (showcase 7/1/42, colony 7/9/47/57/99)
    // Act: collect every event objects[].id
    // Assert: each id matches drill-* or ore-* for an init robot
}

#[test]
fn inventory_colony_uses_tiles_and_crew_actors() {
    // Arrange: colony seed 7 stream and plain log
    // Act: collect Uses tiles, deposit ids, and event robotIds
    // Assert: every Uses tile is a vein-* or plot-* deposit; every plain-log crew actor appears; union includes required colony acts and observed deposit-ore-{x}-{y}; seed 99 init pile; world/non-crew/tick deposit snapshots; cargo sequential pile checks; parse rejects non-array deposits
}

#[test]
fn inventory_seed42_preempt_first_final_outcome() {
    // Arrange: synthesized seed 42 --preempt first stream
    // Act: read last event holdings and outcome
    // Assert: F1 17.5 / F4 19.5 and final outcome present
}
```

---

## 8. Acceptance verification

<!-- Maps each spec acceptance criterion (spec 5) to the static check, lint rule, and/or test(s) that cover it -->

| Spec criterion | Covered by |
|----------------|-----------|
| Showcase latency < 200 ms, all robots and events visible | Integration test + manual demo step 1 |
| Argument reason understandable from visual + overlay | Manual demo step 2 + OverlayRenderer unit + integration argument and speech tests |
| Strict type checking and linting (NFR-6) | `npm run typecheck` and `npm run lint` |
| Educational rule-name annotations toggleable (FR-5) | `should_hide_rule_names_when_rule_annotations_toggled_off` and `should_hide_verdict_rule_names_when_annotation_toggle_off` in `tests/scene-renderer.test.ts` |
| Speech bubbles from event text | `VisualizerState` integration `should_set_speech_from_event_text_and_clear_on_init` |
| Pause, step, side-by-side comparison | PlaybackController unit tests in §7 + `should_support_side_by_side_when_two_streams_compared` |
| Exported clip reproducible from seed | `should_reproduce_exported_clip_when_same_seed_and_options`, `should_export_jsonl_when_showcase_stream_loaded`, `should_export_video_or_gif_when_short_dispute_sequence`, `should_reject_export_when_stream_missing_init`, `should_fail_round_trip_when_exported_jsonl_differs_from_source` |
| All representable elements shown (land, morphology, objects, robot status and holdings) | SceneRenderer integration (`should_render_all_robots_and_deposits_when_showcase_jsonl_loaded`, `should_keep_showcase_statuses_armed_owes_ore_and_holds_loot`) + unit status tests |
| Each robot kind, affordance type, action kind, and colony unit act has its own manipulator, icon, or movement representation | Catalog fixture + SceneRenderer integration + closed-union types |
| Identical sequences live vs recorded | `tests/stream-consumer.test.ts` `should_match_recorded_representative_jsonl_when_same_messages_arrive_live` plus integration WebSocket replay sketch in §6 |
| Live WebSocket/SSE connect and parse errors | `tests/stream-consumer.test.ts` live transport suite (`connect` dispatch, `onStreamError` for event-first/malformed/explode/second-init, `getIngestError` when no handler, invalid URL and refused WebSocket/SSE ports) |
| Ordered WebSocket ingest (mixed blob/text frames) | `should_dispatch_init_then_event_when_websocket_sends_blob_init_and_text_event`, `should_dispatch_init_and_event_when_websocket_sends_blob_payloads`, `should_ignore_later_websocket_frames_after_ingest_error` |
| Contract inventory join passes for the run matrix (FR-11, NFR-7) | `npm run inventory` review harness; `tests/inventory.test.ts`; `cargo test --test visualizer_stream` inventory checks |

### Verification commands

Run these after the matching implementation work, and again at acceptance:

- `npm run typecheck`
- `npm run lint`
- `npm test`
- `npm run inventory`
- `cargo test --test visualizer_stream`

### Manual demo steps

1. Start `ae sim --showcase --seed 7` with a local WebSocket or SSE listener, open the visualizer, and confirm each event appears in under 200 ms with all four robots, deposits, and key events visible (NFR-1, spec 5, spec 6).
2. Pause on a showcase dispute and confirm the overlay names which argument prevailed and why, with rule-name annotations toggleable (FR-3, FR-5, spec 5, spec 6).
3. Pause, step forward and backward through the 8-shift showcase, and compare the default run against `--preempt first` side-by-side (FR-4, spec 5).
4. Export a short dispute clip or JSONL log and replay it from the original seed and options (FR-6, spec 5).
