import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { FULL_CATALOG, KNOWN_CATALOG_IDS, expectedCatalogIds } from "../src/catalog.ts";
import { SceneRenderer } from "../src/renderer.ts";
import { StreamConsumer } from "../src/stream.ts";
import { VisualizerState } from "../src/visualizer.ts";

const fixturesDir = join(dirname(fileURLToPath(import.meta.url)), "..", "fixtures");

function fixtureFile(name: string): File {
  const text = readFileSync(join(fixturesDir, name), "utf8");
  return new File([text], name, { type: "application/jsonl" });
}

describe("catalog representations", () => {
  it("should_render_all_68_catalog_representations_when_init_loaded", () => {
    expect(FULL_CATALOG).toHaveLength(68);
    expect(KNOWN_CATALOG_IDS.size).toBe(68);

    const consumer = new StreamConsumer();
    const messages = consumer.loadJsonlText(readFileSync(join(fixturesDir, "catalog-full-init.jsonl"), "utf8"));
    const init = messages[0];
    expect(init?.type).toBe("init");
    if (init?.type !== "init") {
      return;
    }
    expect(init.sceneObjects).toHaveLength(68);

    const state = new VisualizerState();
    state.apply(init);
    const rendered = state.sceneRenderer.getCatalog();
    expect(rendered).toHaveLength(68);
    expect(rendered.every((entry) => !entry.highlighted)).toBe(true);
    expect(new Set(rendered.map((entry) => entry.id))).toEqual(KNOWN_CATALOG_IDS);
    expect(rendered.find((entry) => entry.id === "kind-sim-f")?.representation).toBe("icon");
    expect(rendered.find((entry) => entry.id === "action-brandish")?.representation).toBe(
      "manipulator",
    );
    expect(rendered.find((entry) => entry.id === "colony-goes")?.representation).toBe("movement");
    expect(rendered.find((entry) => entry.id === "colony-adopts")?.representation).toBe("manipulator");
    expect(rendered.find((entry) => entry.id === "colony-hires")?.representation).toBe("manipulator");

    for (const entry of FULL_CATALOG) {
      const renderedEntry = rendered.find((item) => item.id === entry.id);
      expect(renderedEntry).toEqual({
        id: entry.id,
        category: entry.category,
        key: entry.key,
        representation: entry.representation,
        highlighted: false,
        ...(entry.position !== undefined ? { position: entry.position } : {}),
      });
    }
  });

  it("should_highlight_catalog_entries_when_event_names_kind_action_and_affordances", () => {
    const consumer = new StreamConsumer();
    const messages = consumer.loadJsonlText(
      readFileSync(join(fixturesDir, "catalog-highlight-event.jsonl"), "utf8"),
    );
    const state = new VisualizerState();
    for (const message of messages) {
      state.apply(message);
    }

    const highlighted = state.sceneRenderer
      .getCatalog()
      .filter((entry) => entry.highlighted)
      .map((entry) => entry.id)
      .sort();
    expect(highlighted).toEqual(
      [
        "action-claim",
        "affordance-mining-work-tools",
        "affordance-speech-argument",
        "kind-sim-f",
      ].sort(),
    );

    const renderer = new SceneRenderer();
    renderer.renderCatalog(FULL_CATALOG, [
      "kind-sim-d",
      "action-strike",
      "affordance-force",
      "colony-strikes",
    ]);
    expect(renderer.getCatalog().filter((entry) => entry.highlighted).map((entry) => entry.id).sort()).toEqual(
      ["action-strike", "affordance-force", "colony-strikes", "kind-sim-d"].sort(),
    );
  });

  it("should_highlight_colony_act_when_event_names_colonyAct", () => {
    const consumer = new StreamConsumer();
    const messages = consumer.loadJsonlText(
      readFileSync(join(fixturesDir, "catalog-colony-highlight-event.jsonl"), "utf8"),
    );
    const state = new VisualizerState();
    for (const message of messages) {
      state.apply(message);
    }
    const highlighted = state.sceneRenderer
      .getCatalog()
      .filter((entry) => entry.highlighted)
      .map((entry) => entry.id)
      .sort();
    expect(highlighted).toEqual(
      [
        "action-settle",
        "affordance-cargo-hold",
        "affordance-manipulation",
        "affordance-sight",
        "colony-collects",
        "kind-sim-f",
      ].sort(),
    );
  });

  it("should_highlight_manipulation_when_showcase_fault_is_mistaken_take", () => {
    const consumer = new StreamConsumer();
    const messages = consumer.loadJsonlText(readFileSync(join(fixturesDir, "showcase.jsonl"), "utf8"));
    const state = new VisualizerState();
    for (const message of messages) {
      state.apply(message);
      if (message.type === "event" && message.text.includes("F1 takes 3 ore from F3 by mistake")) {
        break;
      }
    }
    const highlighted = state.sceneRenderer
      .getCatalog()
      .filter((entry) => entry.highlighted)
      .map((entry) => entry.id)
      .sort();
    expect(highlighted).toEqual(
      [
        "action-fault",
        "affordance-manipulation",
        "affordance-speech-argument",
        "kind-sim-f",
      ].sort(),
    );
  });

  it("should_reject_affordances_that_the_act_does_not_require", () => {
    const consumer = new StreamConsumer();
    const initLine = readFileSync(join(fixturesDir, "malformed.jsonl"), "utf8").split(/\r?\n/)[0]!;
    const baseEvent = JSON.parse(
      readFileSync(join(fixturesDir, "malformed.jsonl"), "utf8").split(/\r?\n/)[1]!,
    ) as Record<string, unknown>;

    const mineEvent: Record<string, unknown> = {
      ...baseEvent,
      action: "mine",
      affordances: ["locomotion"],
      catalogIds: [
      "action-mine",
      "affordance-locomotion",
        "kind-sim-f",
      ],
    };
    expect(() => consumer.loadJsonlText(`${initLine}\n${JSON.stringify(mineEvent)}\n`)).toThrow(
      /affordances do not match affordance research/,
    );

    const strikeEvent = {
      ...baseEvent,
      action: "strike",
      affordances: ["speech-argument"],
      catalogIds: ["action-strike", "affordance-speech-argument", "kind-sim-f"],
    };
    expect(() => consumer.loadJsonlText(`${initLine}\n${JSON.stringify(strikeEvent)}\n`)).toThrow(
      /affordances do not match affordance research/,
    );

    const faultEvent = {
      ...baseEvent,
      action: "fault",
      text: "F1 twitches its drill while mining",
      affordances: ["locomotion"],
      catalogIds: ["action-fault", "affordance-locomotion", "kind-sim-f"],
    };
    expect(() => consumer.loadJsonlText(`${initLine}\n${JSON.stringify(faultEvent)}\n`)).toThrow(
      /affordances do not match affordance research/,
    );

    const collectsEvent = {
      ...baseEvent,
      action: "settle",
      colonyAct: "Collects",
      affordances: ["locomotion"],
      catalogIds: [
        "action-settle",
        "affordance-locomotion",
        "colony-collects",
        "kind-sim-f",
      ],
    };
    expect(() => consumer.loadJsonlText(`${initLine}\n${JSON.stringify(collectsEvent)}\n`)).toThrow(
      /affordances do not match affordance research/,
    );

    const duplicateAffordances = {
      ...baseEvent,
      affordances: ["locomotion", "locomotion"],
      catalogIds: ["action-move", "affordance-locomotion", "kind-sim-f"],
    };
    expect(() =>
      consumer.loadJsonlText(`${initLine}\n${JSON.stringify(duplicateAffordances)}\n`),
    ).toThrow(/affordances must be unique/);
  });

  it("should_accept_research_or_affordances_for_claim_demands_and_breach_fault", () => {
    const consumer = new StreamConsumer();
    const initLine = readFileSync(join(fixturesDir, "catalog-highlight-event.jsonl"), "utf8").split(
      /\r?\n/,
    )[0]!;
    const base = {
      type: "event",
      step: 1,
      robotKind: "sim-f",
      robotIds: ["F1"],
      objects: [],
      forceLevel: 0,
      holdings: { F1: { ore: 4 } },
      positions: { F1: { x: 22, y: 18 } },
      statuses: { F1: "mining" },
    };

    const loadPair = (event: Record<string, unknown>) => {
      const messages = consumer.loadJsonlText(`${initLine}\n${JSON.stringify(event)}\n`);
      expect(messages).toHaveLength(2);
    };

    loadPair({
      ...base,
      action: "claim",
      text: "F1 claims deposit-ore-1 by speech",
      affordances: ["speech-argument"],
      catalogIds: [...expectedCatalogIds("sim-f", "claim", ["speech-argument"])],
    });

    loadPair({
      ...base,
      action: "claim",
      text: "F1 claims deposit-ore-1 by first use",
      affordances: ["mining-work-tools"],
      catalogIds: [...expectedCatalogIds("sim-f", "claim", ["mining-work-tools"])],
    });

    loadPair({
      ...base,
      action: "strike",
      colonyAct: "Demands",
      text: "F1 demands ore with force",
      affordances: ["cargo-hold", "force"],
      catalogIds: [
        ...expectedCatalogIds("sim-f", "strike", ["cargo-hold", "force"], "Demands"),
      ],
    });

    loadPair({
      ...base,
      action: "strike",
      colonyAct: "Demands",
      text: "F1 demands ore by threat",
      affordances: ["cargo-hold", "visible-arming"],
      catalogIds: [
        ...expectedCatalogIds("sim-f", "strike", ["cargo-hold", "visible-arming"], "Demands"),
      ],
    });

    loadPair({
      ...base,
      action: "fault",
      text: "fault: F1 breaks a promise",
      affordances: ["speech-argument"],
      catalogIds: [...expectedCatalogIds("sim-f", "fault", ["speech-argument"])],
    });

    const breachWithArming = {
      ...base,
      action: "fault",
      text: "fault: F1 breaks a promise",
      affordances: ["speech-argument", "visible-arming"],
      catalogIds: [
        ...expectedCatalogIds("sim-f", "fault", ["speech-argument", "visible-arming"]),
      ],
    };
    expect(() =>
      consumer.loadJsonlText(`${initLine}\n${JSON.stringify(breachWithArming)}\n`),
    ).toThrow(/affordances do not match affordance research/);
  });

  it("should_reject_mismatched_catalog_ids_or_missing_init_robot_kind", () => {
    const consumer = new StreamConsumer();
    const initLine = readFileSync(join(fixturesDir, "mixed-morphology-init.jsonl"), "utf8").split(
      /\r?\n/,
    )[0]!;
    const initMissingKind = JSON.parse(initLine) as Record<string, unknown>;
    const robots = initMissingKind.robots as Record<string, unknown>[];
    delete robots[0]!.kind;
    expect(() => consumer.loadJsonlText(`${JSON.stringify(initMissingKind)}\n`)).toThrow(
      /kind is required/,
    );

    const event = JSON.parse(
      readFileSync(join(fixturesDir, "malformed.jsonl"), "utf8").split(/\r?\n/)[1]!,
    ) as Record<string, unknown>;
    event.robotKind = "sim-d";
    expect(() => consumer.loadJsonlText(`${initLine}\n${JSON.stringify(event)}\n`)).toThrow(
      /robotKind sim-d does not match init kind sim-f/,
    );

    event.robotKind = "sim-f";
    event.catalogIds = [
      ...(event.catalogIds as string[]),
      "colony-strikes",
    ];
    expect(() => consumer.loadJsonlText(`${initLine}\n${JSON.stringify(event)}\n`)).toThrow(
      /catalogIds do not match acting kind, action, affordances, and colony act/,
    );
  });

  it("should_reject_unknown_robot_kind_affordance_or_colony_act", () => {
    const consumer = new StreamConsumer();
    const initLine = readFileSync(join(fixturesDir, "catalog-full-init.jsonl"), "utf8").split(/\r?\n/)[0]!;
    const event = JSON.parse(
      readFileSync(join(fixturesDir, "malformed.jsonl"), "utf8").split(/\r?\n/)[1]!,
    ) as Record<string, unknown>;

    event.robotKind = "alien";
    expect(() => consumer.loadJsonlText(`${initLine}\n${JSON.stringify(event)}\n`)).toThrow(
      /unknown robot kind alien/,
    );

    event.robotKind = "sim-f";
    event.affordances = ["telepathy"];
    expect(() => consumer.loadJsonlText(`${initLine}\n${JSON.stringify(event)}\n`)).toThrow(
      /unknown affordance kind telepathy/,
    );

    event.affordances = ["locomotion"];
    event.colonyAct = "Wears";
    expect(() => consumer.loadJsonlText(`${initLine}\n${JSON.stringify(event)}\n`)).toThrow(
      /unknown colony act Wears/,
    );
  });

  it("should_reject_init_when_scene_objects_missing_or_short", () => {
    const consumer = new StreamConsumer();
    const init = JSON.parse(
      readFileSync(join(fixturesDir, "catalog-full-init.jsonl"), "utf8").split(/\r?\n/)[0]!,
    ) as Record<string, unknown>;
    delete init.sceneObjects;
    expect(() => consumer.loadJsonlText(`${JSON.stringify(init)}\n`)).toThrow(
      /sceneObjects is required/,
    );

    init.sceneObjects = FULL_CATALOG.slice(0, 67);
    expect(() => consumer.loadJsonlText(`${JSON.stringify(init)}\n`)).toThrow(
      /sceneObjects must include all 68 catalog entries/,
    );
  });

  it("should_render_robot_kind_when_robots_rendered", () => {
    const consumer = new StreamConsumer();
    const messages = consumer.loadJsonlText(
      readFileSync(join(fixturesDir, "catalog-highlight-event.jsonl"), "utf8"),
    );
    const state = new VisualizerState();
    state.apply(messages[0]!);
    expect(state.sceneRenderer.getRobots()[0]?.kind).toBe("sim-f");
  });

  it("should_reject_unknown_catalog_id_or_representation_when_invalid", async () => {
    const consumer = new StreamConsumer();

    await expect(consumer.loadJsonl(fixtureFile("invalid-catalog-id.jsonl"))).rejects.toThrow(
      /unknown catalog id: catalog-bogus/,
    );

    await expect(consumer.loadJsonl(fixtureFile("invalid-catalog-representation.jsonl"))).rejects.toThrow(
      /unknown catalog representation hologram/,
    );

    const initLine = readFileSync(join(fixturesDir, "catalog-full-init.jsonl"), "utf8").split(/\r?\n/)[0]!;
    const event = JSON.parse(
      readFileSync(join(fixturesDir, "malformed.jsonl"), "utf8").split(/\r?\n/)[1]!,
    ) as Record<string, unknown>;
    event.catalogIds = ["not-a-catalog-id"];
    expect(() => consumer.loadJsonlText(`${initLine}\n${JSON.stringify(event)}\n`)).toThrow(
      /unknown catalog id: not-a-catalog-id/,
    );
  });
});