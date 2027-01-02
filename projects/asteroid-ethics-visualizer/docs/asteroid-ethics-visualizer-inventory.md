# asteroid-ethics-visualizer — event and render inventory

Companion to [asteroid-ethics-visualizer-spec.md](asteroid-ethics-visualizer-spec.md), [asteroid-ethics-visualizer-plan.md](asteroid-ethics-visualizer-plan.md), [asteroid-ethics-visualizer-affordances.md](asteroid-ethics-visualizer-affordances.md), and [asteroid-ethics-visualizer-tasks.md](asteroid-ethics-visualizer-tasks.md).

This note records how to discover every event the `ae` binary emits, every id the scene can render, and every join between those two contracts. Sampling a few seeds through StreamConsumer is not enough: parse accepts any object-id string, while `SceneRenderer.positionForObject` places only `drill-*` and `ore-*` ids. A stream can parse and still fail to render.

## 1. Method

Build four inventories, then join them. The join is the review.

| Inventory | Source of truth | What it lists |
|-----------|-----------------|---------------|
| Spec | spec, plan, affordance research | Required init and event fields, closed enums, FR-3 overlays, FR-7 objects, FR-10 catalog highlights, object-id and deposit-id conventions |
| Emitter | `rust/src/showcase_stream.rs`, `rust/src/colony_play.rs`, `rust/src/stream.rs`, `rust/src/sim.rs` | Every JSON key written, every `format!` id pattern, every action and colony-act mapping, every path that omits `argument` or `outcome` |
| Consumer | `src/types.ts`, `src/stream.ts`, `src/catalog.ts`, `src/renderer.ts`, `src/visualizer.ts` | What parse accepts, what `validateEventCatalog` checks, which ids `positionForObject` can place, which overlay fields `VisualizerState.apply` reads |
| Observed | live runs and fixtures | Distinct values that actually appear for `action`, `colonyAct`, `robotIds`, `objects[].id`, deposit ids, catalog ids, statuses, argument presence, and outcome presence |

A join mismatch is a defect:

- An emitter id the renderer cannot place.
- A spec field the emitter omits.
- An observed value outside a closed catalog.
- A catalog act that never appears in the run matrix.

## 2. Closed catalogs already in the visualizer

These sets are closed in `src/catalog.ts` and enforced by parse plus `validateEventCatalog`:

| Catalog | Count | Ids |
|---------|------:|-----|
| Robot kinds | 6 | `kind-sim-f`, `kind-sim-d`, `kind-sim-drone`, `kind-colony-robot`, `kind-colony-drone`, `kind-colony-good` |
| Affordance types | 12 | `affordance-*` for the 12 affordance kinds |
| Action kinds | 10 | `action-mine` through `action-move` |
| Colony unit acts | 40 | `colony-goes` through `colony-quits` |
| Catalog representations | 68 | the four groups above |

World acts `Wears`, `Revives`, and `Lands` stay outside the 40 unit acts.

## 3. Open ids that parse does not close

`parseObjectUse` and `parseDeposit` accept any string id. The renderer and the scene still have placement rules.

### 3.1 Brandished and used objects

`SceneRenderer.robotIdForObject` matches `^(?:drill|ore)-(.+)$` and looks up that robot in the event `positions` map. Any other object id throws `missing position for object …`.

Legal object ids:

| Pattern | Kind | Used by |
|---------|------|---------|
| `drill-{robotId}` | `brandished` or `used` | showcase brandish, mine, strike, take; colony `Aims`, `Uses`, `Demands`, `Strikes` |
| `ore-{robotId}` | `used` | showcase take, restitution, mistaken take; colony `Takes` from a named victim |

`robotId` must be an init robot id: showcase `F1`–`F4` and `D`, or a colony crew name such as `Ada`.

Illegal examples that parse today and fail render: `vein-tool-Ada`, `hands-Hex`, `aim-Ada`.

### 3.2 Deposits

Deposit ids are scene ids, distinct from brandished/used objects. Showcase deposits are `deposit-ore-1` through `deposit-ore-4`. Colony deposits are:

| Pattern | Meaning |
|---------|---------|
| `vein-{x}-{y}` | ore vein tile |
| `plot-{x}-{y}` | crop plot tile |
| `deposit-ore-{x}-{y}` | unowned goods pile on a colony map tile (at init on seed **99**, or after a later act drops ore/cells; distinct from showcase `deposit-ore-1` … `deposit-ore-4`) |
| `homestead-ore-{name}` | crew starting ore holding |

A colony `Uses` tile named in event text must appear as `vein-{x}-{y}` or `plot-{x}-{y}` on init.

### 3.3 Robots, positions, statuses, holdings

Crew colony events: every `robotIds` entry must be an init robot id. Keys in `positions`, `statuses`, and `holdings` stay init crew only. Deposit snapshots (`depositSnapshot: true`) may name the log actor (including settlers, guards, or drones not on init) while still refreshing init-crew maps.

## 4. Emitter inventory

Walk the Rust emitters and record every written field and id pattern.

