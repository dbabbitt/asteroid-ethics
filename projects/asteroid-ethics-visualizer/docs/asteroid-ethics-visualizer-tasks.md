---
jira: DOC-VIS
status: In Progress
priority: Medium
---

# asteroid-ethics-visualizer — tasks

> Convention: completed items use ✅

---

## Docs & Branch Setup

- ✅ Create feature branch `feat/DOC-VIS-asteroid-ethics-visualizer` off main
- ✅ Create `projects/asteroid-ethics-visualizer/docs/asteroid-ethics-visualizer-spec.md`
- ✅ Create `projects/asteroid-ethics-visualizer/docs/asteroid-ethics-visualizer-plan.md`
- ✅ Create `projects/asteroid-ethics-visualizer/docs/asteroid-ethics-visualizer-tasks.md`
- ✅ Commit: Stage all (`git add -A`) and explain in the commit that it's for docs and branch setup
- ✅ Publish the branch to remote

### Affordance research

- ✅ Write `projects/asteroid-ethics-visualizer/docs/asteroid-ethics-visualizer-affordances.md` with the robot-kind, affordance, action-kind, and colony unit-act research
  - Catalog 6 robot kinds, 12 affordance types, 10 visualizer action kinds, and 40 colony unit acts; world acts `Wears`, `Revives`, and `Lands` stay outside the unit-act list
  - Give each catalog entry a stable id (`kind-*`, `affordance-*`, `action-*`, `colony-*`) so the visualizer can show 68 distinct representations
- ✅ Update the spec so FR-7, FR-9, and FR-10 require each robot kind, affordance type, action kind, and colony unit act as its own representation
  - Init carries `sceneObjects`; events carry `robotKind`, optional `colonyAct`, `affordances`, and highlighted `catalogIds`
- ✅ Update the plan data model, SceneRenderer, execution flow, and tests for the 68 catalog representations
  - Add closed unions `RobotKind`, `AffordanceKind`, and `ColonyAct`, plus `CatalogObject` on init and `renderCatalog` on SceneRenderer
- ✅ Allow each catalog entry to be shown as a manipulator pose, other iconography, or a movement sequence
  - Research §10 assigns `manipulator`, `icon`, or `movement`; movement sequences cover `Goes`, `move`, `Lands`, and other acts that play out as motion
  - Spec FR-10 and plan `CatalogRepresentation` use that closed union; `position` is optional when the representation plays on the acting robot

---

## Testing (plan 6, 7)

### Fixtures and setup (plan 7)

- ✅ Create fixture JSONL files for a showcase run (init message + representative events including land, morphology, brandished and used objects)
  - Store fixtures in `projects/asteroid-ethics-visualizer/fixtures/`: `showcase.jsonl` for the full run and `showcase-representative.jsonl` for a short unit-test slice
  - Record `ae sim --showcase --seed 7` (4 miners F1–F4 plus rogue D, 8 shifts) so later tests can replay a real showcase
  - Use the plan's camelCase schema (`schemaVersion`, `robotIds`, `forceLevel`) and start every file with an `init` message
  - Put land polygons on `world.land`, ore deposits with positions, and nest morphology as `hasArms` / `hasLegs` booleans on each robot
  - Map showcase log lines onto the closed `ActionKind` union; show charged or twitched drills as `brandished` and taking or mining as `used`
  - Carry `holdings`, `positions`, and `text` on events so FR-1 holdings and 2D movement can be asserted before the renderer exists
  - Keep ore totals aligned with the seed 7 run, ending at F1 18.5, F2 17, F3 15, F4 20, D 9
- ✅ Create fixture for a side-by-side `--vs` comparison pair
  - Pair default showcase (`showcase.jsonl`) with `showcase-vs-preempt-first.jsonl` for `ae sim --showcase --seed 7 --vs "--preempt first"` (spec acceptance: default rules beside `--preempt first`)
  - Add `vs-showcase-preempt-first.json` manifest with left/right labels, options strings, paths, and representative slice paths for PlaybackController tests
  - Add `showcase-vs-preempt-first-representative.jsonl`: shift-1 strike-first chaos plus final failed verdict for integration tests without loading both full runs
  - Keep shift 0 identical on both sides (landing + first-possession claims) so step sync matches the engine before the rules diverge in shift 1
  - End the preempt-first run at F2 19.5 and F3 19.5 with F1, F4, and D still at 4 ore holdings, matching the seed-7 `--preempt first` showcase ledger
- ✅ Review round 1: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked all five fixture files against the plan schema, spec FR-1/FR-7/FR-9, seed-7 default and `--preempt first` ledgers, vs-manifest paths, and shift-0 sync. Full runs parse, start with `init`, keep closed action kinds, and match the recorded ore totals.
  - Found: `showcase-representative.jsonl` mining lists only `drill-F1` as used while four miners mine; representative slices teleport robots without `move` events; events never update robot `status` after armed/stopped/destroyed/aggressor; the vs representative slice omits `D` cutting ties with F3, F3 striking F4, and F4 striking F1; the plan unit test reads `robot.hasArms` while fixtures nest `morphology`; no malformed, mixed-morphology, or invalid-action fixtures exist for later rejection tests.
- ✅ Fix `showcase-representative.jsonl` so the mining event marks every mining robot's drill as `used`
  - List `drill-F1` through `drill-F4` as `kind: "used"` on the step-3 mining event whenever all four miners are in `robotIds`
- ✅ Fix representative JSONL slices so robot positions change only on `move` events
  - Emit five step-0 `move` events (F1–F4, D) in `showcase-representative.jsonl` and `showcase-vs-preempt-first-representative.jsonl` before any event that reuses surface `positions`
- ✅ Add per-event robot `status` snapshots so armed, stopped, destroyed, and aggressor states are representable
  - Add a `statuses` map on every event in generated JSONL via `scripts/gen_fixtures.py` `stamp_statuses()`, keyed like `holdings` and `positions`
- ✅ Complete `showcase-vs-preempt-first-representative.jsonl` with the missing shift-1 cut-ties and strike events from the seed-7 `--preempt first` run
  - Insert D cuts ties with F3, F3 strikes F4, and F4 strikes F1 between the existing F1→D and F2→F4 strikes so the slice matches the seed-7 shift-1 order from `ae sim --showcase --seed 7 --preempt first --plain`
- ✅ Align the plan unit-test morphology assertion with nested `robot.morphology.hasArms` and `hasLegs`
  - Update the plan §7 parse example to assert on `robot.morphology`, matching fixture `init` robots rather than flat flags on `Robot`
- ✅ Add a malformed JSONL fixture for graceful-failure tests
  - Store `fixtures/malformed.jsonl` with a valid `init`, one valid event, then a truncated third line so parsers fail on line 3
- ✅ Add a mixed-morphology init fixture with at least one `hasArms` or `hasLegs` flag false
  - Store `fixtures/mixed-morphology-init.jsonl` with F3 `hasLegs: false` and D `hasArms: false` so SceneRenderer tests can assert limb flags before implementation
- ✅ Add an invalid-action JSONL fixture for StreamConsumer rejection tests
  - Store `fixtures/invalid-action.jsonl` with `action: "explode"` outside the closed `ActionKind` union
- ✅ Write test_should_resolve_both_streams_when_vs_manifest_loaded
  - Vitest in `tests/fixtures-vs.test.ts` loads `vs-showcase-preempt-first.json` and asserts both full runs and representative paths parse and expose expected `options`
- ✅ Write test_should_match_shift_0_events_when_vs_pair_compared
  - Same file compares step-0 event signatures (action, `robotIds`, `text`, `positions`) on left and right full runs from the manifest
- ✅ Review round 2: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-1 corrections against the fixture files, plan morphology assertion, vs manifest, seed-7 default and `--preempt first --plain` logs, and `npm test`. Representative mining lists `drill-F1` through `drill-F4`; positions change only on `move`; every event carries `statuses`; the vs representative slice includes D cutting ties with F3, F3 striking F4, and F4 striking F1; destroyed and aggressor statuses match the preempt-first run; malformed, mixed-morphology, and invalid-action fixtures exist; vs tests pass 4/4; ore totals still end at F1 18.5, F2 17, F3 15, F4 20, D 9 and at F2/F3 19.5 on the preempt-first side.
  - Found: default-showcase status snapshots still diverge from `ae sim --showcase --seed 7 --plain`. After F2 twitches, the sim shows F2 armed, but fixtures keep F2 mining. After D refuses to stand down, the sim shows D idle, but fixtures keep D armed. After F1's mistaken take, the sim shows F1 owes ore. After D takes ore, the sim shows D holds loot, while fixtures keep D armed or aggressor. After the shift-6 pardon, the sim shows D idle and then holds loot; fixtures keep D aggressor through the final restitution, even though the sim never displays D as aggressor in this run. `showcase-representative.jsonl` ends with D stopped, while that slice's final holdings match the default run, which ends with D holds loot. Shift-2 mining text says `D idle` while the same event's statuses say D armed. The plan `EventMessage` still omits `holdings`, `positions`, `statuses`, and `text`, and `Robot`, `World`, and `Deposit` are referenced but not defined. Current tests do not assert status transitions, full-run position stability, or the rejection and mixed-morphology fixtures.
- ✅ Align showcase JSONL status snapshots with the seed-7 `--plain` run, including F2 armed after a drill twitch, D idle after refusing to stand down, F1 owes ore after the mistaken take, D holds loot after taking ore, D idle after pardon, and D holds loot after the final restitution
  - Rework `stamp_statuses()` to mirror `ae sim` status glyphs (`armed`, `owes ore`, `holds loot`, `stopped`, etc.) from `rust/src/sim.rs`, including drill-twitch → F2 armed, stand-down fault round clears armed display, refuse → D idle, mistaken take → F1 owes ore, D take → holds loot, crew stop → D stopped, and no aggressor label for D on the default seed-7 run
- ✅ Align `showcase-representative.jsonl` statuses with the same seed-7 run, including F2 armed after the twitch, D holds loot after the take, and D holds loot on the final restitution
  - Clear `stopped` on final restitution so the slice ends with D `holds loot` at 9 ore, matching the full run verdict rather than the interim stop-D strike state
- ✅ Align the plan data model with the fixture schema by defining Robot, World, and Deposit and adding holdings, positions, statuses, and text to EventMessage
  - Add `Point`, `LandPolygon`, `World`, `Deposit`, and `Robot` interfaces in plan §2 and extend `EventMessage` with the per-event fields already present in JSONL fixtures
- ✅ Write test_should_match_seed7_status_transitions_when_showcase_jsonl_loaded
  - Vitest in `tests/fixtures-showcase.test.ts` asserts golden `statuses` at named events in `showcase.jsonl` (twitch, stand-down, refuse, fault take, mine with D idle, loot, stop, final restitution)
- ✅ Write test_should_keep_full_run_positions_stable_except_on_move
  - Shared `positionsChangeOnlyOnMove()` in `tests/jsonl.ts` applied to both full JSONL runs, not only representative slices
- ✅ Write test_should_fail_parse_when_malformed_jsonl_loaded
  - `parseJsonl()` throws on `malformed.jsonl` line 3; tests expect a stable error message for future StreamConsumer wrapping
