import { execSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import {
  ACTION_KINDS,
  AFFORDANCE_KINDS,
  COLONY_ACTS,
  expectedCatalogIds,
  FULL_CATALOG,
  ROBOT_KINDS,
} from "./catalog.ts";
import { StreamConsumer } from "./stream.ts";
import type { EventMessage, InitMessage, StreamMessage } from "./types.ts";
import { VisualizerState } from "./visualizer.ts";

export const DEFAULT_COLONY_TURNS = 150;

/** Colony acts that must carry an `argument` overlay (FR-3). */
export const COLONY_ARGUMENTATION_ACTS: readonly string[] = [
  "Speaks",
  "Asks",
  "Accuses",
  "Cuts",
  "Wills",
  "Joins",
  "Quits",
  "Hires",
  "Adopts",
  "Pardons",
];

/** Colony acts that must appear somewhere in the union of all matrix runs. */
export const MATRIX_REQUIRED_COLONY_ACTS: readonly string[] = [
  "Leaves",
  "Aims",
  "StandsDown",
  "Refuses",
  "Hands",
  "Abandons",
  "Harms",
  "Sends",
];

const COLONY_TILE_ORE_DEPOSIT_ID = /^deposit-ore-\d+-\d+$/;

/** Colony init deposit for ore/cells left on a map tile (`deposit-ore-{x}-{y}`), not showcase `deposit-ore-N`. */
export function isColonyTileOreDepositId(id: string): boolean {
  return COLONY_TILE_ORE_DEPOSIT_ID.test(id);
}

/** Actor named in colony log text for deposit snapshots (not always the first token). */
export function logActorFromColonyDepositText(text: string): string | undefined {
  const trimmed = text.trim();
  if (trimmed.startsWith("world wears ") || trimmed.startsWith("world revives ")) {
    return trimmed.split(/\s+/)[2];
  }
  if (trimmed.includes(" runs down")) {
    return trimmed.split(/\s+/)[0];
  }
  const first = trimmed.split(/\s+/)[0];
  return first === undefined || first.length === 0 ? undefined : first;
}

function depositSnapshotCatalogMatches(message: EventMessage): boolean {
  const expected = expectedCatalogIds(
    message.robotKind,
    message.action,
    message.affordances,
    message.colonyAct,
  );
  const actual = message.catalogIds.slice().sort();
  const want = [...expected].sort();
  return want.length === actual.length && want.every((id, index) => id === actual[index]);
}

export function collectDepositSnapshotViolations(
  run: InventoryRun,
  message: EventMessage,
): string[] {
  if (!run.id.startsWith("colony-") || message.depositSnapshot !== true) {
    return [];
  }
  const violations: string[] = [];
  const actor = message.robotIds[0];
  const logActor = logActorFromColonyDepositText(message.text);
  if (logActor !== undefined && actor !== logActor) {
    violations.push(
      `${run.id}: deposit snapshot robotIds ${String(actor)} != log actor ${logActor} (${message.text})`,
    );
  }
  if (actor === "Ada" && logActor !== undefined && logActor !== "Ada") {
    violations.push(`${run.id}: deposit snapshot must not name Ada for ${message.text}`);
  }
  if (!depositSnapshotCatalogMatches(message)) {
    violations.push(`${run.id}: deposit snapshot catalogIds mismatch (${message.text})`);
  }
  return violations;
}

export function simShowcaseOptions(seed: number, preempt: boolean): string {
  return preempt
    ? `--showcase --seed ${seed} --preempt first`
    : `--showcase --seed ${seed}`;
}

export function colonyStreamOptions(seed: number): string {
  return `--colony --seed ${seed}`;
}

export interface InventoryRun {
  readonly id: string;
  readonly fixture: string;
  /** Finished showcase runs must end with a final verdict on the last event. */
  readonly expectShowcaseFinalOutcome: boolean;
  /** Finished colony runs must end with a final verdict on the last event. */
  readonly expectColonyFinalOutcome?: boolean;
  readonly showcaseHoldings?: { readonly seed: number; readonly preempt: boolean };
  readonly colonyPlain?: { readonly seed: number; readonly turns: number };
  readonly liveSynth?: {
    readonly kind: "showcase" | "colony";
    readonly seed: number;
    readonly preempt?: boolean;
    readonly turns?: number;
  };
}

export const INVENTORY_RUN_MATRIX: readonly InventoryRun[] = [
  {
    id: "showcase-seed-7",
    fixture: "showcase.jsonl",
    expectShowcaseFinalOutcome: true,
    showcaseHoldings: { seed: 7, preempt: false },
    liveSynth: { kind: "showcase", seed: 7, preempt: false },
  },
  {
    id: "showcase-seed-7-preempt",
    fixture: "showcase-vs-preempt-first.jsonl",
    expectShowcaseFinalOutcome: true,
    showcaseHoldings: { seed: 7, preempt: true },
    liveSynth: { kind: "showcase", seed: 7, preempt: true },
  },
  {
    id: "showcase-seed-1",
    fixture: "showcase-seed-1.jsonl",
    expectShowcaseFinalOutcome: true,
    showcaseHoldings: { seed: 1, preempt: false },
    liveSynth: { kind: "showcase", seed: 1, preempt: false },
  },
  {
    id: "showcase-seed-42",
    fixture: "showcase-live-seed-42.jsonl",
    expectShowcaseFinalOutcome: true,
    showcaseHoldings: { seed: 42, preempt: false },
    liveSynth: { kind: "showcase", seed: 42, preempt: false },
  },
  {
    id: "showcase-seed-42-preempt",
    fixture: "showcase-live-seed-42-preempt-first.jsonl",
    expectShowcaseFinalOutcome: true,
    showcaseHoldings: { seed: 42, preempt: true },
    liveSynth: { kind: "showcase", seed: 42, preempt: true },
  },
  {
    id: "colony-seed-7",
    fixture: "colony-live-seed-7.jsonl",
    expectShowcaseFinalOutcome: false,
    expectColonyFinalOutcome: true,
    colonyPlain: { seed: 7, turns: DEFAULT_COLONY_TURNS },
    liveSynth: { kind: "colony", seed: 7, turns: DEFAULT_COLONY_TURNS },
  },
  {
    id: "colony-seed-9",
    fixture: "colony-live-seed-9.jsonl",
    expectShowcaseFinalOutcome: false,
    expectColonyFinalOutcome: true,
    colonyPlain: { seed: 9, turns: DEFAULT_COLONY_TURNS },
    liveSynth: { kind: "colony", seed: 9, turns: DEFAULT_COLONY_TURNS },
  },
  {
    id: "colony-seed-47",
    fixture: "colony-live-seed-47.jsonl",
    expectShowcaseFinalOutcome: false,
    expectColonyFinalOutcome: true,
    colonyPlain: { seed: 47, turns: 200 },
    liveSynth: { kind: "colony", seed: 47, turns: 200 },
  },
  {
    id: "colony-seed-57",
    fixture: "colony-live-seed-57.jsonl",
    expectShowcaseFinalOutcome: false,
    expectColonyFinalOutcome: true,
    colonyPlain: { seed: 57, turns: 200 },
    liveSynth: { kind: "colony", seed: 57, turns: 200 },
  },
  {
    id: "colony-seed-99",
    fixture: "colony-live-seed-99.jsonl",
    expectShowcaseFinalOutcome: false,
    expectColonyFinalOutcome: true,
    colonyPlain: { seed: 99, turns: DEFAULT_COLONY_TURNS },
    liveSynth: { kind: "colony", seed: 99, turns: DEFAULT_COLONY_TURNS },
  },
];

const PLACEABLE_OBJECT_ID = /^(drill|ore)-(.+)$/;

export function robotIdFromObjectId(objectId: string): string | undefined {
  const match = PLACEABLE_OBJECT_ID.exec(objectId);
  return match?.[2];
}

export function isPlaceableObjectId(objectId: string): boolean {
  return PLACEABLE_OBJECT_ID.test(objectId);
}

function initRobotIds(init: InitMessage): Set<string> {
  return new Set(init.robots.map((robot) => robot.id));
}

function depositIds(init: InitMessage): Set<string> {
  return new Set(init.deposits.map((deposit) => deposit.id));
}

function usesTileDepositIds(text: string): string[] {
  const match = /uses (\d+),(\d+)/.exec(text);
  if (!match) {
    return [];
  }
  const x = match[1];
  const y = match[2];
  return [`vein-${x}-${y}`, `plot-${x}-${y}`];
}

export function needsArgumentation(event: EventMessage): boolean {
  if (event.colonyAct !== undefined && COLONY_ARGUMENTATION_ACTS.includes(event.colonyAct)) {
    return true;
  }
  return event.action === "propose" && event.colonyAct === undefined;
}

function assertMapKeysOnCrew(
  runId: string,
  crew: Set<string>,
  map: Record<string, unknown> | undefined,
  label: string,
  text: string,
): string[] {
  if (map === undefined) {
    return [];
  }
  const violations: string[] = [];
  for (const key of Object.keys(map)) {
    if (!crew.has(key)) {
      violations.push(`${runId}: ${label} key ${key} not on init (${text})`);
    }
  }
  return violations;
}

export interface ObservedInventory {
  readonly actions: Set<string>;
  readonly colonyActs: Set<string>;
  readonly objectIds: Set<string>;
  readonly depositIds: Set<string>;
  readonly robotIds: Set<string>;
  readonly catalogIds: Set<string>;
}

export function collectObservedInventory(messages: readonly StreamMessage[]): ObservedInventory {
  const actions = new Set<string>();
  const colonyActs = new Set<string>();
  const objectIds = new Set<string>();
  const depositIdsSeen = new Set<string>();
  const robotIds = new Set<string>();
  const catalogIds = new Set<string>();

  for (const message of messages) {
    if (message.type === "init") {
      for (const deposit of message.deposits) {
        depositIdsSeen.add(deposit.id);
      }
      for (const robot of message.robots) {
        robotIds.add(robot.id);
      }
      for (const entry of message.sceneObjects) {
        catalogIds.add(entry.id);
      }
      continue;
    }
    actions.add(message.action);
    if (message.colonyAct !== undefined) {
      colonyActs.add(message.colonyAct);
    }
    for (const id of message.robotIds) {
      robotIds.add(id);
    }
    for (const object of message.objects) {
      objectIds.add(object.id);
    }
    for (const id of message.catalogIds) {
      catalogIds.add(id);
    }
    if (message.deposits !== undefined) {
      for (const deposit of message.deposits) {
        depositIdsSeen.add(deposit.id);
      }
    }
  }

  return {
    actions,
    colonyActs,
    objectIds,
    depositIds: depositIdsSeen,
    robotIds,
    catalogIds,
  };
}

export function inventoryFingerprint(
  messages: readonly StreamMessage[],
  observed: ObservedInventory,
): string {
  const last = messages.at(-1);
  const holdingsSnap =
    last?.type === "event"
      ? Object.entries(last.holdings)
          .map(([id, entry]) => `${id}:${entry.ore}`)
          .sort()
          .join(",")
      : "";
  return JSON.stringify({
    n: messages.length,
    actions: [...observed.actions].sort(),
    colonyActs: [...observed.colonyActs].sort(),
    objectIds: [...observed.objectIds].sort(),
    depositIds: [...observed.depositIds].sort(),
    robotIds: [...observed.robotIds].sort(),
    catalogIds: [...observed.catalogIds].sort(),
    holdingsSnap,
  });
}

export interface CoverageHoles {
  readonly actions: readonly string[];
  readonly colonyActs: readonly string[];
}

export function coverageHoles(observed: ObservedInventory): CoverageHoles {
  const actions = ACTION_KINDS.filter((action) => !observed.actions.has(action));
  const colonyActs = COLONY_ACTS.filter((act) => !observed.colonyActs.has(act));
  return { actions, colonyActs };
}

export interface InventoryDiagnostics {
  readonly fingerprint: string;
  readonly liveFingerprint: string | undefined;
  readonly liveRecordedMatch: boolean;
  readonly liveInitMatch: boolean;
  readonly coverageHoles: CoverageHoles;
  readonly distinct: {
    readonly actions: readonly string[];
    readonly colonyActs: readonly string[];
    readonly objectIds: readonly string[];
    readonly depositIds: readonly string[];
    readonly robotIds: readonly string[];
    readonly catalogIds: readonly string[];
  };
  readonly showcaseHoldingMismatches: readonly string[];
  readonly colonyPlainActorsMissing: readonly string[];
}

function rustRootFromFixtures(fixturesDir: string): string {
  return join(fixturesDir, "..", "..", "..", "rust");
}

interface SnapshotJson {
  seed?: number;
  options?: string;
  holdings?: Record<string, number>;
  actors?: string[];
  lineCount?: number;
  actions?: string[];
  colonyActs?: string[];
  objectIds?: string[];
  depositIds?: string[];
  robotIds?: string[];
  catalogIds?: string[];
}

const snapshotCache = new Map<string, SnapshotJson>();

function inventorySnapshotBinary(rustRoot: string): string | undefined {
  const candidates = [
    join(rustRoot, "target", "release", "inventory_snapshot.exe"),
    join(rustRoot, "target", "release", "inventory_snapshot"),
    join(rustRoot, "target", "debug", "inventory_snapshot.exe"),
    join(rustRoot, "target", "debug", "inventory_snapshot"),
  ];
  for (const path of candidates) {
    if (existsSync(path)) {
      return path;
    }
  }
  return undefined;
}

function runInventorySnapshot(fixturesDir: string, args: string[]): SnapshotJson {
  const key = args.join(" ");
  const cached = snapshotCache.get(key);
  if (cached !== undefined) {
    return cached;
  }
  const rustRoot = rustRootFromFixtures(fixturesDir);
  const bin = inventorySnapshotBinary(rustRoot);
  const out =
    bin === undefined
      ? execSync(`cargo run -q --bin inventory_snapshot -- ${args.join(" ")}`, {
          cwd: rustRoot,
          encoding: "utf8",
          maxBuffer: 100_000_000,
        })
      : execSync(`"${bin}" ${args.join(" ")}`, {
          cwd: rustRoot,
          encoding: "utf8",
          maxBuffer: 100_000_000,
        });
  const parsed = JSON.parse(out.trim()) as SnapshotJson;
  snapshotCache.set(key, parsed);
  return parsed;
}

/** Prebuild the Rust probe binary for faster Vitest and `npm run inventory`. */
export function ensureInventorySnapshotBuilt(fixturesDir = defaultFixturesDir()): void {
  const rustRoot = rustRootFromFixtures(fixturesDir);
  if (inventorySnapshotBinary(rustRoot) !== undefined) {
    return;
  }
  execSync("cargo build -q --bin inventory_snapshot", {
    cwd: rustRoot,
    encoding: "utf8",
    maxBuffer: 10_000_000,
  });
}

function liveSynthFingerprint(fixturesDir: string, live: InventoryRun["liveSynth"]): string | undefined {
  if (live === undefined) {
    return undefined;
  }
  const snap =
    live.kind === "showcase"
      ? runInventorySnapshot(fixturesDir, [
          "fingerprint-showcase",
          String(live.seed),
          live.preempt === true ? "true" : "false",
        ])
      : runInventorySnapshot(fixturesDir, [
          "fingerprint-colony",
          String(live.seed),
          String(live.turns ?? DEFAULT_COLONY_TURNS),
        ]);
  return JSON.stringify({
    n: snap.lineCount,
    actions: [...(snap.actions ?? [])].sort(),
    colonyActs: [...(snap.colonyActs ?? [])].sort(),
    objectIds: [...(snap.objectIds ?? [])].sort(),
    depositIds: [...(snap.depositIds ?? [])].sort(),
    robotIds: [...(snap.robotIds ?? [])].sort(),
    catalogIds: [...(snap.catalogIds ?? [])].sort(),
  });
}

export function buildInventoryDiagnostics(
  fixturesDir: string,
  run: InventoryRun,
  messages: readonly StreamMessage[],
  observed: ObservedInventory,
): InventoryDiagnostics {
  const fingerprint = inventoryFingerprint(messages, observed);
  const liveFingerprint = liveSynthFingerprint(fixturesDir, run.liveSynth);

  // Live synth fingerprint omits holdingsSnap; compare catalog slices only.
  const recordedCore = JSON.stringify({
    n: messages.length,
    actions: [...observed.actions].sort(),
    colonyActs: [...observed.colonyActs].sort(),
    objectIds: [...observed.objectIds].sort(),
    depositIds: [...observed.depositIds].sort(),
    robotIds: [...observed.robotIds].sort(),
    catalogIds: [...observed.catalogIds].sort(),
  });
  const liveRecordedCoreMatch =
    liveFingerprint === undefined || liveFingerprint === recordedCore;

  let liveInitMatch = true;
  const recordedInit = messages.find((m): m is InitMessage => m.type === "init");
  if (recordedInit !== undefined && run.liveSynth !== undefined) {
    const liveInit =
      run.liveSynth.kind === "showcase"
        ? runInventorySnapshot(fixturesDir, [
            "showcase-init",
            String(run.liveSynth.seed),
            run.liveSynth.preempt === true ? "true" : "false",
          ])
        : runInventorySnapshot(fixturesDir, [
            "colony-init",
            String(run.liveSynth.seed),
            String(run.liveSynth.turns ?? DEFAULT_COLONY_TURNS),
          ]);
    if (
      liveInit.seed !== recordedInit.seed ||
      liveInit.options !== recordedInit.options
    ) {
      liveInitMatch = false;
    }
  }

  const showcaseHoldingMismatches: string[] = [];
  if (run.showcaseHoldings !== undefined) {
    const snap = runInventorySnapshot(fixturesDir, [
      "showcase-holdings",
      String(run.showcaseHoldings.seed),
      run.showcaseHoldings.preempt ? "true" : "false",
    ]);
    const expected = snap.holdings ?? {};
    const last = messages.at(-1);
    if (last?.type === "event") {
      for (const [id, ore] of Object.entries(expected)) {
        const got = last.holdings[id]?.ore;
        if (got === undefined || Math.abs(got - ore) > 0.001) {
          showcaseHoldingMismatches.push(`${id}: plain ${ore} vs stream ${String(got)}`);
        }
      }
    }
  }

  const colonyPlainActorsMissing: string[] = [];
  if (run.colonyPlain !== undefined) {
    const snap = runInventorySnapshot(fixturesDir, [
      "colony-plain-actors",
      String(run.colonyPlain.seed),
      String(run.colonyPlain.turns),
    ]);
    const plain = new Set(snap.actors ?? []);
    const streamActors = new Set(
      messages
        .filter((message): message is EventMessage => message.type === "event")
        .flatMap((message) => message.robotIds),
    );
    for (const actor of plain) {
      if (!streamActors.has(actor)) {
        colonyPlainActorsMissing.push(actor);
      }
    }
  }

  const holes = coverageHoles(observed);

  return {
    fingerprint,
    liveFingerprint,
    liveRecordedMatch: liveRecordedCoreMatch,
    liveInitMatch,
    coverageHoles: holes,
    distinct: {
      actions: [...observed.actions].sort(),
      colonyActs: [...observed.colonyActs].sort(),
      objectIds: [...observed.objectIds].sort(),
      depositIds: [...observed.depositIds].sort(),
      robotIds: [...observed.robotIds].sort(),
      catalogIds: [...observed.catalogIds].sort(),
    },
    showcaseHoldingMismatches,
    colonyPlainActorsMissing,
  };
}

export function collectInventoryViolations(
  run: InventoryRun,
  messages: readonly StreamMessage[],
  diagnostics?: InventoryDiagnostics,
): string[] {
  const violations: string[] = [];
  const init = messages.find((message): message is InitMessage => message.type === "init");
  if (init === undefined) {
    return [`${run.id}: stream missing init`];
  }

  const crew = initRobotIds(init);
  const deposits = depositIds(init);
  const state = new VisualizerState();

  for (const message of messages) {
    if (message.type === "init") {
      try {
        state.apply(message);
      } catch (error) {
        violations.push(
          `${run.id}: VisualizerState failed on init: ${error instanceof Error ? error.message : String(error)}`,
        );
      }
      continue;
    }

    for (const objectId of message.objects.map((object) => object.id)) {
      if (!isPlaceableObjectId(objectId)) {
        violations.push(`${run.id}: unplaceable object id ${objectId} (${message.text})`);
        continue;
      }
      const owner = robotIdFromObjectId(objectId);
      if (owner === undefined || !crew.has(owner)) {
        violations.push(
          `${run.id}: object ${objectId} names robot not on init (${message.text})`,
        );
      }
    }

    if (message.depositSnapshot !== true) {
      for (const actor of message.robotIds) {
        if (!crew.has(actor)) {
          violations.push(`${run.id}: robotIds ${actor} not on init (${message.text})`);
        }
      }
    }

    violations.push(
      ...assertMapKeysOnCrew(run.id, crew, message.positions, "positions", message.text),
    );
    violations.push(
      ...assertMapKeysOnCrew(run.id, crew, message.statuses, "statuses", message.text),
    );
    violations.push(
      ...assertMapKeysOnCrew(run.id, crew, message.holdings, "holdings", message.text),
    );

    if (needsArgumentation(message) && message.argument === undefined) {
      violations.push(`${run.id}: missing argument on ${message.text}`);
    }

    if (message.colonyAct === "Uses") {
      const candidates = usesTileDepositIds(message.text);
      if (
        candidates.length > 0 &&
        !candidates.some((id) => deposits.has(id))
      ) {
        violations.push(`${run.id}: Uses tile missing on init (${message.text})`);
      }
    }

    if (run.id.startsWith("colony-") && message.deposits === undefined) {
      violations.push(`${run.id}: colony event missing deposits (${message.text})`);
    }

    if (message.type === "event") {
      violations.push(...collectDepositSnapshotViolations(run, message));
    }

    try {
      state.apply(message);
    } catch (error) {
      violations.push(
        `${run.id}: VisualizerState failed on event: ${error instanceof Error ? error.message : String(error)}`,
      );
    }
  }

  if (run.expectShowcaseFinalOutcome) {
    const last = messages[messages.length - 1];
    if (last?.type !== "event" || last.outcome?.kind !== "final") {
      violations.push(`${run.id}: last event missing final outcome`);
    }
  }

  if (run.expectColonyFinalOutcome === true) {
    const last = messages[messages.length - 1];
    if (last?.type !== "event" || last.outcome?.kind !== "final") {
      violations.push(`${run.id}: last colony event missing final outcome`);
    }
  }

  if (run.id.startsWith("colony-")) {
    if (![...deposits].some((id) => id.startsWith("vein-"))) {
      violations.push(`${run.id}: init missing vein-* deposits`);
    }
  }

  if (diagnostics === undefined) {
    return violations;
  }
  const diag = diagnostics;

  for (const actor of diag.colonyPlainActorsMissing) {
    violations.push(`${run.id}: colony --plain actor ${actor} missing from stream`);
  }
  for (const mismatch of diag.showcaseHoldingMismatches) {
    violations.push(`${run.id}: showcase holding mismatch ${mismatch}`);
  }
  if (!diag.liveRecordedMatch) {
    violations.push(`${run.id}: live synthesized inventory differs from recorded fixture`);
  }
  if (!diag.liveInitMatch) {
    violations.push(`${run.id}: live versus recorded init seed or options differ`);
  }

  return violations;
}

export function collectMatrixCoverageViolations(
  reports: readonly InventoryJoinReport[],
): string[] {
  const colonyActs = new Set<string>();
  let hasColonyTileOreDeposit = false;
  for (const report of reports) {
    if (!report.run.id.startsWith("colony-")) {
      continue;
    }
    for (const act of report.observed.colonyActs) {
      colonyActs.add(act);
    }
    for (const id of report.observed.depositIds) {
      if (isColonyTileOreDepositId(id)) {
        hasColonyTileOreDeposit = true;
      }
    }
  }
  const violations: string[] = [];
  for (const act of MATRIX_REQUIRED_COLONY_ACTS) {
    if (!colonyActs.has(act)) {
      violations.push(`matrix coverage: colony act ${act} never observed`);
    }
  }
  if (!hasColonyTileOreDeposit) {
    violations.push("matrix coverage: no colony deposit-ore-{x}-{y} tile pile observed");
  }
  return violations;
}

export function loadInventoryRun(
  fixturesDir: string,
  run: InventoryRun,
): StreamMessage[] {
  const text = readFileSync(join(fixturesDir, run.fixture), "utf8");
  const consumer = new StreamConsumer();
  return consumer.loadJsonlText(text);
}

export interface InventoryJoinReport {
  readonly run: InventoryRun;
  readonly violations: readonly string[];
  readonly observed: ObservedInventory;
  readonly diagnostics: InventoryDiagnostics;
}

export function buildInventoryJoinReport(
  fixturesDir: string,
  run: InventoryRun,
): InventoryJoinReport {
  const messages = loadInventoryRun(fixturesDir, run);
  const observed = collectObservedInventory(messages);
  const diagnostics = buildInventoryDiagnostics(fixturesDir, run, messages, observed);
  return {
    run,
    violations: collectInventoryViolations(run, messages, diagnostics),
    observed,
    diagnostics,
  };
}

function printSorted(label: string, values: readonly string[]): void {
  if (values.length === 0) {
    console.log(`  ${label}: (none)`);
    return;
  }
  console.log(`  ${label} (${values.length}): ${values.join(", ")}`);
}

export function printInventoryJoin(reports: readonly InventoryJoinReport[]): void {
  const specLine = `spec: ${ROBOT_KINDS.length} robot kinds, ${AFFORDANCE_KINDS.length} affordances, ${ACTION_KINDS.length} actions, ${COLONY_ACTS.length} colony acts, ${FULL_CATALOG.length} catalog entries`;
  const consumerLine =
    "consumer: parse closed unions; render places drill-* and ore-* only; VisualizerState.apply is render gate";
  const emitterLine =
    "emitter: rust showcase_stream + colony_play + stream (drill-* / ore-* objects, colony veins, propose arguments)";

  console.log("asteroid-ethics-visualizer contract inventory join");
  console.log(specLine);
  console.log(emitterLine);
  console.log(consumerLine);
  console.log("");

  let failed = 0;
  for (const report of reports) {
    const { run, violations, observed, diagnostics } = report;
    console.log(`run ${run.id} (${run.fixture})`);
    console.log(
      `  observed counts: ${observed.actions.size} actions, ${observed.colonyActs.size} colony acts, ${observed.objectIds.size} object ids, ${observed.depositIds.size} deposit ids, ${observed.robotIds.size} robot ids`,
    );
    printSorted("distinct actions", diagnostics.distinct.actions);
    printSorted("distinct colony acts", diagnostics.distinct.colonyActs);
    printSorted("distinct object ids", diagnostics.distinct.objectIds);
    printSorted("distinct deposit ids", diagnostics.distinct.depositIds);
    printSorted("distinct robot ids", diagnostics.distinct.robotIds);
    printSorted("distinct catalog ids", diagnostics.distinct.catalogIds);
    if (diagnostics.coverageHoles.actions.length > 0) {
      printSorted("coverage holes (actions)", diagnostics.coverageHoles.actions);
    }
    if (diagnostics.coverageHoles.colonyActs.length > 0) {
      printSorted("coverage holes (colony acts)", diagnostics.coverageHoles.colonyActs);
    }
    if (diagnostics.liveFingerprint !== undefined) {
      console.log(
        `  live vs recorded inventory: ${diagnostics.liveRecordedMatch ? "same distinct sets" : "MISMATCH"}`,
      );
      console.log(
        `  live vs recorded init: ${diagnostics.liveInitMatch ? "seed and options match" : "MISMATCH"}`,
      );
    }
    if (diagnostics.showcaseHoldingMismatches.length > 0) {
      for (const line of diagnostics.showcaseHoldingMismatches) {
        console.log(`  showcase --plain holding mismatch: ${line}`);
      }
    }
    if (diagnostics.colonyPlainActorsMissing.length > 0) {
      printSorted("colony --plain actors missing from stream", diagnostics.colonyPlainActorsMissing);
    }
    if (violations.length === 0) {
      console.log("  join: ok");
    } else {
      failed += violations.length;
      console.log(`  join: ${violations.length} mismatch(es)`);
      for (const violation of violations) {
        console.log(`    - ${violation}`);
      }
    }
    console.log("");
  }

  const matrixViolations = collectMatrixCoverageViolations(reports);
  if (matrixViolations.length > 0) {
    console.log("matrix coverage");
    for (const violation of matrixViolations) {
      console.log(`  - ${violation}`);
      failed += 1;
    }
    console.log("");
  }

  if (failed > 0) {
    console.error(`inventory join failed: ${failed} violation(s)`);
    process.exitCode = 1;
  } else {
    console.log("inventory join passed for run matrix");
  }
}

export function defaultFixturesDir(): string {
  return join(dirname(fileURLToPath(import.meta.url)), "..", "fixtures");
}

export function runInventoryHarness(fixturesDir = defaultFixturesDir()): InventoryJoinReport[] {
  return INVENTORY_RUN_MATRIX.map((run) => buildInventoryJoinReport(fixturesDir, run));
}