Showcase synthesis (`showcase_stream.rs`):

- Init is copied from a showcase fixture, then `seed` and `options` are patched.
- Events carry `action`, `robotIds`, `objects`, `forceLevel`, `text`, `holdings`, `positions`, `statuses`, `robotKind`, `affordances`, `catalogIds`, and optional `argument` / `outcome`.
- Object ids are `drill-{who}` and `ore-{victim}`.
- Mining objects list `drill-{id}` for miners named as working; destroyed robots stay off that list.
- `propose` events carry `argument`. Cut-ties outcomes name the actual partner. Turned-down outcomes name the robot who declined.
- A stream that ends on quiet-shift mining carries the final verdict `outcome` on the last event: one-line `summary` (no embedded newlines) and `ruleNames` from the sim (`restitution` / `K7` / `W8` when the rules held; `preempt first` and `K7` when `--preempt first` fails).

Colony emission (`colony_play.rs`):

- Init world is 192×56. Deposits describe the **starting** world only: veins, plots, homestead holdings, and any `deposit-ore-{x}-{y}` tile piles already on the map at turn 0 (seed **99** in the matrix includes a starting floor pile).
- One event is emitted per crew `Did` act. Actors are crew names on init.
- Crew events carry `colonyAct`, `positions`, `statuses`, `holdings`, `outcome`, and a required full `deposits` snapshot taken **after that act** (not end-of-turn).
- When tile piles change on `world wears …`, a non-crew unit act, or tick, emit `depositSnapshot: true` with log `text`, the log actor in `robotIds`, matching `robotKind` / `action` / `affordances` / `catalogIds`, optional `colonyAct` when the log maps to a unit act (e.g. `Gathers`, `Strikes`), and refreshed `deposits` plus init-crew `positions` / `statuses` / `holdings`.
- Argumentation acts (`Speaks`, `Asks`, `Accuses`, `Cuts`, `Wills`, `Joins`, `Quits`, `Hires`, `Adopts`, `Pardons`) carry `argument`.
- Objects use `drill-{actor}` or `ore-{victim}`; `Takes` uses `ore-{victim}` only when the victim is on init crew, otherwise `drill-{actor}`.
- The last event of a finished colony run carries `outcome.kind` `final`.

Recorded seed-7 showcase streams replay fixtures. `patch_recorded_showcase_proposes` fills missing `propose` arguments on those recordings.

## 5. Consumer inventory

| Layer | Accepts | Rejects or throws |
|-------|---------|-------------------|
| `parseInitMessage` | 68 catalog entries, robot `kind`, land, deposits, robots | missing catalog, unknown catalog id or representation |
| `parseEventMessage` | closed action, robot kind, affordance, colony act; any object-id string; optional `deposits` array | unknown closed-union values; missing `positions` or `statuses`; `deposits` present but not an array |
| `validateEventCatalog` | acting robot on init, research affordances, matching `catalogIds`; deposit snapshots allow off-init actors when `depositSnapshot` | kind mismatch on crew events; catalog mismatch |
| `SceneRenderer.renderObjects` | `drill-*` and `ore-*` whose robot is in `positions` | any other object id |
| `VisualizerState.apply` | a parsed init or event that `renderObjects` can place | renderer throw |
| Overlay | `argument` and/or `outcome` | speech still shows `text` when both are absent |

Parse success is not render success. The inventory must apply every message through StreamConsumer and VisualizerState.

## 6. Run matrix

Collect the observed inventory from this fixed set, then apply every message:

| Run | Why it belongs |
|-----|----------------|
| `ae sim --showcase --seed 7` | recorded default ledger (F1 18.5 / F2 17 / …); init `options` `--showcase --seed 7` |
| `--seed 7 --preempt first` | preempt recording (F2/F3 19.5); init `options` `--showcase --seed 7 --preempt first` |
| `--seed 1` | synthesized or recorded seed-1 stream, last F2 restitution |
| `--seed 42` | synthesized default stream, last F3 restitution |
| `--seed 42 --preempt first` | quiet-shift mining, destroyed miners, final outcome |
| `ae colony --seed 7` / `--seed 9` | default 150-turn crews; last event `outcome.kind` `final` |
| `ae colony --seed 47 --turns 200` | `Leaves`, `Harms`, `Sends`, `Abandons`, … |
| `ae colony --seed 57 --turns 200` | `Aims`, `StandsDown`, `Refuses`, `Hands`, … |
| `ae colony --seed 99` | init includes `deposit-ore-{x}-{y}` from a starting tile pile |

For each showcase run, compare stream beats and holdings to `ae sim --plain`. For each colony run, compare `Did` actors to `ae colony --plain`.

Live delivery and recorded JSONL for the same seed and options must match on init `seed` and `options`, and on the union of distinct ids and field presence.

## 7. Coverage matrix

Rows are the closed sets and id classes:

- 10 action kinds
- 40 colony acts
- 6 robot kinds
- object-id classes `drill-*` and `ore-*`
- deposit-id classes `deposit-ore-*`, `vein-*`, `plot-*`, `homestead-ore-*`