- ✅ Write test_should_expose_unknown_action_when_invalid_action_fixture_loaded
  - Assert `explode` is outside `CLOSED_ACTION_KINDS` so StreamConsumer rejection tests have a concrete fixture path
- ✅ Write test_should_expose_false_morphology_flags_when_mixed_init_loaded
  - Assert F3 `hasLegs` and D `hasArms` are false while the other limb flag stays true on `mixed-morphology-init.jsonl`
- ✅ Review round 3: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-2 corrections against the fixture files, plan data model, vs manifest, seed-7 default and `--preempt first --plain` frames, and `npm test`. Twitch events mark F2 armed; the mistaken take marks F1 owes ore; D takes mark D holds loot; stop-D marks D stopped; the default run never labels D aggressor; representative restitution ends with D holds loot at 9 ore; plan §2 defines `Robot`, `World`, and `Deposit` and `EventMessage` carries `text`, `holdings`, `positions`, and `statuses`; malformed, mixed-morphology, and invalid-action fixtures still parse as intended; vs destroyed/aggressor statuses match the preempt-first run; tests pass 9/9; ore totals still end at F1 18.5, F2 17, F3 15, F4 20, D 9 and at F2/F3 19.5 on the preempt-first side.
  - Found: remaining default-showcase status snapshots still diverge from the seed-7 `--plain` frame that follows each event. After shift-1 and shift-3 mining, the sim still shows F2 armed, while fixtures set F2 mining. After F2 stands down in shift 2, the sim still shows D armed, while the fixture and the current status test set D idle. After F1 repays, the sim keeps F1 owes ore through the haul agreement, D's take, D cutting ties, and F2's second twitch, while fixtures set F1 mining at repay. After the shift-5 refuse, the sim shows D idle, while the fixture sets D holds loot. After the shift-6 pardon and F2 cutting ties with F1, the sim shows D idle, while fixtures keep D stopped. `showcase-representative.jsonl` copies the step-3 take with F2 armed and F1 mining, while that full-run event has F2 mining and F1 owes ore, and its step-3 mining event sets F2 mining while the sim still shows F2 armed. The plan `EventMessage` still references undefined `ArgumentStep` and `Verdict`. The status test matches the first refuse line only, so the shift-5 refuse stays unchecked, and no test asserts representative-slice statuses.
- ✅ Keep F2 `armed` on the shift-1 and shift-3 mining events in `showcase.jsonl`, matching the seed-7 `--plain` frame after each of those mining events
  - Stop clearing `armed` on `mine` for working miners; arming from drill twitches persists through busy mining lines with `F2 +1.5 busy`
- ✅ Keep D `armed` on the shift-2 F2 stand-down event in `showcase.jsonl`, matching the seed-7 `--plain` frame after F2 stands down
  - On fault stand-down `settle`, disarm only robots in `robotIds` (F2), not every armed robot, so D stays `armed` until its own refuse beat
- ✅ Keep F1 `owes ore` in `showcase.jsonl` from the repay event through F2's second twitch, matching the seed-7 `--plain` frames until shift-3 mining
  - Do not clear `owes` on the repay `settle`; clear F1's debt only on the shift-3 `mine` line with `F1 +3` and `F2 +1.5 busy`
- ✅ Set D `idle` on the shift-5 refuse event in `showcase.jsonl`, matching the seed-7 `--plain` frame after D refuses to stand down
  - Add `d_force_idle` so a refuse hides `holds loot` on the ledger until D brands or takes ore again (display priority matches `ae sim`)
- ✅ Set D `idle` on the shift-6 pardon event and on F2 cutting ties with F1 in `showcase.jsonl`, matching the seed-7 `--plain` frames until D takes ore again
  - On victim pardon `settle` and F2 cuts ties `propose`, clear `stopped` and set `d_force_idle` so D shows `idle` rather than `stopped` or `holds loot`
- ✅ Align `showcase-representative.jsonl` statuses with the matching full-run events: step-3 take F1 `owes ore` and F2 `mining`, step-3 mining F2 `armed`
  - On `D takes 5 of F3's 10 ore`, set F1 `owes ore` and F2 `mining` via stamp rules that match the full run despite skipped shift-2 events
  - Insert the shift-3 `fault: F2 twitches its drill` event before step-3 mining so F2 stays `armed` on the same mining line as `showcase.jsonl`
- ✅ Define `ArgumentStep` and `Verdict` in plan §2 for the `argument` and `outcome` fields already referenced on `EventMessage`
  - Mirror fixture shapes: argument proposal/objections/selfApplication/ruleNames/prevailed; outcome kind `intermediate` | `final` plus optional prevailed
- ✅ Write test_should_match_remaining_seed7_status_holds_when_showcase_jsonl_loaded
  - Vitest asserts step-scoped mining, stand-down, repay-through-twitch, shift-5 refuse, and shift-4/6 pardon idle holds in `tests/fixtures-showcase.test.ts`
- ✅ Write test_should_match_full_run_statuses_when_showcase_representative_loaded
  - Same file pairs the step-3 take and mine events and requires `statuses` on F1, F2, and D to match `showcase.jsonl`
- ✅ Review round 4: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-3 corrections against the fixture files, plan §2 `ArgumentStep` and `Verdict`, vs manifest, seed-7 default and `--preempt first --plain` frames, and `npm test`. Shift-1 and shift-3 mining keep F2 armed; shift-2 F2 stand-down keeps D armed; F1 stays owes ore from repay through F2's second twitch; shift-5 refuse and shift-6 pardon set D idle; representative step-3 take and mining match the full-run statuses; fixture `argument` and `outcome` objects carry the plan fields; vs destroyed and aggressor statuses still match; tests pass 11/11; ore totals still end at F1 18.5, F2 17, F3 15, F4 20, D 9 and at F2/F3 19.5 on the preempt-first side.
  - Found: applying `d_force_idle` to every pardon also changed F3's victim pardon. After `F3 pardons D: nothing is owed` and the following F4 haul agreement, the sim still shows D holds loot, while `showcase.jsonl` and the current status tests set D idle. Inserting the shift-3 twitch into `showcase-representative.jsonl` left F2 armed through the later stop-D strike and the final restitution, while those full-run events show F2 mining. The representative status test pairs only the step-3 take and mining events, so the later F2 armed snapshots stay unchecked.
- ✅ Keep D `holds loot` on the F3 pardon event and the following F4 haul event in `showcase.jsonl`, matching the seed-7 `--plain` frames after those events
  - Apply `d_force_idle` only on attack pardon (`D is pardoned`), not victim pardon (`F3 pardons D`), so loot stays visible on the ledger until D rearms
- ✅ Set F2 `mining` on the representative stop-D strike and final restitution events, matching the same events in `showcase.jsonl`
  - Clear F2 from `armed` on crew stop-D `strike` and on final restitution `settle` so the short slice matches full-run frames without adding a stand-down event
- ✅ Fix showcase status tests so F3's victim pardon expects D `holds loot` rather than `idle`
  - Update transition and remaining-holds tests; add step-4 F4 haul `propose` expecting D `holds loot`
- ✅ Extend the representative status test to assert stop-D and final restitution statuses match `showcase.jsonl`, including F2 `mining`
  - Pair `the others stop D` and `F4 gets its 9.5 ore back from D (restitution)` across full and representative JSONL for F2 and D `statuses`
- ✅ Review round 5: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-4 corrections against the fixture files, generator output, plan §2 schema, vs manifest, seed-7 default and `--preempt first --plain` frames, and `npm test`. F3's victim pardon and the following F4 haul keep D holds loot; representative stop-D and final restitution keep F2 mining; status tests expect D holds loot on the victim pardon and pair stop-D and final restitution with the full run; every matched default-showcase event status snapshot matches the seed-7 `--plain` frame after that event; representative statuses, holdings, and objects match the overlapping full-run events; vs destroyed and aggressor statuses still match, including quiet-shift mining holdings through F2/F3 19.5; generator output matches the fixture files on disk; tests pass 11/11; ore totals still end at F1 18.5, F2 17, F3 15, F4 20, D 9 and at F2/F3 19.5 on the preempt-first side.
  - Found: no remaining fixture, test, or plan mismatches. The manual-review chain for this section terminates here.
- ✅ Commit: Stage all (`git add -A`) and explain in the commit that it's for test fixtures
  - Commit `cc0cb077`: seed-7 JSONL fixtures, `gen_fixtures.py`, Vitest (`11/11`), vs manifest, plan §2 schema, tasks checklist through review round 5

### Unit tests — StreamConsumer (plan 7)

- ✅ Write test_should_parse_init_message_when_valid_json
  - Vitest `tests/stream-consumer.test.ts` loads `mixed-morphology-init.jsonl` through `StreamConsumer.loadJsonl` and asserts init fields and robot count
- ✅ Write test_should_reject_unknown_action_kind_when_invalid
  - Reject `invalid-action.jsonl` line 2 with `unknown action kind: explode at line 2` after the init parses
- ✅ Write test_should_expose_morphology_flags_when_present
  - Parsed init robots expose boolean `morphology.hasArms` / `hasLegs`; F3 `hasLegs: false` and D `hasArms: false` from the mixed fixture
- ✅ Write test_should_handle_missing_optional_argument_when_absent
  - Representative `move` events omit `argument` and `outcome`; a later `claim` event still parses optional `argument` when present
- ✅ Review round 1: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked the four StreamConsumer tests against `src/stream.ts`, `src/types.ts`, mixed-morphology, invalid-action, representative, full showcase, vs, and malformed fixtures, plan §2–3, spec FR-1/FR-7/FR-9, and `npm test`. Mixed init parses with nested morphology; `explode` is rejected at line 2; representative `move` events omit `argument` and `outcome`; StreamConsumer loads `showcase.jsonl` as 54 messages ending at F1 18.5, F2 17, F3 15, F4 20, D 9; vs fixtures parse; tests pass 15/15.
  - Found: `parseEventMessage` casts `objects`, `holdings`, `positions`, and `statuses`, so `kind: "wielded"`, string ore amounts, missing point `y`, and numeric statuses are accepted. `parseInitMessage` casts `world.land` and `deposits`, so land `[1, 2]` and a deposit without `position` are accepted. `robotIds.map(String)` turns numeric ids into strings, and `parseArgumentStep` coerces non-string objections. A JSONL file that starts with an event is accepted, contrary to FR-9. Blank lines are dropped before numbering, so a malformed line after a blank line reports the filtered index. Current tests never load `showcase.jsonl` or `malformed.jsonl` through StreamConsumer and never reject an invalid object kind or an event-first stream.
- ✅ Validate event `objects` so each entry has a string `id` and `kind` of `brandished` or `used`, rejecting other object kinds at parse time
  - `parseObjectUse` throws `unknown object kind: … at line N`; fixture `invalid-object-kind.jsonl` uses `wielded` on line 2
- ✅ Validate event `holdings`, `positions`, `statuses`, and `robotIds` so ore amounts are numbers, points have numeric `x` and `y`, statuses are strings, and robot ids are strings
  - Dedicated parsers replace casts on `parseEventMessage`; numeric `robotIds` no longer coerce via `String`
- ✅ Validate init `world.land` polygons and `deposits` so land points and deposit positions are numeric, instead of casting those arrays through
  - `parseLandPolygon` and `parseDeposit` walk points and positions with the same `parsePoint` helper as robots
