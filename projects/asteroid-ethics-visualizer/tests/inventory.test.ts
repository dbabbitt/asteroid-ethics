import { beforeAll, describe, expect, it } from "vitest";
import {
  buildInventoryJoinReport,
  collectInventoryViolations,
  collectDepositSnapshotViolations,
  collectMatrixCoverageViolations,
  defaultFixturesDir,
  ensureInventorySnapshotBuilt,
  INVENTORY_RUN_MATRIX,
  isColonyTileOreDepositId,
  isPlaceableObjectId,
  loadInventoryRun,
  logActorFromColonyDepositText,
  robotIdFromObjectId,
} from "../src/inventory.ts";
import type { EventMessage, StreamMessage } from "../src/types.ts";
import { VisualizerState } from "../src/visualizer.ts";

const fixturesDir = defaultFixturesDir();

function hasDeposit(state: VisualizerState, id: string): boolean {
  return state.sceneRenderer.getDeposits().some((deposit) => deposit.id === id);
}

function applySequentiallyUntil(
  state: VisualizerState,
  messages: readonly StreamMessage[],
  stopWhen: (event: EventMessage) => boolean,
): void {
  for (const message of messages) {
    if (message.type === "event" && stopWhen(message)) {
      return;
    }
    state.apply(message);
  }
}

