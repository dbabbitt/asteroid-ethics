# asteroid-ethics-visualizer — implementation plan

Companion to [asteroid-ethics-visualizer-spec.md](asteroid-ethics-visualizer-spec.md) and [asteroid-ethics-visualizer-affordances.md](asteroid-ethics-visualizer-affordances.md) · JIRA: [DOC-VIS](https://keeper.atlassian.net/browse/DOC-VIS)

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
npm test            # vitest
npm run dev         # local server that proxies or hosts the visualizer
```

---

## 2. Data model definitions

<!-- See spec 3.2 for the data model contract. Catalog ids and counts are in asteroid-ethics-visualizer-affordances.md §10. -->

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
  readonly id: string;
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
}

interface SceneRenderer {
  renderWorld(world: World, deposits: readonly Deposit[]): void;
  renderRobots(robots: readonly Robot[]): void;
  renderObjects(objects: readonly ObjectUse[], positions: ReadonlyMap<string, Point>): void;
  renderCatalog(objects: readonly CatalogObject[], highlightedIds: readonly string[]): void;
}

interface PlaybackController {
  play(): void;
  pause(): void;
  step(delta: number): void;
  setSpeed(factor: number): void;
  compare(other: EventMessage[]): void;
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
- `src/stream.ts` exports `StreamConsumer`
- `src/renderer.ts` exports `SceneRenderer`, `OverlayRenderer`
- `src/playback.ts` exports `PlaybackController`
- `src/exporter.ts` exports `Exporter`

---

## 6. Integration tests

<!-- See spec 5 for the acceptance criteria being verified -->

```typescript
test("should render all robots and deposits when showcase JSONL is loaded", async () => {
  // Arrange: load recorded showcase JSONL
  // Act: feed to StreamConsumer + VisualizerState
  // Assert: five robots, four deposits, F1 morphology and position, final used ore-F4, full restitution argument, nested rules held outcome on argument overlay
});

test("should show argument overlay when argument present", async () => {
  // Arrange: representative claim event
  // Act: render through VisualizerState
  // Assert: proposal, selfApplication, rule names, prevailed party, and intermediate verdict on overlay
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
  // Act: render
  // Assert: every catalog id from the affordance research is present with representation manipulator, icon, or movement
});
```

---

## 7. Unit tests

<!-- See spec 2.1 and 3.3 for the functional requirements and components -->

```typescript
test("should reject unknown action kind at compile time", () => {
  // Type-level: ActionKind is closed; assigning "invalid" fails tsc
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
```

---

## 8. Acceptance verification

<!-- Maps each spec acceptance criterion (spec 5) to the static check, lint rule, and/or test(s) that cover it -->

| Spec criterion | Covered by |
|----------------|-----------|
| Showcase latency < 200 ms, all robots and events visible | Integration test + manual timing |
| Argument reason understandable from visual + overlay | Manual demo + OverlayRenderer unit |
| Pause, step, side-by-side comparison | PlaybackController unit + integration |
| Exported clip reproducible from seed | Exporter integration + JSONL round-trip |
| All representable elements shown (land, morphology, objects) | SceneRenderer integration + type invariants |
| Each robot kind, affordance type, action kind, and colony unit act has its own manipulator, icon, or movement representation | Catalog fixture + SceneRenderer integration + closed-union types |
| Identical sequences live vs recorded | StreamConsumer unit + integration |
