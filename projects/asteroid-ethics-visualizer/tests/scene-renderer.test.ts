import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { SceneRenderer } from "../src/renderer.ts";
import { StreamConsumer } from "../src/stream.ts";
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
});