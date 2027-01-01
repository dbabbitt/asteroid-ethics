import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { StreamConsumer } from "../src/stream.ts";
import type { EventMessage, InitMessage } from "../src/types.ts";

const fixturesDir = join(dirname(fileURLToPath(import.meta.url)), "..", "fixtures");

function fixtureFile(name: string): File {
  const text = readFileSync(join(fixturesDir, name), "utf8");
  return new File([text], name, { type: "application/jsonl" });
}

async function loadFixtureMessages(name: string): Promise<(InitMessage | EventMessage)[]> {
  const consumer = new StreamConsumer();
  const messages: (InitMessage | EventMessage)[] = [];
  consumer.onEvent((msg) => messages.push(msg));
  await consumer.loadJsonl(fixtureFile(name));
  return messages;
}

describe("StreamConsumer", () => {
  it("should_parse_init_message_when_valid_json", async () => {
    const messages = await loadFixtureMessages("mixed-morphology-init.jsonl");
    expect(messages).toHaveLength(1);
    const init = messages[0];
    expect(init?.type).toBe("init");
    if (init?.type !== "init") {
      return;
    }
    expect(init.schemaVersion).toBe("1");
    expect(init.seed).toBe(7);
    expect(init.robots).toHaveLength(5);
    expect(init.world.width).toBe(100);
    expect(init.deposits).toHaveLength(4);
  });

  it("should_reject_unknown_action_kind_when_invalid", async () => {
    const consumer = new StreamConsumer();
    await expect(consumer.loadJsonl(fixtureFile("invalid-action.jsonl"))).rejects.toThrow(
      /unknown action kind: explode at line 2/,
    );
  });

  it("should_expose_morphology_flags_when_present", async () => {
    const messages = await loadFixtureMessages("mixed-morphology-init.jsonl");
    const init = messages[0];
    expect(init?.type).toBe("init");
    if (init?.type !== "init") {
      return;
    }
    const f3 = init.robots.find((robot) => robot.id === "F3");
    const d = init.robots.find((robot) => robot.id === "D");
    expect(typeof f3?.morphology.hasArms).toBe("boolean");
    expect(typeof f3?.morphology.hasLegs).toBe("boolean");
    expect(f3?.morphology.hasLegs).toBe(false);
    expect(f3?.morphology.hasArms).toBe(true);
    expect(d?.morphology.hasArms).toBe(false);
    expect(d?.morphology.hasLegs).toBe(true);
  });

  it("should_handle_missing_optional_argument_when_absent", async () => {
    const messages = await loadFixtureMessages("showcase-representative.jsonl");
    const move = messages.find(
      (msg): msg is EventMessage => msg.type === "event" && msg.action === "move",
    );
    expect(move).toBeDefined();
    expect(move?.argument).toBeUndefined();
    expect(move?.outcome).toBeUndefined();

    const withArgument = messages.find(
      (msg): msg is EventMessage =>
        msg.type === "event" && msg.action === "claim" && msg.argument !== undefined,
    );
    expect(withArgument?.argument?.proposal).toMatch(/claims the deposit/);
  });

  it("should_parse_showcase_jsonl_when_full_run_loaded", async () => {
    const consumer = new StreamConsumer();
    const messages = consumer.loadJsonlText(
      readFileSync(join(fixturesDir, "showcase.jsonl"), "utf8"),
    );
    expect(messages).toHaveLength(54);
    expect(messages[0]?.type).toBe("init");
    const last = messages[messages.length - 1];
    expect(last?.type).toBe("event");
    if (last?.type !== "event") {
      return;
    }
    expect(last.holdings.F1?.ore).toBe(18.5);
    expect(last.holdings.F2?.ore).toBe(17);
    expect(last.holdings.F3?.ore).toBe(15);
    expect(last.holdings.F4?.ore).toBe(20);
    expect(last.holdings.D?.ore).toBe(9);
  });

  it("should_fail_parse_when_malformed_jsonl_loaded_through_stream_consumer", async () => {
    const consumer = new StreamConsumer();
    await expect(consumer.loadJsonl(fixtureFile("malformed.jsonl"))).rejects.toThrow(
      /malformed JSONL at line 3/,
    );

    const initLine = readFileSync(join(fixturesDir, "malformed.jsonl"), "utf8").split(/\r?\n/)[0];
    const eventLine = readFileSync(join(fixturesDir, "malformed.jsonl"), "utf8").split(/\r?\n/)[1];
    const withBlankLine = `${initLine}\n${eventLine}\n\n{not valid json\n`;
    expect(() => consumer.loadJsonlText(withBlankLine)).toThrow(/malformed JSONL at line 4/);
  });

  it("should_reject_unknown_object_kind_when_invalid", async () => {
    const consumer = new StreamConsumer();
    await expect(consumer.loadJsonl(fixtureFile("invalid-object-kind.jsonl"))).rejects.toThrow(
      /unknown object kind: wielded at line 2/,
    );
  });

  it("should_reject_event_before_init_when_stream_starts_with_event", async () => {
    const consumer = new StreamConsumer();
    await expect(consumer.loadJsonl(fixtureFile("event-before-init.jsonl"))).rejects.toThrow(
      /stream must start with init at line 1/,
    );
  });

  it("should_include_line_number_when_init_message_invalid", () => {
    const consumer = new StreamConsumer();
    expect(() => consumer.loadJsonlText('{"type":"init"}\n')).toThrow(
      /init at line 1: missing schemaVersion or options/,
    );
  });

  it("should_reject_empty_stream_when_init_missing", () => {
    const consumer = new StreamConsumer();
    expect(() => consumer.loadJsonlText("")).toThrow(/stream must start with init/);
    expect(() => consumer.loadJsonlText("  \n\t\n")).toThrow(/stream must start with init/);
  });

  it("should_reject_second_init_when_stream_already_started", async () => {
    const consumer = new StreamConsumer();
    await expect(consumer.loadJsonl(fixtureFile("second-init.jsonl"))).rejects.toThrow(
      /stream must not contain a second init at line 3/,
    );
  });

  it("should_dispatch_on_event_once_per_successful_line_when_jsonl_loaded", async () => {
    const consumer = new StreamConsumer();
    let dispatchCount = 0;
    consumer.onEvent(() => {
      dispatchCount += 1;
    });
    const text = readFileSync(join(fixturesDir, "showcase-representative.jsonl"), "utf8");
    const lineCount = text.split(/\r?\n/).filter((line: string) => line.trim().length > 0).length;
    await consumer.loadJsonl(fixtureFile("showcase-representative.jsonl"));
    expect(dispatchCount).toBe(lineCount);
    expect(dispatchCount).toBeGreaterThan(1);
  });

  it("should_keep_prefix_handlers_when_later_jsonl_line_fails", async () => {
    const consumer = new StreamConsumer();
    const dispatched: (InitMessage | EventMessage)[] = [];
    consumer.onEvent((msg) => dispatched.push(msg));

    await expect(consumer.loadJsonl(fixtureFile("invalid-action.jsonl"))).rejects.toThrow(
      /unknown action kind: explode at line 2/,
    );
    expect(dispatched).toHaveLength(1);
    expect(dispatched[0]?.type).toBe("init");
  });

  it("should_include_init_line_number_when_nested_land_invalid", () => {
    const consumer = new StreamConsumer();
    const init = JSON.parse(readFileSync(join(fixturesDir, "mixed-morphology-init.jsonl"), "utf8"));
    init.world.land[0].points[0].x = Number.NaN;
    expect(() => consumer.loadJsonlText(`${JSON.stringify(init)}\n`)).toThrow(
      /init at line 1: world\.land\[0\]\.points\[0\]\.x must be a finite number/,
    );
  });

  it("should_reject_nan_holdings_when_event_parsed", () => {
    const consumer = new StreamConsumer();
    const initLine = readFileSync(join(fixturesDir, "invalid-action.jsonl"), "utf8").split(/\r?\n/)[0]!;
    const event = JSON.parse(readFileSync(join(fixturesDir, "malformed.jsonl"), "utf8").split(/\r?\n/)[1]!);
    event.holdings.F1.ore = Number.NaN;
    expect(() => consumer.loadJsonlText(`${initLine}\n${JSON.stringify(event)}\n`)).toThrow(
      /event at line 2: holdings\.F1\.ore must be a finite number/,
    );
  });

  it("should_reject_non_finite_seed_width_height_step_and_force_level", () => {
    const consumer = new StreamConsumer();
    const baseInit = JSON.parse(
      readFileSync(join(fixturesDir, "mixed-morphology-init.jsonl"), "utf8"),
    ) as Record<string, unknown>;
    const initLine = JSON.stringify(baseInit);
    const baseEvent = JSON.parse(
      readFileSync(join(fixturesDir, "malformed.jsonl"), "utf8").split(/\r?\n/)[1]!,
    ) as Record<string, unknown>;

    const badSeed = { ...baseInit, seed: Number.NaN };
    expect(() => consumer.loadJsonlText(`${JSON.stringify(badSeed)}\n`)).toThrow(
      /init at line 1: seed must be a finite number/,
    );

    const badWidth = structuredClone(baseInit) as Record<string, unknown> & {
      world: { width: number; height: number };
    };
    badWidth.world.width = Number.POSITIVE_INFINITY;
    expect(() => consumer.loadJsonlText(`${JSON.stringify(badWidth)}\n`)).toThrow(
      /init at line 1: world\.width must be a finite number/,
    );

    const badHeight = structuredClone(baseInit) as Record<string, unknown> & {
      world: { width: number; height: number };
    };
    badHeight.world.height = Number.NEGATIVE_INFINITY;
    expect(() => consumer.loadJsonlText(`${JSON.stringify(badHeight)}\n`)).toThrow(
      /init at line 1: world\.height must be a finite number/,
    );

    const badStep = { ...baseEvent, step: Number.NaN };
    expect(() => consumer.loadJsonlText(`${initLine}\n${JSON.stringify(badStep)}\n`)).toThrow(
      /event at line 2: step must be a finite number/,
    );

    const badForce = { ...baseEvent, forceLevel: Number.NaN };
    expect(() => consumer.loadJsonlText(`${initLine}\n${JSON.stringify(badForce)}\n`)).toThrow(
      /event at line 2: forceLevel must be a finite number/,
    );
  });
});