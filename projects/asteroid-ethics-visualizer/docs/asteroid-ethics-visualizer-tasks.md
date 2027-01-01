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

- [ ] Write test_should_render_all_robots_and_deposits_when_showcase_jsonl_loaded
- [ ] Write test_should_show_argument_overlay_when_argument_present
- [ ] Write test_should_support_side_by_side_when_two_streams_compared
- [ ] Write test_should_fail_gracefully_when_malformed_jsonl
- [ ] Review round 1: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
- [ ] Commit: Stage all (`git add -A`) and explain in the commit that it's for integration tests

---

## Implementation (plan 1–5)

### Data models (plan 2)

- [ ] Implement ActionKind closed union
- [ ] Implement InitMessage and EventMessage types
- [ ] Implement RobotMorphology and ObjectUse
- [ ] Review round 1: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
- [ ] Commit: Stage all (`git add -A`) and explain in the commit that it's for data models

### StreamConsumer (plan 3)

- [ ] Implement WebSocket connect and event dispatch
- [ ] Implement SSE fallback
- [ ] Implement JSONL file load
- [ ] Run unit tests: relevant StreamConsumer test files
- [ ] Review round 1: suggest corrections to prevent triggering the Cursor Bugbot
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
- [ ] Commit: Stage all (`git add -A`) and explain in the commit that it's for StreamConsumer

### SceneRenderer and OverlayRenderer (plan 3)

- [ ] Implement free-2D world and deposit rendering
- [ ] Implement robot rendering with morphology (arms/legs)
- [ ] Implement object brandish and use rendering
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
- [ ] Ensure all representable elements (land, morphology, objects) are present in the stream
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
- [ ] Same seed and options produce identical sequences live or from JSONL (spec 5)
- [ ] Windows + Edge run instructions in README.md are accurate and complete