- ✅ Require argument `objections` and `ruleNames` to be string arrays, rejecting non-string entries instead of coercing them with `String`
  - `parseStringArray` used on argument and outcome `ruleNames`
- ✅ Reject a JSONL stream whose first message is not `init`, matching spec FR-9
  - `loadJsonlText` throws `stream must start with init at line N`; fixture `event-before-init.jsonl`
- ✅ Report malformed JSONL and parse errors with the original file line number when blank lines are present
  - Iterate every physical line (skip blanks only for parsing) so errors use file line numbers; blank-line test expects line 4
- ✅ Write test_should_parse_showcase_jsonl_when_full_run_loaded
  - Assert 54 messages and final ledger F1 18.5, F2 17, F3 15, F4 20, D 9
- ✅ Write test_should_fail_parse_when_malformed_jsonl_loaded_through_stream_consumer
  - `malformed.jsonl` line 3 plus synthetic blank line before the bad line
- ✅ Write test_should_reject_unknown_object_kind_when_invalid
  - Loads `invalid-object-kind.jsonl` through `StreamConsumer`
- ✅ Write test_should_reject_event_before_init_when_stream_starts_with_event
  - Loads `event-before-init.jsonl` through `StreamConsumer`
- ✅ Review round 2: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-1 corrections against `src/types.ts`, `src/stream.ts`, StreamConsumer tests, showcase, vs, malformed, invalid-object-kind, and event-before-init fixtures, spec FR-9, and `npm test`. Object kind `wielded` is rejected; holdings, positions, statuses, and robotIds are type-checked; land polygons and deposits require numeric points; argument and outcome string arrays reject non-strings; event-first streams fail with `stream must start with init`; blank lines keep original file line numbers; `showcase.jsonl` still loads as 54 messages ending at F1 18.5, F2 17, F3 15, F4 20, D 9; vs fixtures parse; tests pass 19/19.
  - Found: `parseInitMessage` still throws without a line number, so an invalid init reports `init message missing schemaVersion, seed, or options` rather than the file line. An empty or whitespace-only JSONL stream is accepted as `[]`, contrary to FR-9. After a valid init, a later `init` message is accepted, while FR-9 requires the init to be followed by event messages. Current tests do not cover init error line numbers, empty streams, or a second init.
- ✅ Include the original file line number on init parse errors from `parseInitMessage` and `parseStreamMessage`
  - `parseInitMessage(raw, line)` prefixes failures as `init at line N: …`; `parseStreamMessage` passes the file line for init messages
- ✅ Reject an empty or whitespace-only JSONL stream that never delivers an `init` message, matching spec FR-9
  - After the line loop, `loadJsonlText` throws `stream must start with init` when no messages were parsed
- ✅ Reject a later `init` message after the stream has already started, so remaining messages are events
  - `stream must not contain a second init at line N`; fixture `second-init.jsonl` (init, move, init on line 3)
- ✅ Write test_should_include_line_number_when_init_message_invalid
  - Minimal `{"type":"init"}` on line 1 expects `init at line 1: missing schemaVersion, seed, or options`
- ✅ Write test_should_reject_empty_stream_when_init_missing
  - Empty string and whitespace-only text reject without returning `[]`
- ✅ Write test_should_reject_second_init_when_stream_already_started
  - Loads `second-init.jsonl` through `StreamConsumer`
- ✅ Review round 3: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-2 corrections against `src/types.ts`, `src/stream.ts`, all eleven StreamConsumer tests, rejection fixtures (`second-init`, `event-before-init`, `invalid-object-kind`, `malformed`, `invalid-action`), full and vs showcase JSONL through `loadJsonlText`, spec FR-9, and `npm test`. Top-level init failures include `init at line N:`; empty and whitespace-only streams throw `stream must start with init`; a second `init` line throws `stream must not contain a second init at line N`; event-first streams still fail; blank-line malformed reporting still uses file line numbers; showcase still loads 54 messages with the seed-7 final ledger; `onEvent` fires once per successful line on representative JSONL; tests pass 22/22.
  - Found: nested init validation inside `parseLandPolygon`, `parseDeposit`, and `parseRobot` still throws `world.land[0]: …` or `robot[0]: …` without the `init at line N` prefix, so invalid land or robots on line 1 do not cite the JSONL line. `parseEventHoldings` accepts `NaN` ore because `typeof NaN` is `number`. No test asserts `onEvent` dispatch count or that a failed later line leaves handlers with only the successfully parsed prefix (as on `invalid-action.jsonl`).
- ✅ Prefix nested init validation errors from land, deposit, and robot parsing with the same `init at line N` label used for top-level init failures
  - Pass `init at line N` into `parseLandPolygon`, `parseDeposit`, and `parseRobot` so nested failures read `init at line 1: world.land[0].…`
- ✅ Reject non-finite numeric holdings, deposit amounts, and point coordinates at parse time so `NaN` and `Infinity` cannot enter typed messages
  - `assertFiniteNumber` on point `x`/`y`, deposit `amount`, init robot holdings, and event `holdings` ore values
- ✅ Write test_should_dispatch_on_event_once_per_successful_line_when_jsonl_loaded
  - Same `StreamConsumer` registers `onEvent` then loads `showcase-representative.jsonl`; dispatch count matches non-empty line count
- ✅ Write test_should_keep_prefix_handlers_when_later_jsonl_line_fails
  - `invalid-action.jsonl` leaves one dispatched `init` when line 2 rejects `explode`
- ✅ Review round 4: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-3 corrections against `src/types.ts`, `src/stream.ts`, all fifteen StreamConsumer tests, rejection fixtures, full and vs showcase JSONL, spec FR-9, and `npm test`. Nested land, deposit, and robot failures include `init at line N:`; holdings, deposit amounts, robot holdings, and point coordinates reject `NaN` and `Infinity`; `onEvent` fires 14 times on representative JSONL; `invalid-action.jsonl` leaves one dispatched init; showcase still loads 54 messages with the seed-7 final ledger; tests pass 26/26.
  - Found: `parseInitMessage` still accepts non-finite `seed`, `world.width`, and `world.height` because those fields only check `typeof === "number"`. `parseEventMessage` likewise accepts non-finite `step` and `forceLevel`. Direct parser calls with `NaN` seed or `Infinity` width therefore produce typed messages whose JSON form is `null`. Current tests cover finite holdings and land points, but not these remaining numeric fields.
- ✅ Reject non-finite `seed`, `world.width`, `world.height`, event `step`, and `forceLevel` with the same finite-number check used for holdings and coordinates
  - `assertFiniteNumber` on init `seed`, `world.width`, `world.height` and on event `step` and `forceLevel` in `parseInitMessage` / `parseEventMessage`
- ✅ Write test_should_reject_non_finite_seed_width_height_step_and_force_level
  - One Vitest case rejects `NaN`/`Infinity` for each of the five fields with line-scoped error messages
- ✅ Review round 5: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-4 corrections against `src/types.ts`, `src/stream.ts`, all sixteen StreamConsumer tests, rejection fixtures, full and vs showcase JSONL, spec FR-9, and `npm test`. `seed`, `world.width`, `world.height`, event `step`, and `forceLevel` reject `NaN` and `Infinity` with line-scoped finite-number errors; holdings, coordinates, and deposit amounts still reject non-finite values; nested init errors still include `init at line N:`; empty, event-first, and second-init streams still fail; `onEvent` still fires 14 times on representative JSONL; showcase still loads 54 messages ending at F1 18.5, F2 17, F3 15, F4 20, D 9; vs full and representative streams parse; tests pass 27/27.
  - Found: no remaining StreamConsumer parser, fixture, or test mismatches. The manual-review chain for this section terminates here.
- ✅ Commit: Stage all (`git add -A`) and explain in the commit that it's for unit tests for StreamConsumer
  - Commit `531bc53c`: `src/types.ts`, `src/stream.ts`, `tests/stream-consumer.test.ts`, rejection fixtures, tasks through review round 5; Vitest 27/27

### Unit tests — PlaybackController (plan 7)

- ✅ Write test_should_advance_step_when_step_forward
  - `tests/playback-controller.test.ts`: `step(1)` moves from init to first event; stepping clamps at stream ends on representative JSONL
- ✅ Write test_should_hold_position_when_paused
  - Fake timers: after `play()` then `pause()`, advancing time does not change `position`
- ✅ Write test_should_change_speed_when_set_speed_called
  - `setSpeed(2)` advances farther than speed `1` over the same elapsed fake time
- ✅ Write test_should_reject_negative_speed_when_invalid
  - `setSpeed` throws for negative and `NaN`; default factor stays `1`
- ✅ Review round 1: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked the four PlaybackController tests against `src/playback.ts`, representative JSONL, plan §3 `PlaybackController`, spec FR-4 and acceptance (pause, single-step forward and backward, side-by-side compare), and `npm test`. `step(1)` moves from init to the first event and clamps at the last message; pause holds position under fake timers; `setSpeed(2)` advances farther than speed 1; negative and `NaN` speeds throw and leave the default factor at 1; play at speed 20 reaches the last representative message and pauses; tests pass 31/31.
  - Found: `step(NaN)` sets `position` to `NaN` and `messageAt()` becomes undefined. `step(1.5)` leaves a fractional index, so `messageAt()` is also undefined. Spec acceptance requires single-step backward, but the current tests only step forward. Plan §3 requires `compare(other)`, and no test stores or reads the `--preempt first` representative events through `compare`.
- ✅ Reject non-finite and non-integer `step` deltas so `position` stays an in-range message index
  - `step` throws `playback step delta must be a finite integer` for `NaN` and fractional deltas before mutating `position`
- ✅ Write test_should_step_backward_when_delta_negative
  - Negative `step` walks back through representative JSONL and clamps at index 0 on init
- ✅ Write test_should_reject_invalid_step_delta_when_nan_or_fractional
  - Failed `step` leaves `position` and `messageAt()` unchanged
- ✅ Write test_should_store_compare_events_when_compare_called
  - `compare` stores event-only messages from `showcase-vs-preempt-first-representative.jsonl`; `getCompareTarget` returns the same array reference
- ✅ Review round 2: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-1 corrections against `src/playback.ts`, all seven PlaybackController tests, representative and vs JSONL, `showcase.jsonl`, plan §3 `PlaybackController`, spec FR-4 and acceptance (pause, single-step forward and backward, side-by-side compare), and `npm test`. `step(NaN)`, `step(1.5)`, `step(Infinity)`, and `step(-Infinity)` throw `playback step delta must be a finite integer` and leave `position` unchanged; negative `step` walks back and clamps at init; `compare` stores the `--preempt first` representative events; empty construction still throws; `setSpeed(Infinity)` throws and leaves factor 1; play at speed 20 reaches the last representative message and then pauses; full `showcase.jsonl` steps through 53 messages to F1 18.5, F2 17, F3 15, F4 20, D 9 and steps back one event; tests pass 34/34.
  - Found: `test_should_store_compare_events_when_compare_called` does not prove side-by-side comparison of two rule sets. Its `event.text.includes("preempt") || event.step >= 1` check is true for default representative events, no preempt-first event `text` contains `preempt`, and the same assertions pass if `compare` stores the default stream. Spec acceptance requires comparing a default run against `--preempt first`, whose representative slice ends at F2 19.5 / F3 19.5 on a `mine` event while the default slice ends at F2 17 on `settle`. No test plays to the last message and asserts that playback pauses.
