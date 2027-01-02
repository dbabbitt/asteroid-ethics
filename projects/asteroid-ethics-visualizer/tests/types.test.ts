import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import {
  ACTION_KINDS,
  AFFORDANCE_KINDS,
  CATALOG_CATEGORIES,
  CATALOG_REPRESENTATIONS,
  COLONY_ACTS,
  FULL_CATALOG,
  OBJECT_USE_KINDS,
  ROBOT_KINDS,
  isActionKind,
  isAffordanceKind,
  isCatalogCategory,
  isCatalogRepresentation,
  isColonyAct,
  isObjectUseKind,
  isRobotKind,
  parseEventMessage,
  parseInitMessage,
  type ActionKind,
} from "../src/types.ts";
import { StreamConsumer } from "../src/stream.ts";

const fixturesDir = join(dirname(fileURLToPath(import.meta.url)), "..", "fixtures");

describe("data models", () => {
  it("should_define_closed_action_kind_union", () => {
    expect(ACTION_KINDS).toHaveLength(10);
    expect([...ACTION_KINDS].sort()).toEqual(
      [
        "brandish",
        "claim",
        "fault",
        "mine",
        "move",
        "propose",
        "settle",
        "strike",
        "threaten",
        "use",
      ].sort(),
    );
    expect(isActionKind("mine")).toBe(true);
    expect(isActionKind("explode")).toBe(false);
    assertClosedActionKindAtCompileTime();
  });

  it("should_define_init_message_and_event_message_shapes", () => {
    const initLine = readFileSync(join(fixturesDir, "mixed-morphology-init.jsonl"), "utf8").split(
      /\r?\n/,
    )[0]!;
    const init = parseInitMessage(JSON.parse(initLine), 1);
    expect(init.type).toBe("init");
    expect(init.robots[0]?.kind).toBe("sim-f");
    expect(init.sceneObjects.length).toBe(68);

    const eventLine = readFileSync(join(fixturesDir, "showcase-representative.jsonl"), "utf8").split(
      /\r?\n/,
    )[6]!;
    const event = parseEventMessage(JSON.parse(eventLine), 7);
    expect(event.type).toBe("event");
    expect(event.action).toBe("claim");
    expect(event.robotKind).toBe("sim-f");
    expect(event.affordances).toEqual(["speech-argument", "mining-work-tools"]);
    expect(event.argument?.proposal).toMatch(/claims the deposit/);
  });

  it("should_define_robot_morphology_and_object_use", () => {
    const initLine = readFileSync(join(fixturesDir, "mixed-morphology-init.jsonl"), "utf8").split(
      /\r?\n/,
    )[0]!;
    const init = parseInitMessage(JSON.parse(initLine), 1);
    const f3 = init.robots.find((robot) => robot.id === "F3");
    expect(f3?.morphology).toEqual({ hasArms: true, hasLegs: false });

    expect(OBJECT_USE_KINDS).toEqual(["brandished", "used"]);
    expect(isObjectUseKind("used")).toBe(true);
    expect(isObjectUseKind("wielded")).toBe(false);

    const brandishLine = readFileSync(join(fixturesDir, "showcase-representative.jsonl"), "utf8").split(
      /\r?\n/,
    )[7]!;
    const brandish = parseEventMessage(JSON.parse(brandishLine), 8);
    expect(brandish.objects[0]).toEqual({ id: "drill-D", kind: "brandished" });

    expect(() =>
      parseEventMessage(
        {
          type: "event",
          step: 0,
          action: "move",
          robotKind: "sim-f",
          affordances: ["locomotion"],
          catalogIds: ["action-move", "affordance-locomotion", "kind-sim-f"],
          robotIds: ["F1"],
          objects: [{ id: "drill-F1", kind: "wielded" }],
          forceLevel: 0,
          text: "F1 moves",
          holdings: { F1: { ore: 1 } },
          positions: { F1: { x: 0, y: 0 } },
          statuses: { F1: "mining" },
        },
        2,
      ),
    ).toThrow(/unknown object kind: wielded/);
  });

  it("should_reject_non_array_event_deposits", () => {
    expect(() =>
      parseEventMessage(
        {
          type: "event",
          step: 0,
          action: "move",
          robotKind: "colony-robot",
          colonyAct: "Goes",
          affordances: ["locomotion"],
          catalogIds: ["action-move", "affordance-locomotion", "colony-goes", "kind-colony-robot"],
          robotIds: ["Ada"],
          objects: [],
          forceLevel: 0,
          deposits: "deposit-ore-1",
          text: "Ada goes 0,0",
          holdings: { Ada: { ore: 4 } },
          positions: { Ada: { x: 0, y: 0 } },
          statuses: { Ada: "crew" },
        },
        3,
      ),
    ).toThrow(/deposits must be an array when present/);
  });

  it("should_define_catalog_closed_types", () => {
    expect(ROBOT_KINDS).toHaveLength(6);
    expect(AFFORDANCE_KINDS).toHaveLength(12);
    expect(COLONY_ACTS).toHaveLength(40);
    expect(CATALOG_REPRESENTATIONS).toEqual(["manipulator", "icon", "movement"]);
    expect(FULL_CATALOG).toHaveLength(68);

    expect(isRobotKind("sim-f")).toBe(true);
    expect(isRobotKind("alien")).toBe(false);
    expect(isAffordanceKind("locomotion")).toBe(true);
    expect(isAffordanceKind("telepathy")).toBe(false);
    expect(isColonyAct("Collects")).toBe(true);
    expect(isColonyAct("Wears")).toBe(false);
    expect(isCatalogRepresentation("manipulator")).toBe(true);
    expect(isCatalogRepresentation("hologram")).toBe(false);
    expect(CATALOG_CATEGORIES).toEqual([
      "robot-kind",
      "affordance",
      "action-kind",
      "colony-act",
    ]);
    expect(isCatalogCategory("affordance")).toBe(true);
    expect(isCatalogCategory("widget")).toBe(false);

    const byCategory = {
      "robot-kind": 0,
      affordance: 0,
      "action-kind": 0,
      "colony-act": 0,
    };
    for (const entry of FULL_CATALOG) {
      byCategory[entry.category] += 1;
    }
    expect(byCategory).toEqual({
      "robot-kind": 6,
      affordance: 12,
      "action-kind": 10,
      "colony-act": 40,
    });
  });

  it("should_reject_unknown_catalog_category_when_init_invalid", () => {
    const initLine = readFileSync(join(fixturesDir, "catalog-full-init.jsonl"), "utf8").split(
      /\r?\n/,
    )[0]!;
    const init = JSON.parse(initLine) as {
      sceneObjects: { category: string }[];
    };
    init.sceneObjects[0]!.category = "widget";
    expect(() => parseInitMessage(init, 1)).toThrow(/unknown catalog category widget/);

    const consumer = new StreamConsumer();
    expect(() => consumer.loadJsonlText(`${JSON.stringify(init)}\n`)).toThrow(
      /unknown catalog category widget/,
    );
  });
});

function assertClosedActionKindAtCompileTime(): void {
  const valid: ActionKind = "mine";
  // @ts-expect-error explode is outside the closed ActionKind union
  const invalid: ActionKind = "explode";
  void valid;
  void invalid;
}