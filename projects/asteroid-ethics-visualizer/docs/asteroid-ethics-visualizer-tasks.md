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
- ✅ Add Windows laptop + Edge browser run instructions to the new branch's README.md
  - Include rustup install, clone, `cargo build --release` in the rust directory, running `.\target\release\ae.exe sim --showcase`, and the intended future workflow of starting `ae` with a local WebSocket or SSE listener then opening the visualizer in Edge against `localhost`
- [ ] Commit: Stage all (`git add -A`) and explain in the commit that it's for docs and branch setup
- [ ] Publish the branch to remote

---

## Testing (plan 6, 7)

### Fixtures and setup (plan 7)

- [ ] Create fixture JSONL files for a showcase run (init message + representative events including land, morphology, brandished and used objects)
- [ ] Create fixture for a side-by-side `--vs` comparison pair
- [ ] Review round 1: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
- [ ] Commit: Stage all (`git add -A`) and explain in the commit that it's for test fixtures

### Unit tests — StreamConsumer (plan 7)

- [ ] Write test_should_parse_init_message_when_valid_json
- [ ] Write test_should_reject_unknown_action_kind_when_invalid
- [ ] Write test_should_expose_morphology_flags_when_present
- [ ] Write test_should_handle_missing_optional_argument_when_absent
- [ ] Review round 1: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
- [ ] Commit: Stage all (`git add -A`) and explain in the commit that it's for unit tests for StreamConsumer

### Unit tests — PlaybackController (plan 7)

- [ ] Write test_should_advance_step_when_step_forward
- [ ] Write test_should_hold_position_when_paused
- [ ] Write test_should_change_speed_when_set_speed_called
- [ ] Write test_should_reject_negative_speed_when_invalid
- [ ] Review round 1: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
- [ ] Commit: Stage all (`git add -A`) and explain in the commit that it's for unit tests for PlaybackController

### Unit tests — SceneRenderer (plan 7)

- [ ] Write test_should_render_robots_with_morphology_when_flags_set
- [ ] Write test_should_render_brandished_object_when_kind_brandished
- [ ] Write test_should_render_used_object_when_kind_used
- [ ] Write test_should_omit_object_when_not_present_in_event
- [ ] Review round 1: suggest additional tests (and corrections to prevent triggering the Cursor Bugbot)
  - Review-chain rule: finish all pending corrections and re-evaluation before this review. If the review yields any new tasks, add each as a pending checklist item and append another pending Review round after them, before the commit. Repeat this rule for every review round.
  - Termination gate: only a review that itself yields zero new tasks ends the chain. Each round's sub-bullet records what was re-checked and what was found. Completion of correction tasks alone does not end the chain — only the round that finds nothing new does, and its sub-bullet must say so explicitly, e.g. "The manual-review chain for this section terminates here." Do not proceed to the commit task while the chain remains open.
  - Tasks-list fixes: do not add pending tasks to fix the tasks list itself (wrong order, unclear wording, missing sub-bullets). Fix the tasks list yourself during the review. Add pending tasks only for work on the code, tests, or docs.
- [ ] Commit: Stage all (`git add -A`) and explain in the commit that it's for unit tests for SceneRenderer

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