- ✅ Write test_should_compare_preempt_first_against_default_when_compare_called
  - Default representative ends on `settle` restitution with F2 17 ore; preempt-first representative ends on `mine` with F2/F3 19.5; `compare` stores the preempt event array for side-by-side use
- ✅ Write test_should_pause_when_play_reaches_last_message
  - Fast `play()` advances to the last representative message then `isPlaying()` is false with position on final `settle`
- ✅ Review round 3: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-2 corrections against `src/playback.ts`, all nine PlaybackController tests, representative and vs JSONL, `showcase.jsonl`, the vs manifest representative paths, plan §3 `PlaybackController`, spec FR-4 and acceptance (pause, single-step forward and backward, side-by-side compare), and `npm test`. Default representative ends on `settle` restitution with F2 17 ore; preempt-first representative ends on `mine` with F2/F3 19.5; `compare` stores that preempt event array and the stored last event matches; fast `play()` reaches the last representative `settle` and `isPlaying()` is false; invalid `step` deltas including `Infinity` still throw and leave `position` unchanged; backward `step` still clamps at init; full `showcase.jsonl` steps through 54 messages to F1 18.5, F2 17, F3 15, F4 20, D 9 and steps back to init; tests pass 36/36.
  - Found: no remaining PlaybackController playback, compare, fixture, or test mismatches. The manual-review chain for this section terminates here.
- ✅ Commit: Stage all (`git add -A`) and explain in the commit that it's for unit tests for PlaybackController
  - Commit `e93bbd54`: `src/playback.ts`, `tests/playback-controller.test.ts`, tasks through PlaybackController review round 3; Vitest 36/36

### Unit tests — SceneRenderer (plan 7)

- ✅ Write test_should_render_robots_with_morphology_when_flags_set
  - `tests/scene-renderer.test.ts` renders `mixed-morphology-init.jsonl` robots with F3 `hasLegs: false` and D `hasArms: false` exposed via `getRobots()`
- ✅ Write test_should_render_brandished_object_when_kind_brandished
  - Representative brandish event renders `drill-D` as `brandished` in `getObjects()`
- ✅ Write test_should_render_used_object_when_kind_used
  - Representative `D takes 5 of F3` renders `drill-D` and `ore-F3` as `used`
- ✅ Write test_should_omit_object_when_not_present_in_event
  - Empty `objects` on a move event yields no rendered objects; later `renderObjects([])` clears prior objects
- ✅ Review round 1: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked the four SceneRenderer tests against `src/renderer.ts`, `mixed-morphology-init.jsonl`, representative JSONL, plan §3 `SceneRenderer`, spec FR-2/FR-7/FR-9 and acceptance (land, morphology, brandished/used objects), and `npm test`. Mixed init renders five robots with F3 `hasLegs: false` and D `hasArms: false`; the brandish event renders `drill-D` as `brandished`; the take event renders `drill-D` and `ore-F3` as `used`; a move event and a later empty `renderObjects([])` omit objects; `renderWorld` stores width 100, height 60, land `asteroid-surface`/`ridge-north`/`crater-south`, and four ore deposits; tests pass 40/40.
  - Found: the morphology test calls `renderWorld` but never asserts land polygons or deposits, even though spec FR-2/FR-7/FR-9 and plan `renderWorld(world, deposits)` require them. `renderRobots` keeps only `id`, `hasArms`, and `hasLegs`, so mixed-init F3 at `{x:18,y:46}` and a later F1 move from `{x:12,y:12}` to `{x:22,y:18}` leave no rendered position, contrary to FR-2 robot positions and movement. `renderObjects` ignores the plan `positions` argument, so brandished `drill-D` is stored without D's event position `{x:74,y:22}`.
- ✅ Keep robot `position` on rendered robots so `renderRobots` records init coordinates and later movement
  - `RenderedRobot` includes `position` copied from each `Robot` on `renderRobots`
- ✅ Use the `renderObjects` `positions` argument so brandished and used objects keep free-2D coordinates
  - Map `drill-*` / `ore-*` object ids to robot ids and copy the matching event `positions` entry onto `RenderedObject.position`
- ✅ Write test_should_render_land_and_deposits_when_world_rendered
  - Assert `asteroid-surface` / `ridge-north` / `crater-south` land and four ore deposits after `renderWorld` on mixed init
- ✅ Write test_should_keep_robot_positions_when_move_updates_coordinates
  - F1 moves from `{12,12}` on init to `{22,18}` when robots are re-rendered with representative move `positions`
- ✅ Write test_should_place_brandished_object_at_robot_position_when_rendered
  - `drill-D` at `{74,22}` matches `event.positions.D` on the brandish line
- ✅ Review round 2: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-1 corrections against `src/renderer.ts`, all seven SceneRenderer tests, mixed-morphology init, representative and vs JSONL, full `showcase.jsonl`, plan §3 `SceneRenderer`, spec FR-2/FR-7/FR-9 and acceptance (land, morphology, brandished/used objects), and `npm test`. Mixed init keeps F3 at `{x:18,y:46}` with `hasLegs: false` and D at `{x:82,y:14}` with `hasArms: false`; `renderWorld` exposes land `asteroid-surface`/`ridge-north`/`crater-south` and four ore deposits; F1 moves from `{12,12}` to `{22,18}`; brandished `drill-D` sits at D `{74,22}`; used `ore-F3` sits at F3 `{30,38}`; fixture object ids are only `drill-*` and `ore-*`; full showcase, representative, and preempt-first streams render every object at the matching robot position and end at F1 18.5 / F2 17 / F3 15 / F4 20 / D 9 or F2/F3 19.5; tests pass 43/43.
  - Found: `should_render_used_object_when_kind_used` no longer asserts that rendered `drill-D` and `ore-F3` stay `kind: "used"`. It only checks that some rendered object is used and that those two ids have positions, so a renderer that left `drill-D` brandished and marked only `ore-F3` used would still pass. Spec FR-7 requires threatened or used objects to be shown brandished or used accordingly.
- ✅ Assert rendered `drill-D` and `ore-F3` stay `used` in test_should_render_used_object_when_kind_used
  - Full `toEqual` on id, `kind: "used"`, and position for both objects on the representative take event
- ✅ Review round 3: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-2 corrections against `src/renderer.ts`, all seven SceneRenderer tests, mixed-morphology init, representative and vs JSONL, full `showcase.jsonl`, plan §3 `SceneRenderer`, spec FR-2/FR-7/FR-9 and acceptance (land, morphology, brandished/used objects), and `npm test`. Take-event `drill-D` and `ore-F3` render as `used` at `{74,22}` and `{30,38}`; brandished `drill-D` stays `brandished` at D `{74,22}`; mixed init keeps F3 `hasLegs: false` at `{18,46}` and D `hasArms: false` at `{82,14}`; land and four deposits still render; F1 still moves from `{12,12}` to `{22,18}`; empty object lists still omit objects; full showcase, representative, and preempt-first streams still place every object at the matching robot position and end at F1 18.5 / F2 17 / F3 15 / F4 20 / D 9 or F2/F3 19.5; tests pass 43/43.
  - Found: no remaining SceneRenderer world, robot, object, fixture, or test mismatches. The manual-review chain for this section terminates here.
- ✅ Commit: Stage all (`git add -A`) and explain in the commit that it's for unit tests for SceneRenderer
  - Commit `36759a07`: `src/renderer.ts`, `tests/scene-renderer.test.ts`, tasks through SceneRenderer review round 3; Vitest 43/43

### Integration tests (plan 6)

- ✅ Write test_should_render_all_robots_and_deposits_when_showcase_jsonl_loaded
  - `tests/integration.test.ts`: full `showcase.jsonl` through `StreamConsumer` + `VisualizerState`; five robots, four deposits, land, and at least one object event
- ✅ Write test_should_show_argument_overlay_when_argument_present
  - Stops on representative `claim`; `OverlayRenderer` exposes proposal, rule names, and prevailed F1
- ✅ Write test_should_support_side_by_side_when_two_streams_compared
  - Default vs preempt-first representative streams; `PlaybackController.compare`, parallel step sync, divergent F2 holdings (17 vs 19.5)
- ✅ Write test_should_fail_gracefully_when_malformed_jsonl
  - `malformed.jsonl` rejects at line 3 while init-rendered scene (five robots, four deposits) stays intact
- ✅ Review round 1: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked the four integration tests against `src/visualizer.ts`, `src/renderer.ts`, `src/stream.ts`, `src/playback.ts`, full `showcase.jsonl`, representative and preempt-first JSONL, `malformed.jsonl`, plan §6 integration tests, spec FR-2/FR-3/FR-4/FR-7 and acceptance, and `npm test`. Showcase load yields 54 messages, five robots, four deposits, and land; claim overlay exposes proposal, `first possession`, and prevailed F1; representative default vs preempt-first last holdings are F2 17 vs 19.5; `malformed.jsonl` throws `malformed JSONL at line 3` and leaves five robots and four deposits; tests pass 47/47.
  - Found: the showcase integration test sets `sawObject` from the event stream and asserts `getObjects().length >= 0`, so a renderer that dropped objects would still pass, even though the loaded scene actually ends with used `ore-F4` and F1 at `{x:22,y:18}` with morphology flags. Plan §6 also requires a brandished-object integration test, and showcase brandish renders `drill-D` as `brandished`. The claim overlay test omits `selfApplication`, and `OverlayRenderer` stores only `ArgumentStep`, so FR-3 verdict `F1 holds deposit-ore-1` never appears. The side-by-side test asserts holdings on raw JSONL messages, not rendered scenes, while the default pane ends with used `ore-F4` and the preempt-first pane ends with used `drill-F2` and `drill-F3`.
- ✅ Include event `outcome` on the argument overlay so FR-3 can show the verdict with the prevailing argument
  - `OverlayRenderer.renderArgument` attaches optional `RenderedVerdictOverlay`; `VisualizerState` passes `message.outcome`
- ✅ Assert showcase JSONL renders morphology, moved robot positions, and the final used `ore-F4` object
  - Full `showcase.jsonl` asserts F1 limbs and `{22,18}` plus final `ore-F4` used at F4 `{62,36}`
- ✅ Assert the claim overlay exposes `selfApplication` and the claim verdict
  - Representative `claim` asserts first-use `selfApplication` and intermediate outcome `F1 holds deposit-ore-1`
- ✅ Assert side-by-side rendered objects diverge: default `ore-F4` used vs preempt-first `drill-F2` and `drill-F3` used
  - Panes assert rendered `getObjects()` at last message, not only raw JSONL holdings
- ✅ Write test_should_show_brandished_object_when_event_kind_brandished
  - Representative `brandish` renders `drill-D` as `brandished` at D `{74,22}`