describe("contract inventory join", () => {
  beforeAll(() => {
    ensureInventorySnapshotBuilt(fixturesDir);
  }, 120_000);

  it("should_pass_inventory_join_for_every_run_matrix_fixture", () => {
    const failures: string[] = [];
    const reports = INVENTORY_RUN_MATRIX.map((run) => buildInventoryJoinReport(fixturesDir, run));
    for (const report of reports) {
      failures.push(...report.violations);
    }
    failures.push(...collectMatrixCoverageViolations(reports));
    expect(failures, failures.join("\n")).toEqual([]);
  }, 120_000);

  it("should_place_only_drill_and_ore_object_ids_on_matrix_fixtures", () => {
    for (const run of INVENTORY_RUN_MATRIX) {
      const messages = loadInventoryRun(fixturesDir, run);
      for (const message of messages) {
        if (message.type !== "event") {
          continue;
        }
        for (const object of message.objects) {
          expect(isPlaceableObjectId(object.id), `${run.id} ${object.id}`).toBe(true);
          expect(robotIdFromObjectId(object.id), `${run.id} ${object.id}`).toBeDefined();
        }
      }
    }
  });

  it("should_keep_seed_99_tile_pile_until_cog_gathers_22_0", () => {
    const run = INVENTORY_RUN_MATRIX.find((entry) => entry.id === "colony-seed-99");
    expect(run).toBeDefined();
    if (run === undefined) {
      return;
    }
    const messages = loadInventoryRun(fixturesDir, run);
    const state = new VisualizerState();
    applySequentiallyUntil(state, messages, (event) => event.text.includes("Cog gathers 22,0"));
    expect(hasDeposit(state, "deposit-ore-22-0")).toBe(true);

    const adaGoes = messages.find(
      (message): message is EventMessage =>
        message.type === "event" && message.text === "Ada goes 16,8",
    );
    expect(adaGoes).toBeDefined();
    if (adaGoes === undefined) {
      return;
    }
    const state2 = new VisualizerState();
    applySequentiallyUntil(state2, messages, (event) => event === adaGoes);
    state2.apply(adaGoes);
    expect(hasDeposit(state2, "deposit-ore-22-0")).toBe(true);

    const gather = messages.find(
      (message): message is EventMessage =>
        message.type === "event" && message.text.includes("Cog gathers 22,0"),
    );
    expect(gather).toBeDefined();
    if (gather === undefined) {
      return;
    }
    state.apply(gather);
    expect(hasDeposit(state, "deposit-ore-22-0")).toBe(false);
  });

  it("should_show_seed_57_deposit_ore_25_11_on_world_wears_moe_12", () => {
    const run = INVENTORY_RUN_MATRIX.find((entry) => entry.id === "colony-seed-57");
    expect(run).toBeDefined();
    if (run === undefined) {
      return;
    }
    const messages = loadInventoryRun(fixturesDir, run);
    const wears = messages.find(
      (message): message is EventMessage =>
        message.type === "event" && message.text === "world wears Moe 12",
    );
    expect(wears).toBeDefined();
    if (wears === undefined) {
      return;
    }
    expect(wears.depositSnapshot).toBe(true);
    expect(wears.robotIds).toEqual(["Moe"]);
    expect(wears.catalogIds).toContain("kind-colony-good");
    expect(wears.catalogIds).not.toContain("kind-colony-robot");
    expect(wears.colonyAct).toBeUndefined();
    expect(wears.deposits?.some((deposit) => deposit.id === "deposit-ore-25-11")).toBe(true);
    const state = new VisualizerState();
    for (const message of messages) {
      state.apply(message);
      if (message === wears) {
        break;
      }
    }
    expect(hasDeposit(state, "deposit-ore-25-11")).toBe(true);
  });

  it("should_drop_seed_99_deposit_ore_7_8_on_pip_gathers_7_8", () => {
    const run = INVENTORY_RUN_MATRIX.find((entry) => entry.id === "colony-seed-99");
    expect(run).toBeDefined();
    if (run === undefined) {
      return;
    }
    const messages = loadInventoryRun(fixturesDir, run);
    const gather = messages.find(
      (message): message is EventMessage =>
        message.type === "event" && message.text === "Pip gathers 7,8",
    );
    expect(gather).toBeDefined();
    if (gather === undefined) {
      return;
    }
    expect(gather.depositSnapshot).toBe(true);
    expect(gather.robotIds).toEqual(["Pip"]);
    expect(gather.colonyAct).toBe("Gathers");
    expect(gather.catalogIds).toContain("colony-gathers");
    expect(gather.robotIds).not.toContain("Ada");
    expect(gather.deposits?.some((deposit) => deposit.id === "deposit-ore-7-8")).toBe(false);
    const prior = messages
      .slice(0, messages.indexOf(gather))
      .reverse()
      .find(
        (message): message is EventMessage =>
          message.type === "event" &&
          message.deposits?.some((deposit) => deposit.id === "deposit-ore-7-8") === true,
      );
    expect(prior).toBeDefined();
    const state = new VisualizerState();
    const init = messages[0];
    expect(init?.type).toBe("init");
    if (init?.type !== "init") {
      return;
    }
    state.apply(init);
    state.apply(gather);
    expect(hasDeposit(state, "deposit-ore-7-8")).toBe(false);
  });

  it("should_highlight_moe_not_ada_on_seed_9_non_crew_strike_snapshot", () => {
    const run = INVENTORY_RUN_MATRIX.find((entry) => entry.id === "colony-seed-9");
    expect(run).toBeDefined();
    if (run === undefined) {
      return;
    }
    const messages = loadInventoryRun(fixturesDir, run);
    const strike = messages.find(
      (message): message is EventMessage =>
        message.type === "event" && message.text === "Moe strikes Lux and wounds",
    );
    expect(strike).toBeDefined();
    if (strike === undefined) {
      return;
    }
    expect(strike.depositSnapshot).toBe(true);
    expect(strike.robotIds).toEqual(["Moe"]);
    expect(strike.colonyAct).toBe("Strikes");
    expect(strike.action).toBe("strike");
    expect(strike.catalogIds).toContain("colony-strikes");
    expect(strike.robotIds).not.toContain("Ada");
  });

  it("should_show_seed_57_deposit_ore_24_2_on_bix_goes_24_2", () => {
    const run = INVENTORY_RUN_MATRIX.find((entry) => entry.id === "colony-seed-57");
    expect(run).toBeDefined();
    if (run === undefined) {
      return;
    }
    const messages = loadInventoryRun(fixturesDir, run);
    const goes = messages.find(
      (message): message is EventMessage =>
        message.type === "event" && message.text === "Bix goes 24,2",
    );
    expect(goes).toBeDefined();
    if (goes === undefined) {
      return;
    }
    const state = new VisualizerState();
    for (const message of messages) {
      state.apply(message);
      if (message === goes) {
        break;
      }
    }
    expect(hasDeposit(state, "deposit-ore-24-2")).toBe(true);
  });

  it("should_union_later_colony_tile_pile_deposits_from_event_snapshots", () => {
    const reports = INVENTORY_RUN_MATRIX.filter((run) => run.id.startsWith("colony-")).map((run) =>
      buildInventoryJoinReport(fixturesDir, run),
    );
    const ids = new Set<string>();
    for (const report of reports) {
      for (const id of report.observed.depositIds) {
        if (isColonyTileOreDepositId(id)) {
          ids.add(id);
        }
      }
    }
    expect(ids.has("deposit-ore-22-0")).toBe(true);
    expect(ids.has("deposit-ore-24-2")).toBe(true);
  });

  it("should_carry_single_line_failed_preempt_outcome_on_showcase_seed_42", () => {
    const run = INVENTORY_RUN_MATRIX.find((entry) => entry.id === "showcase-seed-42-preempt")!;
    const messages = loadInventoryRun(fixturesDir, run);
    const last = messages.at(-1);
    expect(last).toBeDefined();
    if (last === undefined) {
      return;
    }
    expect(last.type).toBe("event");
    if (last.type !== "event") {
      return;
    }
    expect(last.outcome?.kind).toBe("final");
    const summary = last.outcome?.summary ?? "";
    expect(summary).toContain("the rules failed");
    expect(summary.includes("\n")).toBe(false);
    expect(last.outcome?.ruleNames).toEqual(expect.arrayContaining(["preempt first", "K7"]));
    expect(last.outcome?.ruleNames).not.toEqual(expect.arrayContaining(["restitution"]));
  });

  it("should_parse_world_wears_ada_as_deposit_snapshot_log_actor", () => {
    expect(logActorFromColonyDepositText("world wears Ada 12")).toBe("Ada");
    const adaWear: EventMessage = {
      type: "event",
      step: 0,
      text: "world wears Ada 12",
      robotIds: ["Ada"],
      robotKind: "colony-good",
      action: "move",
      affordances: ["locomotion"],
      catalogIds: ["action-move", "affordance-locomotion", "kind-colony-good"],
      depositSnapshot: true,
      deposits: [],
      objects: [],
      forceLevel: 0,
      statuses: {},
      holdings: {},
      positions: {},
    };
    const run = INVENTORY_RUN_MATRIX.find((entry) => entry.id === "colony-seed-57")!;
    expect(collectDepositSnapshotViolations(run, adaWear)).toEqual([]);
  });

  it("should_match_log_actor_and_catalog_on_every_colony_deposit_snapshot", () => {
    const failures: string[] = [];
    for (const run of INVENTORY_RUN_MATRIX.filter((entry) => entry.id.startsWith("colony-"))) {
      const messages = loadInventoryRun(fixturesDir, run);
      for (const message of messages) {
        if (message.type !== "event" || message.depositSnapshot !== true) {
          continue;
        }
        failures.push(...collectDepositSnapshotViolations(run, message));
      }
    }
    expect(failures, failures.join("\n")).toEqual([]);
  });

  it("should_reject_unplaceable_object_ids_in_inventory_rules", () => {
    const run = INVENTORY_RUN_MATRIX[0];
    if (run === undefined) {
      return;
    }
    const messages = loadInventoryRun(fixturesDir, run);
    const init = messages[0];
    expect(init?.type).toBe("init");
    if (init?.type !== "init") {
      return;
    }
    const broken = messages.map((message, index) => {
      if (index !== 1 || message.type !== "event") {
        return message;
      }
      return {
        ...message,
        objects: [{ id: "vein-tool-Ada", kind: "used" as const }],
      };
    });
    const violations = collectInventoryViolations(run, broken);
    expect(violations.some((v) => v.includes("unplaceable"))).toBe(true);
  });
});