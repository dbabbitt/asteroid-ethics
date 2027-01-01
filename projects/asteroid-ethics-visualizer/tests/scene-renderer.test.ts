import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { FULL_CATALOG } from "../src/catalog.ts";
import { OverlayRenderer, SceneRenderer } from "../src/renderer.ts";
import { StreamConsumer } from "../src/stream.ts";
import { VisualizerState } from "../src/visualizer.ts";
import type { EventMessage, InitMessage, Point, Robot } from "../src/types.ts";

const fixturesDir = join(dirname(fileURLToPath(import.meta.url)), "..", "fixtures");

function loadMixedInit(): InitMessage {
  const consumer = new StreamConsumer();
  const message = consumer.loadJsonlText(
    readFileSync(join(fixturesDir, "mixed-morphology-init.jsonl"), "utf8"),
  )[0];
  expect(message?.type).toBe("init");
  return message as InitMessage;
}

function loadRepresentativeInit(): InitMessage {
  const consumer = new StreamConsumer();
  const message = consumer.loadJsonlText(
    readFileSync(join(fixturesDir, "showcase-representative.jsonl"), "utf8"),
  )[0];
  expect(message?.type).toBe("init");
  return message as InitMessage;
}

function eventByText(text: string): EventMessage {
  const consumer = new StreamConsumer();
  const messages = consumer.loadJsonlText(
    readFileSync(join(fixturesDir, "showcase-representative.jsonl"), "utf8"),
  );
  const hit = messages.find(
    (message): message is EventMessage =>
      message.type === "event" && message.text.includes(text),
  );
  expect(hit).toBeDefined();
  return hit!;
}

function positionsMap(event: EventMessage): ReadonlyMap<string, Point> {
  return new Map(Object.entries(event.positions));
}

function robotsAtPositions(init: InitMessage, positions: Readonly<Record<string, Point>>): Robot[] {
  return init.robots.map((robot) => ({
    ...robot,
    position: positions[robot.id] ?? robot.position,
  }));
}