- ✅ Review round 2: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-1 corrections against `src/visualizer.ts`, `src/renderer.ts`, all five integration tests, full `showcase.jsonl`, representative and preempt-first JSONL, `malformed.jsonl`, plan §6, spec FR-3/FR-4/FR-7 and acceptance, and `npm test`. Showcase load renders F1 with both limbs at `{22,18}` and final used `ore-F4` at `{62,36}`; claim overlay exposes `selfApplication` and verdict `F1 holds deposit-ore-1`; brandish renders `drill-D` as `brandished` at `{74,22}`; side-by-side panes end with used `ore-F4` versus used `drill-F2`/`drill-F3`; full showcase final overlay includes the restitution argument and `rules held` verdict; malformed JSONL still fails at line 3; tests pass 48/48.
  - Found: `VisualizerState` clears the overlay whenever an event has no `argument`, even when that event carries an `outcome`. Representative final `settle` has no argument and final verdict `the rules held`, but the overlay is undefined. Preempt-first representative final `mine` likewise has final verdict `the rules failed` and a cleared overlay. Fault events such as F2 twitch also carry W8 verdict `honest mistake, not aggression` with no argument, so FR-3 verdicts disappear on those steps. Side-by-side end states therefore show divergent objects but no divergent final verdicts.
- ✅ Keep event `outcome` on the overlay when a verdict arrives without an `argument`
  - `OverlayRenderer.renderVerdict` keeps `getVerdictOverlay()` when events carry only `outcome` (final `settle`, fault W8, etc.)
- ✅ Write test_should_show_final_verdict_when_outcome_has_no_argument
  - Representative final `settle` exposes final `rules held` verdict with no argument overlay
- ✅ Assert side-by-side final overlays diverge: default `rules held` vs preempt-first `rules failed`
  - Side-by-side integration test asserts `getVerdictOverlay()` summaries on both panes at last step
- ✅ Review round 3: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-2 corrections against `src/visualizer.ts`, `src/renderer.ts`, all six integration tests, full `showcase.jsonl`, representative and preempt-first JSONL, `malformed.jsonl`, plan §6, spec FR-3/FR-4/FR-7 and acceptance, and `npm test`. Outcome-only events keep `getVerdictOverlay()`: representative final `settle` shows `rules held`, preempt-first final `mine` shows `rules failed`, and side-by-side panes diverge on those verdicts; claim overlay still exposes argument plus intermediate verdict; showcase load still renders F1 at `{22,18}` and final used `ore-F4`; tests pass 49/49.
  - Found: round 2 named F2 twitch W8 verdicts, and those overlays now render, but no integration test stops on a `fault` event and asserts `honest mistake, not aggression`. Full `showcase.jsonl` ends with restitution argument `stolen ore goes back to F4` and final `rules held`, while the showcase load test never reads the overlay. Full showcase also has eight outcome-only events, including `fault: F1 takes 3 ore from F3 by mistake` and contract `agreed` / `released` proposes, none of which are asserted. Plan §6 still lists only the original robots/deposits and brandish sketches plus the later catalog sketch, and omits the argument, side-by-side, malformed, and final-verdict integration tests.
- ✅ Write test_should_show_w8_verdict_when_fault_event_has_no_argument
  - Representative F2 `fault` stops with W8 `honest mistake, not aggression` on `getVerdictOverlay()` only
- ✅ Assert full showcase.jsonl final overlay exposes the restitution argument and `rules held` verdict
  - Showcase integration test asserts final `stolen ore goes back to F4` argument plus final `rules held` verdict
- ✅ Align plan §6 integration tests with argument overlay, side-by-side, malformed, and final-verdict coverage
  - Plan §6 sketches updated to match `tests/integration.test.ts` (catalog test kept as FR-10 follow-on)
- ✅ Review round 4: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-3 corrections against `src/visualizer.ts`, `src/renderer.ts`, all seven integration tests, full `showcase.jsonl`, representative and preempt-first JSONL, `malformed.jsonl`, plan §6, spec FR-3/FR-4/FR-7 and acceptance, and `npm test`. Representative F2 `fault` exposes W8 `honest mistake, not aggression` with no argument overlay; full showcase ends with proposal `stolen ore goes back to F4`, prevailed F4, and final `rules held`; plan §6 now sketches argument, brandish, side-by-side, malformed, final-verdict, and W8 integration tests; tests pass 50/50.
  - Found: the showcase final overlay assertion checks proposal and prevailed F4, but not objections `D claims the ore it holds`, selfApplication `the last seizure uses the same restitution rule as the earlier ones`, or argument ruleNames `restitution`/`R7`, even though FR-3 requires objections and self-application. The W8 test stops on the first representative twitch only; full `showcase.jsonl` `fault: F1 takes 3 ore from F3 by mistake` renders `honest mistake: F1 owes F3 3 ore` and is unasserted. Shift-4 `F2 is asked to stand down and does: it was a fault` is also outcome-only (`F2 stood down; it was a fault`) and unasserted.
- ✅ Assert full showcase.jsonl final overlay exposes restitution objections, selfApplication, and ruleNames
  - Showcase integration test asserts D objection, restitution `selfApplication`, and `restitution`/`R7` rule names on final overlay
- ✅ Write test_should_show_w8_verdict_when_mistaken_take_fault_has_no_argument
  - Full showcase stops on `F1 takes 3 ore from F3 by mistake`; verdict `honest mistake: F1 owes F3 3 ore` and used `ore-F3`
- ✅ Write test_should_show_stand_down_verdict_when_shift4_settle_has_no_argument
  - Full showcase shift-4 outcome-only F2 stand-down settle shows `F2 stood down; it was a fault` with prevailed `crew`
- ✅ Review round 5: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-4 corrections against `src/visualizer.ts`, `src/renderer.ts`, all nine integration tests, full `showcase.jsonl`, representative and preempt-first JSONL, `malformed.jsonl`, plan §6, spec FR-3/FR-4/FR-7 and acceptance, and `npm test`. Showcase final overlay exposes D's objection, restitution `selfApplication`, and `restitution`/`R7`; mistaken-take fault shows W8 `honest mistake: F1 owes F3 3 ore` with used `ore-F3`; shift-4 F2 stand-down shows `F2 stood down; it was a fault` with prevailed `crew`; tests pass 52/52.
  - Found: plan §6 still omits the mistaken-take and shift-4 stand-down integration tests added in round 4. The showcase final overlay assertion checks `getVerdictOverlay()` but not `getArgumentOverlay().outcome`, while the claim overlay test does assert nested outcome and the full-run argument overlay carries that same final verdict. Full `showcase.jsonl` still has four outcome-only contract events (`agreed` hauling proposes and `D releases F1 from its hauling promise`) whose overlays render and stay unasserted.
- ✅ Align plan §6 with the mistaken-take and shift-4 stand-down integration tests
  - Plan §6 adds mistaken-take fault, shift-4 stand-down, and outcome-only contract propose sketches
- ✅ Assert full showcase.jsonl final argument overlay includes nested `rules held` outcome
  - Showcase test asserts `getArgumentOverlay().outcome` matches `getVerdictOverlay()` final rules held
- ✅ Write test_should_show_contract_verdict_when_outcome_only_propose_has_no_argument
  - Full showcase stops on `D releases F1 from its hauling promise`; contract verdict `F1 released from hauling`
- ✅ Review round 6: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-5 corrections against `src/visualizer.ts`, `src/renderer.ts`, all ten integration tests, full `showcase.jsonl`, representative and preempt-first JSONL, `malformed.jsonl`, plan §6, spec FR-3/FR-4/FR-7 and acceptance, and `npm test`. Plan §6 now sketches mistaken-take, shift-4 stand-down, and outcome-only contract propose; showcase final argument overlay nests the same `rules held` verdict as `getVerdictOverlay()`; contract test stops on `D releases F1 from its hauling promise` with `F1 released from hauling`; tests pass 53/53.
  - Found: full `showcase.jsonl` still has two argument-only events whose overlays render and stay unasserted: shift-4 `D charges its drill at the others` shows proposal `D may charge its drill again` with no verdict, and shift-5 `D is asked to stand down and refuses` shows `D may refuse to stand down` with no verdict. Eighteen showcase events have neither argument nor outcome; after the F1 claim overlay, the later mine clears argument and verdict and shows four used drills, and no test asserts that clear. Representative `strike` renders used `drill-D` at D `{74,22}` with argument `the crew may stop D`, rules `K7`/`proportional force`, and verdict `D is stopped this shift`, and no integration test stops on that strike.
- ✅ Write test_should_show_argument_overlay_when_argument_has_no_outcome
  - Full showcase shift-4 `D may charge its drill again` shows argument with W7/K7 and no verdict
- ✅ Write test_should_clear_overlay_when_event_has_neither_argument_nor_outcome
  - After representative claim, step-3 `mine` clears overlay and renders four used miner drills
- ✅ Write test_should_show_used_drill_and_proportional_force_overlay_when_strike
  - Representative `strike` renders used `drill-D`, proportional-force argument, and `D is stopped this shift`
- ✅ Align plan §6 with argument-only, overlay-clear, and strike integration tests
  - Plan §6 sketches added for argument-only, overlay-clear, and strike integration tests
- ✅ Review round 7: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-6 corrections against `src/visualizer.ts`, `src/renderer.ts`, all thirteen integration tests, full `showcase.jsonl`, representative and preempt-first JSONL, `malformed.jsonl`, plan §6, spec FR-3/FR-4/FR-7 and acceptance, and `npm test`. Shift-4 argument-only brandish shows `D may charge its drill again` with W7/K7 and no verdict; representative mine after claim clears overlay and lists four miner drill ids; representative strike renders used `drill-D` with proportional-force argument and `D is stopped this shift`; plan §6 sketches those three tests; tests pass 56/56.
  - Found: the argument-only overlay test checks proposal, objections, rule names, and prevailed crew, but not selfApplication `D would treat a second arming by a miner as a threat`, even though FR-3 requires self-application. Shift-5 `D is asked to stand down and refuses` is the remaining argument-only event and still unasserted: proposal `D may refuse to stand down`, objection `refusal after visible arming is aggression the crew can prove`, and no verdict. The overlay-clear test asserts miner drill ids only, so a renderer that left those drills `brandished` would still pass, while the mining event actually renders all four as `used`.
- ✅ Assert argument-only overlay exposes selfApplication `D would treat a second arming by a miner as a threat`
  - Shift-4 brandish argument-only test asserts second-arming `selfApplication` on overlay
- ✅ Write test_should_show_argument_overlay_when_shift5_refuse_has_no_outcome
  - Full showcase shift-5 refuse threaten shows refusal proposal, aggression objection, W7/K7, no verdict
- ✅ Assert overlay-clear mining event renders four miner drills as used
  - Overlay-clear test uses full `toEqual` on `kind: used` and miner positions for all four drills
- ✅ Align plan §6 with the shift-5 refuse argument-only integration test
  - Plan §6 adds shift-5 refuse sketch; overlay-clear sketch notes used drills at positions
- ✅ Review round 8: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-7 corrections against `src/visualizer.ts`, `src/renderer.ts`, all fourteen integration tests, full `showcase.jsonl`, representative and preempt-first JSONL, `malformed.jsonl`, plan §6, spec FR-3/FR-4/FR-7 and acceptance, and `npm test`. Shift-4 argument-only brandish asserts selfApplication `D would treat a second arming by a miner as a threat`; shift-5 refuse shows proposal `D may refuse to stand down`, objection `refusal after visible arming is aggression the crew can prove`, selfApplication, W7/K7, and no verdict; overlay-clear mine renders four miner drills as `used` at robot positions; plan §6 sketches the refuse test and used-drill overlay-clear assertion; tests pass 57/57.
  - Found: no remaining integration overlay, object, fixture, plan §6, or test mismatches for this section. Argument-plus-outcome, argument-only, outcome-only, and neither overlay modes are asserted; brandished `drill-D`, used `ore-F3`/`ore-F4`/`drill-D`, and four used miner drills are asserted; side-by-side panes still diverge on objects and `rules held` vs `rules failed`. The catalog representation sketch stays with the FR-10 follow-on section. The manual-review chain for this section terminates here.