Columns:

| Column | Meaning |
|--------|---------|
| emitted | the emitter inventory writes this value or class |
| parsed | StreamConsumer accepts it |
| rendered | VisualizerState applies it without throw, and objects receive positions |
| asserted | a Vitest or cargo check names it |

An empty cell is a missing emit, a missing test, or an act the current seeds never produce. The harness fails when the **colony-run union** still lacks any of `Leaves`, `Aims`, `StandsDown`, `Refuses`, `Hands`, `Abandons`, `Harms`, `Sends`, or any observed colony `deposit-ore-{x}-{y}` id from init or any event `deposits` snapshot (showcase `deposit-ore-1` … `deposit-ore-4` do not count).

## 8. Review harness

The review harness builds the four inventories, runs the matrix, applies every event, and prints the join. A review round uses that printout instead of a hand-picked probe.

The harness reports:

- every distinct object id, deposit id, robot id, action, colony act, and catalog id
- every object id the renderer cannot place
- every showcase `propose` or colony argumentation act without `argument`
- every showcase or finished colony stream whose last event lacks a final `outcome`
- every showcase holding mismatch against `--plain`
- every colony actor present in `--plain` and absent from the stream
- live versus recorded init `seed` / `options` mismatches and observed-inventory mismatches
- coverage-matrix holes for required colony acts and observed colony `deposit-ore-{x}-{y}` ids from init or event snapshots (not showcase `deposit-ore-1` … `deposit-ore-4`)

## 9. Automated checks

The same join belongs in the test suites so a later emit cannot reopen a closed contract.

Vitest (`projects/asteroid-ethics-visualizer`):

- Load each fixture in the run matrix through StreamConsumer and VisualizerState.
- Assert every object id matches `drill-*` or `ore-*` and that `renderObjects` places it.
- Assert crew event `robotIds` are on init; every colony `depositSnapshot` names the log actor (never Ada unless the log says Ada), and `catalogIds` match `expectedCatalogIds`.
- Assert synthesized and recorded showcase `propose` events carry `argument`.
- Assert colony argumentation acts (including `Pardons`) carry `argument`.
- Assert the last event of a finished showcase or colony stream carries a final `outcome`.
- Fail when the colony-run matrix union omits required colony acts or any observed colony `deposit-ore-{x}-{y}` (init or mid-run event snapshot; seed **99** init pile and seed **57**/**99** later piles).
- Fail when sequential `VisualizerState.apply` keeps a tile pile past the gather act or drops it before the act that clears the tile (seed **99** `Cog gathers 22,0`, seed **57** `Bix goes 24,2`, seed **57** `world wears Moe 12`, seed **99** `Pip gathers 7,8`).
- Fail `parseEventMessage` when `deposits` is present but not an array.
- Every colony stream event carries a full `deposits` snapshot; `depositSnapshot` events refresh deposits on world, tick, or non-crew acts with correct catalog highlighting.

Cargo (`rust/tests/visualizer_stream.rs`):

- Synthesize or load the same run-matrix streams from the Rust emitters.
- Assert object ids are only `drill-*` or `ore-*`.
- Assert colony init deposits include every `Uses` tile.
- Assert colony streams name every crew actor that the run log records, end with a final `outcome`, seed **99** init includes `deposit-ore-{x}-{y}`, every colony event includes `deposits`, deposit snapshots name the log actor with matching `catalogIds` (anchors: `world wears Moe 12`, `Pip gathers 7,8`, `Moe strikes Lux and wounds`), and tile piles appear on the matching act (not a later crew act).
- Assert seed-42 preempt-first final holdings and final `outcome`.

`npm test` and `cargo test --test visualizer_stream` fail on a join mismatch.

## 10. Defects this inventory is built to catch

The join finds these without waiting for a live surprise:

- object ids such as `vein-tool-Ada` that parse and then fail `positionForObject`
- `robotIds: ["world"]`
- colony events missing `positions` or `statuses`
- synthesized `propose` events missing `argument`
- last mining events missing final `outcome`
- tests that load colony JSONL through StreamConsumer and never call `VisualizerState.apply`
- mining objects that still name a destroyed robot’s drill

## 11. References

- [asteroid-ethics-visualizer-spec.md](asteroid-ethics-visualizer-spec.md) — FR-1, FR-3, FR-7, FR-9, FR-10, FR-11, NFR-7
- [asteroid-ethics-visualizer-plan.md](asteroid-ethics-visualizer-plan.md) — data model, inventory harness, Vitest and cargo checks
- [asteroid-ethics-visualizer-affordances.md](asteroid-ethics-visualizer-affordances.md) — 68 catalog ids
- `projects/asteroid-ethics-visualizer/src/types.ts` — parse rules
- `projects/asteroid-ethics-visualizer/src/renderer.ts` — `robotIdForObject`, `positionForObject`
- `rust/src/showcase_stream.rs` — showcase emit
- `rust/src/colony_play.rs` — colony emit
- `rust/tests/visualizer_stream.rs` — Rust stream tests