describe("SceneRenderer", () => {
  it("should_render_robots_with_morphology_when_flags_set", () => {
    const init = loadMixedInit();
    const renderer = new SceneRenderer();
    renderer.renderWorld(init.world, init.deposits);
    renderer.renderRobots(init.robots);

    const robots = renderer.getRobots();
    expect(robots).toHaveLength(5);
    const f3 = robots.find((robot) => robot.id === "F3");
    const d = robots.find((robot) => robot.id === "D");
    expect(f3?.hasArms).toBe(true);
    expect(f3?.hasLegs).toBe(false);
    expect(f3?.position).toEqual({ x: 18, y: 46 });
    expect(d?.hasArms).toBe(false);
    expect(d?.hasLegs).toBe(true);
    expect(d?.position).toEqual({ x: 82, y: 14 });
    expect(f3?.kind).toBe("sim-f");
    expect(d?.kind).toBe("sim-d");
  });

  it("should_render_brandished_object_when_kind_brandished", () => {
    const event = eventByText("D charges its drill");
    expect(event.objects[0]?.kind).toBe("brandished");

    const renderer = new SceneRenderer();
    renderer.renderObjects(event.objects, positionsMap(event));
    const objects = renderer.getObjects();
    expect(objects).toHaveLength(1);
    expect(objects[0]?.id).toBe("drill-D");
    expect(objects[0]?.kind).toBe("brandished");
    expect(objects[0]?.position).toEqual({ x: 74, y: 22 });
  });

  it("should_render_used_object_when_kind_used", () => {
    const event = eventByText("D takes 5 of F3");
    const used = event.objects.filter((object) => object.kind === "used");
    expect(used.length).toBeGreaterThanOrEqual(1);

    const renderer = new SceneRenderer();
    renderer.renderObjects(event.objects, positionsMap(event));
    const objects = renderer.getObjects();
    const drill = objects.find((object) => object.id === "drill-D");
    const ore = objects.find((object) => object.id === "ore-F3");
    expect(drill).toEqual({
      id: "drill-D",
      kind: "used",
      position: { x: 74, y: 22 },
    });
    expect(ore).toEqual({
      id: "ore-F3",
      kind: "used",
      position: { x: 30, y: 38 },
    });
  });

  it("should_omit_object_when_not_present_in_event", () => {
    const event = eventByText("F1 moves onto the asteroid surface");
    expect(event.objects).toHaveLength(0);

    const renderer = new SceneRenderer();
    renderer.renderObjects(event.objects, positionsMap(event));
    expect(renderer.getObjects()).toHaveLength(0);

    const brandish = eventByText("D charges its drill");
    renderer.renderObjects(brandish.objects, positionsMap(brandish));
    expect(renderer.getObjects()).toHaveLength(1);
    renderer.renderObjects([], positionsMap(event));
    expect(renderer.getObjects()).toHaveLength(0);
  });

  it("should_render_land_and_deposits_when_world_rendered", () => {
    const init = loadMixedInit();
    const renderer = new SceneRenderer();
    renderer.renderWorld(init.world, init.deposits);

    const world = renderer.getWorld();
    expect(world?.width).toBe(100);
    expect(world?.height).toBe(60);
    expect(world?.land.map((polygon) => polygon.id)).toEqual([
      "asteroid-surface",
      "ridge-north",
      "crater-south",
    ]);

    const deposits = renderer.getDeposits();
    expect(deposits).toHaveLength(4);
    expect(deposits.map((deposit) => deposit.id)).toEqual([
      "deposit-ore-1",
      "deposit-ore-2",
      "deposit-ore-3",
      "deposit-ore-4",
    ]);
    expect(deposits[0]?.position).toEqual({ x: 24, y: 20 });
  });

  it("should_keep_robot_positions_when_move_updates_coordinates", () => {
    const init = loadRepresentativeInit();
    const move = eventByText("F1 moves onto the asteroid surface");
    const renderer = new SceneRenderer();

    renderer.renderRobots(init.robots);
    expect(renderer.getRobots().find((robot) => robot.id === "F1")?.position).toEqual({
      x: 12,
      y: 12,
    });

    renderer.renderRobots(robotsAtPositions(init, move.positions));
    expect(renderer.getRobots().find((robot) => robot.id === "F1")?.position).toEqual({
      x: 22,
      y: 18,
    });
  });

  it("should_place_brandished_object_at_robot_position_when_rendered", () => {
    const event = eventByText("D charges its drill");
    const renderer = new SceneRenderer();
    renderer.renderObjects(event.objects, positionsMap(event));
    const drill = renderer.getObjects()[0];
    expect(drill?.position).toEqual(event.positions.D);
    expect(event.positions.D).toEqual({ x: 74, y: 22 });
  });

  it("should_render_catalog_with_manipulator_icon_and_movement_representations", () => {
    const renderer = new SceneRenderer();
    renderer.renderCatalog(FULL_CATALOG, ["action-mine", "affordance-locomotion"]);

    const catalog = renderer.getCatalog();
    expect(catalog).toHaveLength(68);
    expect(catalog.find((entry) => entry.id === "kind-sim-f")).toEqual({
      id: "kind-sim-f",
      category: "robot-kind",
      key: "sim-f",
      representation: "icon",
      highlighted: false,
    });
    expect(catalog.find((entry) => entry.id === "action-brandish")?.representation).toBe(
      "manipulator",
    );
    expect(catalog.find((entry) => entry.id === "colony-goes")?.representation).toBe("movement");
    expect(catalog.find((entry) => entry.id === "action-mine")?.highlighted).toBe(true);
    expect(catalog.find((entry) => entry.id === "affordance-locomotion")?.highlighted).toBe(true);
  });
});