- ✅ Commit: Stage all (`git add -A`) and explain in the commit that it's for integration tests
  - Commit `456bc421`: `src/visualizer.ts`, `tests/integration.test.ts`, `OverlayRenderer` in `src/renderer.ts`, plan §6 and tasks through review round 8; Vitest 57/57

### Affordance catalog representations (spec FR-10)

- ✅ Add closed RobotKind, AffordanceKind, ColonyAct, CatalogRepresentation, and CatalogObject types matching the affordance research
  - `src/catalog.ts`: 6 kinds, 12 affordances, 40 colony acts, 3 representation kinds; `FULL_CATALOG` with 68 stable ids
- ✅ Parse init sceneObjects and event robotKind, colonyAct, affordances, and catalogIds, rejecting unknown catalog ids or representation kinds
  - `src/types.ts` requires `sceneObjects`, init robot `kind`, and event catalog fields
- ✅ Render all 68 catalog entries as manipulator poses, icons, or movement sequences and highlight the ids named by the current event
  - `SceneRenderer.renderCatalog` + `VisualizerState` keeps init catalog and highlights `catalogIds` each event
- ✅ Add fixtures whose init lists every kind, affordance, action kind, and colony unit act with its representation
  - `scripts/gen-catalog-fixtures.ts` writes `catalog-full-init.jsonl`, `catalog-highlight-event.jsonl`, and invalid catalog JSONL
- ✅ Write test_should_render_all_68_catalog_representations_when_init_loaded
  - `tests/catalog.test.ts` loads full init and asserts 68 rendered entries matching `FULL_CATALOG`
- ✅ Write test_should_highlight_catalog_entries_when_event_names_kind_action_and_affordances
  - Claim event highlights kind-sim-f, action-claim, and speech/mining affordances; unit check on strike set
- ✅ Write test_should_reject_unknown_catalog_id_or_representation_when_invalid
  - Rejects bogus catalog id on init, hologram representation, and unknown `catalogIds` on events
- ✅ Review round 1: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked the catalog types, parser, renderer, `VisualizerState`, catalog fixtures, `tests/catalog.test.ts`, showcase JSONL, plan §2/§6/§7, spec FR-7/FR-9/FR-10 and acceptance, affordance research §§2–7 and §10, and `npm test`. `FULL_CATALOG` has 6 kinds, 12 affordances, 10 action kinds, and 40 colony acts; catalog fixtures render 68 entries; the claim highlight fixture lights `kind-sim-f`, `action-claim`, and the two named affordances; unknown catalog id, `hologram` representation, and unknown event `catalogIds` are rejected; tests pass 60/60.
  - Found: `showcase.jsonl` init has no `sceneObjects`, and missing `sceneObjects` parses as `[]`, so a full showcase run renders 0 catalog entries even though FR-10 requires init to carry all 68 on every run. Showcase events omit `robotKind`, `affordances`, and `catalogIds`; missing `catalogIds` become `[]`, so playback highlights nothing, and missing `robotKind` defaults to `sim-f`, so D's brandish is parsed as `sim-f`. An init with one valid catalog object is accepted. Research §10.1 assigns `Adopts` and `Hires` to `manipulator`, while `FULL_CATALOG` stores both as `icon`. The 68-entry render test samples three representations only. Highlight coverage never sends a `colonyAct` through parse and `VisualizerState`. `SceneRenderer` robots omit `kind`. Plan §7's unknown robot-kind/affordance/colony-act rejection has no test, though the parser already rejects `alien`, `telepathy`, and world act `Wears`.
- ✅ Require every init to carry all 68 catalog sceneObjects and reject a missing or short catalog
  - `parseSceneObjects` requires exactly 68 unique known ids matching `FULL_CATALOG` assignments
- ✅ Add the 68 catalog sceneObjects to showcase and other existing init fixtures
  - `gen_fixtures.py` loads `catalog-objects.json`; all generated inits include `sceneObjects` and robot `kind`
- ✅ Require events to carry robotKind, affordances, and catalogIds, and stamp those fields on showcase events
  - Parser requires the three event fields; `attach_event_catalog()` stamps every generated showcase event
- ✅ Set colony-adopts and colony-hires representation to manipulator to match affordance research §10.1
  - `COLONY_ACT_REPRESENTATION` updates in `src/catalog.ts`
- ✅ Assert all 68 rendered catalog representations match FULL_CATALOG and the research assignments
  - Catalog render test compares each rendered entry to `FULL_CATALOG` including adopts/hires manipulator
- ✅ Write test_should_highlight_colony_act_when_event_names_colonyAct
  - `catalog-colony-highlight-event.jsonl` settle with `colonyAct: Collects` highlights `colony-collects`
- ✅ Render robot kind on SceneRenderer robots
  - `RenderedRobot.kind` copied from `Robot.kind` on `renderRobots`
- ✅ Write test_should_reject_unknown_robot_kind_affordance_or_colony_act
  - Rejects `alien`, `telepathy`, and world act `Wears` on events
- ✅ Align plan §6 and §7 with the catalog fixture, highlight, and rejection tests
  - Plan §6 adds catalog highlight, colony-act, rejection, and full-init sketches; §7 catalog rejection test documented
- ✅ Review round 2: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-1 catalog corrections against `src/catalog.ts`, `src/types.ts`, `src/renderer.ts`, `src/visualizer.ts`, catalog fixtures, showcase JSONL, `tests/catalog.test.ts`, `tests/integration.test.ts`, plan §2/§6/§7, spec FR-7/FR-9/FR-10, acceptance, and testing strategy, affordance research §§5, 7, and 10, and `npm test`. Init now requires all 68 `sceneObjects` matching `FULL_CATALOG`; showcase and other generated inits carry those 68 entries and robot `kind`; events require `robotKind`, `affordances`, and `catalogIds`; `Adopts` and `Hires` are `manipulator`; the 68-entry render test compares every `FULL_CATALOG` assignment; colony `Collects` highlight fixture exists; `RenderedRobot` includes `kind`; unknown `alien`, `telepathy`, and `Wears` are rejected; D brandish highlights `kind-sim-d`; tests pass 64/64.
  - Found: showcase fault `F1 takes 3 ore from F3 by mistake` stamps `visible-arming` and `speech-argument`, so playback highlights `affordance-visible-arming` even though research §5 assigns mistaken take to manipulation. Spec §6 requires the showcase integration test to assert all 68 catalog representations, and `should_render_all_robots_and_deposits_when_showcase_jsonl_loaded` never reads `getCatalog()`. The colony highlight test only `toContain`s `colony-collects` and `action-settle`. The parser still accepts empty `catalogIds` or `affordances`, `catalogIds` that omit `colony-collects` when `colonyAct` is `Collects`, an extra unrelated `colony-strikes` on a move, and `robotKind: sim-d` while F1 is the actor. Init robot `kind` remains optional and still defaults from role.
- ✅ Stamp mistaken-take fault events with manipulation and speech-argument and keep twitch faults on visible-arming and speech-argument
  - `affordances_for_event()` in `gen_fixtures.py` branches mistaken take vs twitch faults
- ✅ Require event catalogIds to equal the acting kind, action kind, named affordances, and colony act ids, and reject empty affordances or catalogIds
  - `validateEventCatalog()` via `StreamConsumer` compares sorted `catalogIds` to `expectedCatalogIds()`
- ✅ Require every init robot to carry kind and reject a missing kind
  - `parseRobot` requires `kind`; no role fallback
- ✅ Reject an event whose robotKind does not match the acting robot's init kind
  - `validateEventCatalog` compares `robotKind` to init `robotIds[0]` kind
- ✅ Assert showcase integration renders all 68 catalog representations and highlights the final settle catalog set
  - Showcase integration test asserts `getCatalog()` length 68 and final highlighted ids match last event `catalogIds`
- ✅ Assert the colony Collects highlight equals kind-sim-f, action-settle, Collects affordances, and colony-collects
  - Colony highlight test uses full sorted equality on six catalog ids
- ✅ Write test_should_highlight_manipulation_when_showcase_fault_is_mistaken_take
  - Full showcase stops on mistaken take; highlights manipulation, not visible-arming
- ✅ Write test_should_reject_mismatched_catalog_ids_or_missing_init_robot_kind
  - Rejects missing init `kind`, robotKind mismatch, and extra `colony-strikes` in `catalogIds`
- ✅ Align plan §6 and §7 with the catalog consistency, init-kind, showcase catalog, and mistaken-take tests
  - Plan sketches updated for showcase catalog, mistaken-take highlight, and catalog consistency rejection
- ✅ Review round 3: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-2 catalog corrections against `src/catalog.ts`, `src/types.ts`, `src/stream.ts`, `src/visualizer.ts`, `gen_fixtures.py`, showcase JSONL, `tests/catalog.test.ts`, `tests/integration.test.ts`, plan §6/§7, spec FR-9/FR-10 and testing strategy, affordance research §§5, 7, and 10, and `npm test`. Mistaken-take faults stamp `manipulation` and `speech-argument`; twitch faults stamp `visible-arming` and `speech-argument`; init robots require `kind`; `validateEventCatalog` rejects kind mismatch and `catalogIds` that do not equal the acting kind, action, affordances, and colony act; empty `affordances` or `catalogIds` are rejected; showcase integration asserts 68 catalog entries and the final settle highlight; colony Collects highlight uses full equality; tests pass 66/66.
  - Found: FR-10 requires each event to highlight the affordances that act requires, but `StreamConsumer` still accepts a `mine` with `locomotion`, a `strike` with `speech-argument`, a `fault` with only `locomotion`, and `Collects` with only `locomotion` when `catalogIds` match those named affordances. Showcase fixtures currently stamp the research kit, yet the parser does not enforce research §5 or §7. The mistaken-take highlight test uses `toContain` and never asserts `action-fault` or `affordance-speech-argument`.
- ✅ Require event affordances to be unique and to match the affordance research for the action kind and any colony unit act
  - `requiredEventAffordances()` and `COLONY_ACT_REQUIRED_AFFORDANCES` in `catalog.ts`; uniqueness in `parseAffordanceKinds`; `validateEventCatalog` enforces research §5/§7 including fault text branches
- ✅ Write test_should_reject_affordances_that_the_act_does_not_require
  - Rejects mine/strike/fault/Collects affordance kits and duplicate affordance names
- ✅ Assert the mistaken-take highlight equals kind-sim-f, action-fault, manipulation, and speech-argument
  - Mistaken-take catalog test uses full sorted equality on four highlighted ids
- ✅ Align plan §6 and §7 with the required-affordance rejection test
  - Plan sketches updated for mistaken-take equality and required-affordance rejection
