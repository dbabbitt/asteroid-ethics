# asteroid-ethics-visualizer — implementation plan

Companion to [asteroid-ethics-visualizer-spec.md](asteroid-ethics-visualizer-spec.md) · JIRA: [DOC-VIS](https://keeper.atlassian.net/browse/DOC-VIS)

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

<!-- See spec 3.2 for the data model contract -->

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

interface RobotMorphology {
  readonly hasArms: boolean;
  readonly hasLegs: boolean;
}

interface ObjectUse {
  readonly id: string;
  readonly kind: "brandished" | "used";
}

interface Point {
  readonly x: number;
  readonly y: number;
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
}

interface EventMessage {
  readonly type: "event";
  readonly step: number;
  readonly action: ActionKind;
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
    C --> D[Render scene, deposits, robots with morphology]
    D --> E[Receive EventMessage]
    E --> F[Update positions, show brandished/used objects,<br/>render argument overlay]
    F --> G{Playback control?}
    G -->|play/step| E
    G -->|pause| H[Hold]
    G -->|export| I[Write JSONL or capture frames]
    I --> J[Complete]
```

---

## 5. Module exports

<!-- Lists what each module exposes for import by other components -->

- `src/types.ts` exports `ActionKind`, `InitMessage`, `EventMessage`, `Robot`, `ObjectUse`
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
  // Act: feed to StreamConsumer + SceneRenderer
  // Assert: four robots, deposits, and at least one object visible
});

test("should show brandished object when event kind is brandished", async () => {
  // Arrange: event with ObjectUse kind brandished
  // Act: render
  // Assert: object appears in brandished pose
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
| Identical sequences live vs recorded | StreamConsumer unit + integration |