describe("OverlayRenderer", () => {
  it("should_expose_rule_names_on_argument_overlay_when_argument_rendered", () => {
    const claim = eventByText("F1 claims deposit-ore-1");
    expect(claim.argument).toBeDefined();
    if (claim.argument === undefined) {
      return;
    }

    const overlay = new OverlayRenderer();
    overlay.renderArgument(claim.argument, claim.outcome);
    const rendered = overlay.getArgumentOverlay();

    expect(rendered?.ruleNames).toEqual(["first possession", "R5"]);
    expect(rendered?.proposal).toMatch(/claims the deposit it is working/);
    expect(rendered?.objections).toEqual([]);
    expect(rendered?.selfApplication).toMatch(/later arriver would have to respect/);
    expect(rendered?.prevailed).toBe("F1");
    expect(rendered?.outcome).toEqual({
      kind: "intermediate",
      summary: "F1 holds deposit-ore-1",
      ruleNames: ["first possession"],
      prevailed: "F1",
    });
  });

  it("should_expose_rule_names_on_verdict_overlay_when_outcome_only", () => {
    const claim = eventByText("F1 claims deposit-ore-1");
    expect(claim.outcome).toBeDefined();
    if (claim.outcome === undefined) {
      return;
    }

    const overlay = new OverlayRenderer();
    overlay.renderVerdict(claim.outcome);
    expect(overlay.getArgumentOverlay()).toBeUndefined();
    expect(overlay.getVerdictOverlay()?.ruleNames).toEqual(["first possession"]);
    expect(overlay.getVerdictOverlay()?.summary).toBe("F1 holds deposit-ore-1");
  });

  it("should_store_event_text_as_speech_when_speech_text_set", () => {
    const claim = eventByText("F1 claims deposit-ore-1");
    const overlay = new OverlayRenderer();
    overlay.renderArgument(claim.argument!, claim.outcome);
    overlay.setSpeechText(claim.text);
    expect(overlay.getSpeechText()).toBe("F1 claims deposit-ore-1 by first use");
  });

  it("should_hide_verdict_rule_names_when_annotation_toggle_off", () => {
    const fault = eventByText("fault: F2 twitches");
    expect(fault.outcome).toBeDefined();
    if (fault.outcome === undefined) {
      return;
    }

    const overlay = new OverlayRenderer();
    overlay.renderVerdict(fault.outcome);
    expect(overlay.getVerdictOverlay()?.ruleNames).toEqual(["W8"]);
    overlay.setRuleAnnotationsVisible(false);
    expect(overlay.getVerdictOverlay()?.ruleNames).toEqual([]);
    expect(overlay.getVerdictOverlay()?.summary).toMatch(/honest mistake/);
  });

  it("should_hide_rule_names_when_rule_annotations_toggled_off", () => {
    const claim = eventByText("F1 claims deposit-ore-1");
    const overlay = new OverlayRenderer();
    overlay.renderArgument(claim.argument!, claim.outcome);
    overlay.setRuleAnnotationsVisible(false);
    expect(overlay.getArgumentOverlay()?.ruleNames).toEqual([]);
    expect(overlay.getArgumentOverlay()?.outcome?.ruleNames).toEqual([]);
    overlay.setRuleAnnotationsVisible(true);
    expect(overlay.getArgumentOverlay()?.ruleNames).toEqual(["first possession", "R5"]);
  });

  it("should_keep_robot_status_and_holdings_when_event_updates_state", () => {
    const init = loadRepresentativeInit();
    const strike = eventByText("the others stop D");
    const renderer = new SceneRenderer();
    renderer.renderRobots(robotsAtPositions(init, strike.positions).map((robot) => ({
      ...robot,
      holdings: strike.holdings[robot.id] ?? robot.holdings,
      status: strike.statuses[robot.id] ?? robot.status,
    })));

    const d = renderer.getRobots().find((robot) => robot.id === "D");
    expect(d?.status).toBe("stopped");
    expect(d?.holdings.ore).toBe(9);
    const f2 = renderer.getRobots().find((robot) => robot.id === "F2");
    expect(f2?.holdings.ore).toBe(12);
  });

  it("should_keep_showcase_statuses_armed_owes_ore_and_holds_loot", () => {
    const messages = new StreamConsumer().loadJsonlText(
      readFileSync(join(fixturesDir, "showcase-representative.jsonl"), "utf8"),
    );
    const state = new VisualizerState();
    let sawBrandish = false;
    let sawTake = false;

    for (const message of messages) {
      state.apply(message);
      if (message.type === "event" && message.text.includes("charges its drill")) {
        expect(state.sceneRenderer.getRobots().find((robot) => robot.id === "D")?.status).toBe(
          "armed",
        );
        sawBrandish = true;
      }
      if (message.type === "event" && message.text.startsWith("D takes 5 of F3")) {
        expect(state.sceneRenderer.getRobots().find((robot) => robot.id === "F1")?.status).toBe(
          "owes ore",
        );
        expect(state.sceneRenderer.getRobots().find((robot) => robot.id === "D")?.status).toBe(
          "holds loot",
        );
        sawTake = true;
      }
    }
    expect(sawBrandish).toBe(true);
    expect(sawTake).toBe(true);
  });
});