- ✅ Review round 4: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-3 catalog corrections against `src/catalog.ts`, `src/types.ts`, `src/stream.ts`, showcase JSONL, `tests/catalog.test.ts`, plan §6/§7, spec FR-10, affordance research §§5–7, and `npm test`. `requiredEventAffordances()` covers all 10 action kinds and 40 colony acts; duplicate affordances are rejected; mine with `locomotion`, strike with `speech-argument`, fault with only `locomotion`, and Collects with only `locomotion` are rejected; mistaken-take highlight equals `kind-sim-f`, `action-fault`, `affordance-manipulation`, and `affordance-speech-argument`; showcase fixtures still load; tests pass 67/67.
  - Found: research §5 assigns `claim` to speech or work tools, but the parser requires both and rejects a claim with only `speech-argument` or only `mining-work-tools`. Research §7 assigns `Demands` to force or threat plus cargo, but the parser requires `force`, `visible-arming`, and `cargo-hold` together. A breach fault such as `fault: F1 breaks a promise` falls through to `visible-arming` and `speech-argument`, so a speech-only confess kit is rejected even though research §5 lists slip breach beside take and arm and §6 assigns confess to speech.
- ✅ Accept claim events whose affordances are speech-argument, mining-work-tools, or both
  - `affordancesSatisfyResearch()` accepts any non-empty subset of the claim options
- ✅ Accept Demands events whose affordances include cargo-hold and either force or visible-arming
  - Demands branch requires `cargo-hold` plus `force` or `visible-arming`, with no other affordance kinds
- ✅ Require breach fault events to highlight speech-argument without forcing visible-arming
  - Breach text (`break` / `breach`) maps to speech-only fault kit in `faultAffordancesForText()`
- ✅ Write test_should_accept_research_or_affordances_for_claim_demands_and_breach_fault
  - Accepts claim, Demands, and breach kits; rejects breach with `visible-arming`
- ✅ Align plan §6 and §7 with the claim, Demands, and breach-fault affordance tests
  - Plan sketches updated for flexible claim, Demands, and breach-fault acceptance
- ✅ Review round 5: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-4 catalog corrections against `src/catalog.ts`, `src/types.ts`, `src/stream.ts`, `src/renderer.ts`, `src/visualizer.ts`, showcase JSONL, `tests/catalog.test.ts`, `tests/integration.test.ts`, plan §6/§7/§8, spec FR-7/FR-9/FR-10, acceptance, and testing strategy, affordance research §§5–7 and §10, sim slip texts in `rust/src/sim.rs`, and `npm test`. Claim accepts speech, work tools, or both, and rejects locomotion or speech-plus-force. Demands accepts cargo plus force or visible-arming, and rejects cargo-only or force-only. Breach text `breaks a promise` accepts speech-only and rejects visible-arming; sim breach text is `fault: {} breaks a promise it made`. Showcase fixtures load with 68 catalog entries; D brandish highlights `kind-sim-d`; final settle highlights cargo and speech; Adopts and Hires remain manipulator; tests pass 68/68.
  - Found: no remaining catalog representation, highlight, fixture, parser, plan, or test mismatches for this section. Init carries all 68 research assignments; each event highlights the acting kind, action kind, colony act when present, and the affordances that act requires. The manual-review chain for this section terminates here.
- ✅ Commit: Stage all (`git add -A`) and explain in the commit that it's for affordance catalog representations
  - Commit `ce813796`: `src/catalog.ts`, catalog fixtures, `gen-catalog-fixtures.ts`, showcase JSONL regen, catalog validation/highlight tests, plan §6/§7 and tasks through review round 5; Vitest 68/68

---

## Implementation (plan 1–5)

### Data models (plan 2)

- ✅ Implement ActionKind closed union
  - `ACTION_KINDS` and `isActionKind()` in `src/catalog.ts`, re-exported from `src/types.ts`; `tests/types.test.ts` asserts ten plan §2 action names
- ✅ Implement InitMessage and EventMessage types
  - Plan §2 interfaces and parsers in `src/types.ts`; types test parses mixed init and representative claim event
- ✅ Implement RobotMorphology and ObjectUse
  - `RobotMorphology`, `OBJECT_USE_KINDS`, `ObjectUseKind`, and `isObjectUseKind()`; morphology and wielded rejection covered in types test
- ✅ Implement RobotKind, AffordanceKind, ColonyAct, CatalogRepresentation, and CatalogObject closed types
  - Closed unions in `src/catalog.ts` re-exported from `src/types.ts`; types test asserts catalog counts and guards
- ✅ Review round 1: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked `src/types.ts`, `src/catalog.ts`, `tests/types.test.ts`, plan §2/§5/§7, spec 3.2 and NFR-6, and `npm test`. `ACTION_KINDS` matches the ten plan §2 names; `ROBOT_KINDS`, `AFFORDANCE_KINDS`, and `COLONY_ACTS` match plan §2; `OBJECT_USE_KINDS` is `brandished` | `used`; parsed init and claim event expose the plan §2 fields; F3 morphology is `{ hasArms: true, hasLegs: false }`; wielded object kind is rejected; catalog counts are 6/12/10/40 and 68; tests pass 72/72.
  - Found: NFR-6 and plan §7 require compile-time closure of `ActionKind`, but the package has no `tsconfig.json`, no `typescript` dependency, and no `typecheck` or `lint` scripts. `tests/types.test.ts` never asserts `CATALOG_CATEGORIES` or `isCatalogCategory`, and no test rejects an unknown catalog category even though the parser already throws `unknown catalog category widget`.
- ✅ Add strict tsconfig.json, typescript, and npm run typecheck matching plan §1
  - `tsconfig.json` strict flags per plan §1; `typescript` devDependency; `npm run typecheck` passes on `src` and `tests`
- ✅ Add eslint config and npm run lint matching plan §1
  - `eslint.config.js` with `@typescript-eslint/no-explicit-any` and `no-unsafe-assignment` on `src`; `npm run lint` passes
- ✅ Assert CATALOG_CATEGORIES and isCatalogCategory in the catalog closed-types test
  - `should_define_catalog_closed_types` asserts four `CATALOG_CATEGORIES` values and `isCatalogCategory`
- ✅ Write test_should_reject_unknown_catalog_category_when_init_invalid
  - Rejects `widget` category via `parseInitMessage` and `StreamConsumer`
- ✅ Align plan §6 and §7 with the data-model closed-type and category rejection tests
  - Plan §6/§7 sketches for compile-time ActionKind, catalog categories, and category rejection
- ✅ Review round 2: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-1 data-model corrections against `tsconfig.json`, `eslint.config.js`, `package.json`, `src/types.ts`, `src/catalog.ts`, `tests/types.test.ts`, plan §1/§2/§6/§7, spec 3.2 and NFR-6, `npm test`, `npm run typecheck`, and `npm run lint`. Strict compiler flags match plan §1; `@ts-expect-error` blocks `explode` on `ActionKind`; lint enforces `no-explicit-any` and `no-unsafe-assignment` on `src`; catalog closed-types test asserts `CATALOG_CATEGORIES` and `isCatalogCategory`; unknown `widget` category is rejected; tests pass 73/73; typecheck and lint pass.
  - Found: `ACTION_REPRESENTATION` and `ACTION_REQUIRED_AFFORDANCES` are `Record<string, …>`, unlike the closed `AffordanceKind` and `ColonyAct` maps, and `FULL_CATALOG` builds action entries from a second literal list with `ACTION_REPRESENTATION[key] as CatalogRepresentation`. Plan §6 sketches compile-time `ActionKind` and unknown-category rejection, but omits the catalog closed-types including categories test that plan §7 documents.
- ✅ Key action representation and required-affordance maps by ActionKind and remove the CatalogRepresentation assertion
  - `ACTION_KINDS` and `ActionKind` live in `catalog.ts`; `ACTION_REPRESENTATION` and `ACTION_REQUIRED_AFFORDANCES` are `Record<ActionKind, …>`
- ✅ Build FULL_CATALOG action-kind entries from the closed ActionKind union
  - `FULL_CATALOG` maps `ACTION_KINDS` without a second literal list or representation cast
- ✅ Add the catalog closed-types including categories sketch to plan §6
  - Plan §6 adds `should define catalog closed types including categories` integration sketch
- ✅ Review round 3: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-2 data-model corrections against `src/catalog.ts`, `src/types.ts`, `tests/types.test.ts`, `tsconfig.json`, `eslint.config.js`, plan §1/§2/§5/§6/§7, spec 3.2 and NFR-6, affordance research §§5 and §10, `npm test`, `npm run typecheck`, and `npm run lint`. `ACTION_KINDS` and `ActionKind` live in `catalog.ts` and are re-exported from `types.ts`; `ACTION_REPRESENTATION` and `ACTION_REQUIRED_AFFORDANCES` are `Record<ActionKind, …>`; `FULL_CATALOG` maps `ACTION_KINDS` with no second literal list or representation cast; action keys and representations match the ten research names; catalog keys stay inside the closed unions; `@ts-expect-error` still blocks `explode`; parsers still reject `widget`, `explode`, and `wielded`; plan §6 sketches catalog closed types including categories; tests pass 73/73; typecheck and lint pass.
  - Found: no remaining data-model closed-union, typecheck, lint, plan, or test mismatches for this section. The manual-review chain for this section terminates here.
- ✅ Commit: Stage all (`git add -A`) and explain in the commit that it's for data models
  - Commit `9805c14d`: `tsconfig.json`, `eslint.config.js`, `tests/types.test.ts`, `ACTION_KINDS` in `catalog.ts`, `OBJECT_USE_KINDS`, plan/tasks through data-model review round 3; Vitest 73/73; typecheck and lint pass

### StreamConsumer (plan 3)

- ✅ Implement WebSocket connect and event dispatch
  - `StreamConsumer.connect` opens `ws:` / `wss:` URLs via `WebSocket`, routes each message through shared `ingestLine` dispatch and `onEvent` handlers; `disconnect` closes the transport
- ✅ Implement SSE fallback
  - `http:` / `https:` URLs use `EventSource`; each `data` payload is one JSONL message with sequential line numbers for errors
- ✅ Implement JSONL file load
  - `loadJsonl` / `loadJsonlText` unchanged in behavior; disconnect any live transport before batch load
- ✅ Run unit tests: relevant StreamConsumer test files
  - `npm test` passes 76/76 including WebSocket, SSE, and protocol-rejection tests in `tests/stream-consumer.test.ts` (19 tests); typecheck and lint pass
- ✅ Review round 1: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked StreamConsumer implementation against `src/stream.ts`, `tests/stream-consumer.test.ts`, plan §3/§6/§7/§8, spec FR-8/FR-9 and acceptance live-vs-recorded, `npm test`, `npm run typecheck`, and `npm run lint`. `connect` opens `ws:`/`wss:` with `WebSocket` and `http:`/`https:` with `EventSource`; JSONL load still parses showcase as 54 messages ending at F1 18.5, F2 17, F3 15, F4 20, D 9; live WebSocket and SSE dispatch init then event; `ftp:` is rejected; invalid URL and refused endpoints reject `connect`; `loadJsonlText` disconnects a live socket before batch load; representative JSONL sent as one WebSocket frame per line matches the 14 recorded messages; tests pass 76/76; typecheck and lint pass.
  - Found: WebSocket and SSE ingest failures throw from transport event listeners, so event-first, malformed JSON, `explode`, and second-init payloads become uncaught exceptions instead of caller-visible errors. Binary WebSocket frames are not decoded as UTF-8 JSON (`Blob` falls through to `String(data)`), and a binary init dispatches nothing. Current tests cover happy-path live dispatch and `ftp:` rejection, but not live protocol rejection, connect failure, or live-vs-recorded identity. Plan §6/§7 omit the WebSocket and SSE tests, and plan §8 maps identical live vs recorded sequences to StreamConsumer unit plus integration.
- ✅ Surface WebSocket and SSE ingest errors to the caller instead of throwing from transport event listeners
  - `StreamConsumer.onStreamError` receives parse/validation failures from WebSocket and SSE listeners; transport closes on error
- ✅ Decode WebSocket Blob payloads as UTF-8 JSON text
  - Exported `decodeWebSocketPayload` awaits `Blob.text()`, plus string and `ArrayBuffer` paths
- ✅ Write test_should_reject_event_first_malformed_explode_and_second_init_on_websocket_and_sse
  - `should_reject_event_first_malformed_explode_and_second_init_on_websocket_and_sse` asserts event-first, malformed JSON, `explode`, and second init over WebSocket and SSE via `onStreamError`
- ✅ Write test_should_reject_connect_when_stream_url_invalid_or_endpoint_unreachable
  - `should_reject_connect_when_stream_url_invalid_or_endpoint_unreachable` covers invalid URL and refused `ws://127.0.0.1:1` (unsupported `ftp:` already tested)
- ✅ Write test_should_match_recorded_representative_jsonl_when_same_messages_arrive_live
  - Replays `showcase-representative.jsonl` one WebSocket frame per line; `onEvent` sequence `toEqual` `loadJsonlText` output
- ✅ Align plan §6, §7, and §8 with the WebSocket and SSE StreamConsumer tests
  - Plan §3 adds `onStreamError`; §6 integration sketch for live WebSocket replay; §7 unit sketches for connect, ingest errors, Blob decode, and live-vs-recorded; §8 maps acceptance rows to `tests/stream-consumer.test.ts` live transport suite
- ✅ Review round 2: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-1 StreamConsumer corrections against `src/stream.ts`, `tests/stream-consumer.test.ts`, plan §3/§5/§6/§7/§8, spec FR-8/FR-9 and acceptance live-vs-recorded, `npm test`, `npm run typecheck`, and `npm run lint`. `onStreamError` receives event-first, malformed, `explode`, and second-init failures on WebSocket and SSE with no uncaught listener exceptions; `decodeWebSocketPayload` returns UTF-8 text for string, `ArrayBuffer`, and `Blob`; live `binaryType: "blob"` frames dispatch init then event; representative WebSocket replay `toEqual`s the 14 recorded messages; invalid URL and refused `ws://127.0.0.1:1` reject `connect`; plan §3 adds `onStreamError` and §6/§7/§8 sketch the live tests; tests pass 80/80; typecheck and lint pass.
  - Found: live ingest errors are dropped when no `onStreamError` handler is registered, unlike `loadJsonlText` which throws. Plan §7 sketches refused WebSocket and SSE ports, but the connect test only refuses `ws://127.0.0.1:1`. Blob decode is asserted on `decodeWebSocketPayload` alone, not on `StreamConsumer.connect` dispatch. Plan §5 still lists only `StreamConsumer` from `src/stream.ts` even though `decodeWebSocketPayload` is exported.
- ✅ Surface live ingest errors when no onStreamError handler is registered
  - `getIngestError()` stores the latest live ingest failure when no `onStreamError` handler is registered; `should_surface_live_ingest_error_when_no_on_stream_error_registered` reads that stored error
- ✅ Cover refused SSE endpoint in the connect rejection test
  - `should_reject_connect_when_stream_url_invalid_or_endpoint_unreachable` adds `http://127.0.0.1:1/stream` → `EventSource failed to connect`
- ✅ Write test_should_dispatch_init_and_event_when_websocket_sends_blob_payloads
  - `should_dispatch_init_and_event_when_websocket_sends_blob_payloads` dispatches init and event over binary WebSocket frames with `binaryType: "blob"` and asserts `decodeWebSocketPayload` on the same init `Blob`
- ✅ List decodeWebSocketPayload in plan §5 stream.ts exports
  - Plan §5 module exports lists `decodeWebSocketPayload` alongside `StreamConsumer`
- ✅ Review round 3: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-2 StreamConsumer corrections against `src/stream.ts`, `tests/stream-consumer.test.ts`, plan §3/§5/§6/§7/§8, spec FR-8/FR-9 and acceptance live-vs-recorded, `npm test`, `npm run typecheck`, and `npm run lint`. Connect rejects refused SSE; plan §5 lists `decodeWebSocketPayload`; all-text and all-binary representative replays still match 14 recorded messages; live Blob init and event dispatch when both frames are binary; tests pass 82/82; typecheck and lint pass.
  - Found: each WebSocket message is decoded in an independent async task, so a binary `Blob` init followed by a text event is ingested out of order. Five mixed-frame trials dispatched nothing and reported `stream must start with init at line 1` then `stream must not contain a second init at line 2`. After the first ingest error the transport disconnects, but a later in-flight frame still runs and surfaces a second error. No-handler ingest errors use `void Promise.reject(err)`, which is an unhandled rejection rather than a `StreamConsumer` API. Plan §7/§8 omit the no-handler and live Blob dispatch tests and do not require ordered mixed-frame ingest.
- ✅ Serialize WebSocket payload decode and ingest in arrival order and ignore later frames after disconnect or ingest error
  - `enqueueWebSocketPayload` chains async decode/ingest; `liveIngestSuspended` drops frames after disconnect or ingest error; SSE `onmessage` respects the same flag
- ✅ Write test_should_dispatch_init_then_event_when_websocket_sends_blob_init_and_text_event
  - `should_dispatch_init_then_event_when_websocket_sends_blob_init_and_text_event` sends binary init then text event and asserts init then event order
- ✅ Replace void Promise.reject no-handler surfacing with a StreamConsumer-visible error path
  - `getIngestError()` stores the latest live ingest failure; `should_surface_live_ingest_error_when_no_on_stream_error_registered` reads it instead of unhandled rejection
- ✅ Align plan §7 and §8 with no-handler, live Blob dispatch, and ordered mixed-frame ingest tests
  - Plan §3 adds `getIngestError`; §7 sketches no-handler, mixed blob/text, blob-only, and post-error frame ignore tests; §8 maps live errors and ordered WebSocket ingest to `tests/stream-consumer.test.ts`
- ✅ Review round 4: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
  - Re-checked round-3 StreamConsumer corrections against `src/stream.ts`, `tests/stream-consumer.test.ts`, plan §3/§5/§6/§7/§8, spec FR-8/FR-9 and acceptance live-vs-recorded, `npm test`, `npm run typecheck`, and `npm run lint`. `enqueueWebSocketPayload` serializes decode and ingest; five mixed Blob-init/text-event trials and five text-init/Blob-event trials dispatched init then event; mixed Blob init then text malformed JSON dispatched only init and reported `malformed JSONL at line 2` once; later frames after ingest error are ignored; `getIngestError()` stores WebSocket and SSE failures when no `onStreamError` handler is registered; reconnect clears the stored error and dispatches a fresh init/event pair; plan §3/§7/§8 cover `getIngestError`, mixed-frame order, and post-error ignore; tests pass 84/84; typecheck and lint pass.
  - Found: no remaining StreamConsumer live-transport, ingest-order, error-surface, plan, or test mismatches for this section. The manual-review chain for this section terminates here.
- ✅ Commit: Stage all (`git add -A`) and explain in the commit that it's for StreamConsumer
  - Commit `455b5579`: `src/stream.ts`, `tests/stream-consumer.test.ts`, `package.json`/`package-lock.json` (`ws`, `eventsource`), plan §3/§5/§6/§7/§8, tasks through StreamConsumer review round 4: WebSocket/SSE `connect`, `onStreamError`, `getIngestError`, ordered WebSocket ingest, `decodeWebSocketPayload`; Vitest 84/84; typecheck and lint pass

### SceneRenderer and OverlayRenderer (plan 3)

- [ ] Implement free-2D world and deposit rendering
- [ ] Implement robot rendering with morphology (arms/legs)
- [ ] Implement object brandish and use rendering
- [ ] Implement catalog rendering for robot kinds, affordances, action kinds, and colony unit acts as manipulator poses, icons, or movement sequences
- [ ] Implement argument overlay and auto-generated rule-name annotations
- [ ] Run unit tests: relevant SceneRenderer test files
- [ ] Review round 1: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
- [ ] Commit: Stage all (`git add -A`) and explain in the commit that it's for SceneRenderer and OverlayRenderer

### PlaybackController (plan 3)

- [ ] Implement play, pause, step, and variable speed
- [ ] Implement side-by-side comparison
- [ ] Run unit tests: relevant PlaybackController test files
- [ ] Review round 1: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
- [ ] Commit: Stage all (`git add -A`) and explain in the commit that it's for PlaybackController

### Configuration and entry (plan 1)

- [ ] Wire strict TypeScript and ESLint configuration
- [ ] Add browser entry point and local static serving setup
- [ ] Review round 1: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
- [ ] Commit: Stage all (`git add -A`) and explain in the commit that it's for configuration

### Rust-side stream emission (plan 1, 4)

- [ ] Add local WebSocket or SSE listener to the ae binary
- [ ] Emit InitMessage then EventMessage sequence matching the schema
- [ ] Ensure all representable elements (land, morphology, objects, and the 68 catalog representations) are present in the stream
- [ ] Review round 1: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
- [ ] Commit: Stage all (`git add -A`) and explain in the commit that it's for Rust-side stream emission

### Exporter and integration (plan 4, 5)

- [ ] Implement JSONL export and video/GIF capture
- [ ] Connect components in main browser flow
- [ ] Run unit tests before any live local run
- [ ] Review round 1: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
- [ ] Commit: Stage all (`git add -A`) and explain in the commit that it's for exporter and integration

---

## Deliverables

### How to use

- ✅ Windows laptop + Edge browser run instructions are in the branch `README.md`
  - Include rustup install, clone, `cargo build --release` in the rust directory, running `.\target\release\ae.exe sim --showcase`, and the intended future workflow of starting `ae` with a local WebSocket or SSE listener then opening the visualizer in Edge against `localhost`

---

## Bug Fixing

- [ ] Create pull request
- [ ] Resolve all merge conflicts and Cursor BugBot conversations on the PR page

---

## Acceptance verification (spec 5)

- [ ] Showcase run visualizes in near real-time with all robots and key events visible (spec 5)
- [ ] Dispute resolution reason is understandable from the visual + overlay alone (spec 5)
- [ ] User can pause, step, and compare two variants (spec 5)
- [ ] Exported clip is reproducible from the original seed (spec 5)
- [ ] All representable elements implied by the event stream are shown (spec 5)
- [ ] Each robot kind, affordance type, action kind, and colony unit act appears with its own manipulator, icon, or movement representation (spec 5, FR-10)
- [ ] Same seed and options produce identical sequences live or from JSONL (spec 5)
- [ ] Windows + Edge run instructions in README.md are accurate and complete

