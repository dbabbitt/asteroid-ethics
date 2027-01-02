import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { EventSource as EventSourcePolyfill } from "eventsource";
import { afterEach, describe, expect, it, vi } from "vitest";
import { WebSocketServer } from "ws";
import { decodeWebSocketPayload, StreamConsumer } from "../src/stream.ts";
import type { EventMessage, InitMessage } from "../src/types.ts";

if (globalThis.EventSource === undefined) {
  globalThis.EventSource = EventSourcePolyfill as unknown as typeof globalThis.EventSource;
}

const fixturesDir = join(dirname(fileURLToPath(import.meta.url)), "..", "fixtures");

function fixtureFile(name: string): File {
  const text = readFileSync(join(fixturesDir, name), "utf8");
  return new File([text], name, { type: "application/jsonl" });
}

function nonEmptyJsonlLines(name: string): string[] {
  const text = readFileSync(join(fixturesDir, name), "utf8");
  return text.split(/\r?\n/).filter((line) => line.trim().length > 0);
}

async function startWebSocketSender(
  send: (socket: import("ws").WebSocket) => void,
): Promise<{ port: number; url: string }> {
  const wss = new WebSocketServer({ port: 0, host: "127.0.0.1" });
  openWebSocketServers.push(wss);
  await new Promise<void>((resolve, reject) => {
    wss.once("listening", () => resolve());
    wss.once("error", reject);
  });
  const port = (wss.address() as AddressInfo).port;
  wss.on("connection", (socket) => {
    send(socket);
  });
  return { port, url: `ws://127.0.0.1:${port}` };
}

async function startSseSender(sendLines: string[]): Promise<{ port: number; url: string }> {
  const server = createServer((_req, res) => {
    res.writeHead(200, {
      "Content-Type": "text/event-stream",
      "Cache-Control": "no-cache",
      Connection: "keep-alive",
    });
    for (const line of sendLines) {
      res.write(`data: ${line}\n\n`);
    }
    res.end();
  });
  openServers.push(server);
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", () => resolve()));
  const port = (server.address() as AddressInfo).port;
  return { port, url: `http://127.0.0.1:${port}/stream` };
}

async function expectLiveIngestError(
  transport: "ws" | "sse",
  linesToSend: string[],
  pattern: RegExp,
): Promise<void> {
  const consumer = new StreamConsumer();
  const errors: Error[] = [];
  consumer.onStreamError((error) => errors.push(error));

  if (transport === "ws") {
    const { url } = await startWebSocketSender((socket) => {
      for (const line of linesToSend) {
        socket.send(line);
      }
    });
    await consumer.connect(url);
  } else {
    const { url } = await startSseSender(linesToSend);
    await consumer.connect(url);
  }

  await vi.waitFor(() => expect(errors.length).toBeGreaterThan(0));
  expect(errors[0]?.message).toMatch(pattern);
  consumer.disconnect();
}

async function loadFixtureMessages(name: string): Promise<(InitMessage | EventMessage)[]> {
  const consumer = new StreamConsumer();
  const messages: (InitMessage | EventMessage)[] = [];
  consumer.onEvent((msg) => messages.push(msg));
  await consumer.loadJsonl(fixtureFile(name));
  return messages;
}

const openServers: ReturnType<typeof createServer>[] = [];
const openWebSocketServers: WebSocketServer[] = [];

afterEach(() => {
  for (const server of openServers) {
    server.close();
  }
  openServers.length = 0;
  for (const wss of openWebSocketServers) {
    wss.close();
  }
  openWebSocketServers.length = 0;
});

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

  it("should_parse_showcase_seed_1_jsonl_with_statuses_and_objects", async () => {
    const consumer = new StreamConsumer();
    const messages = consumer.loadJsonlText(
      readFileSync(join(fixturesDir, "showcase-seed-1.jsonl"), "utf8"),
    );
    expect(messages.length).toBeGreaterThan(10);
    const withObject = messages.find(
      (m): m is EventMessage => m.type === "event" && m.objects.length > 0,
    );
    expect(withObject).toBeDefined();
    const withStatuses = messages.find(
      (m): m is EventMessage =>
        m.type === "event" && Object.keys(m.statuses).length === 5,
    );
    expect(withStatuses).toBeDefined();
  });

  it("should_parse_colony_live_stream_with_colony_act_and_deposits", async () => {
    const consumer = new StreamConsumer();
    const messages = consumer.loadJsonlText(
      readFileSync(join(fixturesDir, "colony-live-seed-9.jsonl"), "utf8"),
    );
    const init = messages[0];
    expect(init?.type).toBe("init");
    if (init?.type !== "init") {
      return;
    }
    expect(init.sceneObjects).toHaveLength(68);
    expect(init.world.width).toBe(192);
    expect(init.deposits.length).toBeGreaterThan(0);
    const colonyEvent = messages.find(
      (m): m is EventMessage => m.type === "event" && m.colonyAct !== undefined,
    );
    expect(colonyEvent?.positions).toBeDefined();
    expect(colonyEvent?.colonyAct).toBeDefined();
  });

  it("should_parse_showcase_live_seed_42_with_brandish_affordances", async () => {
    const consumer = new StreamConsumer();
    const messages = consumer.loadJsonlText(
      readFileSync(join(fixturesDir, "showcase-live-seed-42.jsonl"), "utf8"),
    );
    expect(messages.length).toBeGreaterThan(10);
    const brandish = messages.find(
      (m): m is EventMessage =>
        m.type === "event" && m.text.includes("charges its drill"),
    );
    expect(brandish).toBeDefined();
    expect(brandish?.affordances).toEqual(["manipulation", "visible-arming"]);
    const last = messages[messages.length - 1];
    expect(last?.type).toBe("event");
    if (last?.type !== "event") {
      return;
    }
    expect(last.outcome).toBeDefined();
  });

  it("should_parse_vs_preempt_first_left_and_right_recordings", async () => {
    const consumer = new StreamConsumer();
    const left = consumer.loadJsonlText(readFileSync(join(fixturesDir, "showcase.jsonl"), "utf8"));
    const right = consumer.loadJsonlText(
      readFileSync(join(fixturesDir, "showcase-vs-preempt-first.jsonl"), "utf8"),
    );
    expect(left).toHaveLength(54);
    expect(right).toHaveLength(25);
    const aggressor = right.find(
      (m): m is EventMessage =>
        m.type === "event" && m.text.startsWith("proven an aggressor:"),
    );
    expect(aggressor?.robotIds).toContain("F2");
    expect(aggressor?.robotIds).toContain("F3");
    expect(aggressor?.robotIds).not.toContain("world");
    const drill = left.find(
      (m): m is EventMessage =>
        m.type === "event" && m.text.includes("charges its drill"),
    );
    expect(drill?.affordances).toEqual(["manipulation", "visible-arming"]);
  });

  it("should_parse_colony_seed_7_quits_with_cargo_hold", async () => {
    const consumer = new StreamConsumer();
    const messages = consumer.loadJsonlText(
      readFileSync(join(fixturesDir, "colony-live-seed-7.jsonl"), "utf8"),
    );
    const init = messages[0];
    expect(init?.type).toBe("init");
    if (init?.type !== "init") {
      return;
    }
    expect(init.world.width).toBe(192);
    expect(init.world.height).toBe(56);
    expect(init.deposits.length).toBeGreaterThan(0);
    for (const robot of init.robots) {
      expect(robot.position.x).toBeLessThanOrEqual(init.world.width);
      expect(robot.position.y).toBeLessThanOrEqual(init.world.height);
    }
    const quits = messages.find(
      (m): m is EventMessage => m.type === "event" && m.text.includes("quits"),
    );
    expect(quits?.affordances).toEqual(["cargo-hold", "speech-argument"]);
    expect(init.deposits.some((d) => d.id.startsWith("vein-"))).toBe(true);
    const bix = messages.find(
      (m): m is EventMessage => m.type === "event" && m.robotIds.includes("Bix"),
    );
    expect(bix).toBeDefined();
    const uses = messages.find(
      (m): m is EventMessage =>
        m.type === "event" &&
        m.colonyAct === "Uses" &&
        m.objects.some((o) => o.id.startsWith("drill-")),
    );
    expect(uses).toBeDefined();
    const speaks = messages.find(
      (m): m is EventMessage => m.type === "event" && m.colonyAct === "Speaks",
    );
    expect(speaks?.argument?.proposal).toBeDefined();
    const withOutcome = messages.find(
      (m): m is EventMessage => m.type === "event" && m.outcome !== undefined,
    );
    expect(withOutcome).toBeDefined();
    const takes = messages.find(
      (m): m is EventMessage =>
        m.type === "event" &&
        m.colonyAct === "Takes" &&
        m.objects.some((o) => o.kind === "used"),
    );
    expect(takes).toBeDefined();
  });

  it("should_parse_seed_42_preempt_first_right_stream_holdings", async () => {
    const consumer = new StreamConsumer();
    const messages = consumer.loadJsonlText(
      readFileSync(join(fixturesDir, "showcase-live-seed-42-preempt-first.jsonl"), "utf8"),
    );
    const last = messages[messages.length - 1];
    expect(last?.type).toBe("event");
    if (last?.type !== "event") {
      return;
    }
    expect(last.holdings.F1?.ore).toBe(17.5);
    expect(last.holdings.F4?.ore).toBe(19.5);
    expect(last.outcome?.kind).toBe("final");
    const propose = messages.find(
      (m): m is EventMessage => m.type === "event" && m.action === "propose",
    );
    expect(propose?.argument).toBeDefined();
    const cutTies = messages.find(
      (m): m is EventMessage =>
        m.type === "event" && m.text.includes("cuts ties with F3"),
    );
    expect(cutTies?.outcome?.summary).toContain("F3");
    const mine = messages.find(
      (m): m is EventMessage =>
        m.type === "event" &&
        m.action === "mine" &&
        m.objects.some((o) => o.id === "drill-F2"),
    );
    expect(mine).toBeUndefined();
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

describe("StreamConsumer live transport", () => {
  it("should_dispatch_messages_when_websocket_sends_json_lines", async () => {
    const initText = readFileSync(join(fixturesDir, "mixed-morphology-init.jsonl"), "utf8").trim();
    const eventText = readFileSync(join(fixturesDir, "showcase-representative.jsonl"), "utf8")
      .split(/\r?\n/)
      .find((line) => line.includes('"type":"event"') || line.includes('"type": "event"'));
    if (eventText === undefined) {
      throw new Error("showcase-representative.jsonl must include an event line");
    }

    const wss = new WebSocketServer({ port: 0, host: "127.0.0.1" });
    openWebSocketServers.push(wss);
    await new Promise<void>((resolve, reject) => {
      wss.once("listening", () => resolve());
      wss.once("error", reject);
    });
    const port = (wss.address() as AddressInfo).port;
    const delivered = new Promise<void>((resolve) => {
      wss.on("connection", (socket) => {
        socket.send(initText);
        socket.send(eventText);
        resolve();
      });
    });

    const consumer = new StreamConsumer();
    const messages: (InitMessage | EventMessage)[] = [];
    consumer.onEvent((msg) => messages.push(msg));

    await consumer.connect(`ws://127.0.0.1:${port}`);
    await delivered;
    await vi.waitFor(() => expect(messages).toHaveLength(2));
    expect(messages[0]?.type).toBe("init");
    expect(messages[1]?.type).toBe("event");
    consumer.disconnect();
  });

  it("should_dispatch_messages_when_sse_sends_json_lines", async () => {
    const initText = readFileSync(join(fixturesDir, "mixed-morphology-init.jsonl"), "utf8").trim();
    const eventText = readFileSync(join(fixturesDir, "showcase-representative.jsonl"), "utf8")
      .split(/\r?\n/)
      .find((line) => line.trim().length > 0 && line.includes("event"));
    if (eventText === undefined) {
      throw new Error("showcase-representative.jsonl must include an event line");
    }

    const server = createServer((_req, res) => {
      res.writeHead(200, {
        "Content-Type": "text/event-stream",
        "Cache-Control": "no-cache",
        Connection: "keep-alive",
      });
      res.write(`data: ${initText}\n\n`);
      res.write(`data: ${eventText.trim()}\n\n`);
      res.end();
    });
    openServers.push(server);
    await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", () => resolve()));
    const port = (server.address() as AddressInfo).port;

    const consumer = new StreamConsumer();
    const messages: (InitMessage | EventMessage)[] = [];
    consumer.onEvent((msg) => messages.push(msg));

    await consumer.connect(`http://127.0.0.1:${port}/stream`);
    await vi.waitFor(() => expect(messages).toHaveLength(2));
    expect(messages[0]?.type).toBe("init");
    expect(messages[1]?.type).toBe("event");
    consumer.disconnect();
  });

  it("should_reject_unsupported_stream_url_protocol_when_connect_called", async () => {
    const consumer = new StreamConsumer();
    await expect(consumer.connect("ftp://127.0.0.1/stream")).rejects.toThrow(
      /unsupported stream URL protocol: ftp:/,
    );
  });

  it("should_reject_connect_when_stream_url_invalid_or_endpoint_unreachable", async () => {
    const consumer = new StreamConsumer();
    await expect(consumer.connect("not-a-valid-stream-url")).rejects.toThrow(/invalid stream URL/);
    await expect(consumer.connect("ws://127.0.0.1:1")).rejects.toThrow(/WebSocket failed to connect/);
    await expect(consumer.connect("http://127.0.0.1:1/stream")).rejects.toThrow(
      /EventSource failed to connect/,
    );
  });

  it("should_surface_live_ingest_error_when_no_on_stream_error_registered", async () => {
    const eventFirst = nonEmptyJsonlLines("event-before-init.jsonl")[0]!;
    const { url } = await startWebSocketSender((socket) => {
      socket.send(eventFirst);
    });

    const consumer = new StreamConsumer();
    await consumer.connect(url);
    await vi.waitFor(() =>
      expect(consumer.getIngestError()?.message).toMatch(/stream must start with init at line 1/),
    );
    consumer.disconnect();
  });

  it("should_dispatch_init_then_event_when_websocket_sends_blob_init_and_text_event", async () => {
    const initText = readFileSync(join(fixturesDir, "mixed-morphology-init.jsonl"), "utf8").trim();
    const eventText = readFileSync(join(fixturesDir, "showcase-representative.jsonl"), "utf8")
      .split(/\r?\n/)
      .find((line) => line.includes('"type":"event"') || line.includes('"type": "event"'));
    if (eventText === undefined) {
      throw new Error("showcase-representative.jsonl must include an event line");
    }

    const { url } = await startWebSocketSender((socket) => {
      socket.send(Buffer.from(initText, "utf8"));
      socket.send(eventText.trim());
    });

    const consumer = new StreamConsumer();
    const messages: (InitMessage | EventMessage)[] = [];
    consumer.onEvent((msg) => messages.push(msg));

    await consumer.connect(url);
    await vi.waitFor(() => expect(messages).toHaveLength(2));
    expect(messages[0]?.type).toBe("init");
    expect(messages[1]?.type).toBe("event");
    consumer.disconnect();
  });

  it("should_ignore_later_websocket_frames_after_ingest_error", async () => {
    const initLine = nonEmptyJsonlLines("invalid-action.jsonl")[0]!;
    const eventText = readFileSync(join(fixturesDir, "showcase-representative.jsonl"), "utf8")
      .split(/\r?\n/)
      .find((line) => line.includes('"type":"event"') || line.includes('"type": "event"'));
    if (eventText === undefined) {
      throw new Error("showcase-representative.jsonl must include an event line");
    }

    const { url } = await startWebSocketSender((socket) => {
      socket.send(initLine);
      socket.send("{not-json");
      socket.send(eventText.trim());
    });

    const consumer = new StreamConsumer();
    const messages: (InitMessage | EventMessage)[] = [];
    const errors: Error[] = [];
    consumer.onEvent((msg) => messages.push(msg));
    consumer.onStreamError((error) => errors.push(error));

    await consumer.connect(url);
    await vi.waitFor(() => expect(errors).toHaveLength(1));
    expect(errors[0]?.message).toMatch(/malformed JSONL at line 2/);
    expect(messages).toHaveLength(1);
    expect(messages[0]?.type).toBe("init");
    consumer.disconnect();
  });

  it("should_dispatch_init_and_event_when_websocket_sends_blob_payloads", async () => {
    const initText = readFileSync(join(fixturesDir, "mixed-morphology-init.jsonl"), "utf8").trim();
    const eventText = readFileSync(join(fixturesDir, "showcase-representative.jsonl"), "utf8")
      .split(/\r?\n/)
      .find((line) => line.includes('"type":"event"') || line.includes('"type": "event"'));
    if (eventText === undefined) {
      throw new Error("showcase-representative.jsonl must include an event line");
    }

    const { url } = await startWebSocketSender((socket) => {
      socket.send(Buffer.from(initText, "utf8"));
      socket.send(Buffer.from(eventText.trim(), "utf8"));
    });

    const consumer = new StreamConsumer();
    const messages: (InitMessage | EventMessage)[] = [];
    consumer.onEvent((msg) => messages.push(msg));

    await consumer.connect(url);
    await vi.waitFor(() => expect(messages).toHaveLength(2));
    expect(messages[0]?.type).toBe("init");
    expect(messages[1]?.type).toBe("event");

    const blobPayload = new Blob([initText], { type: "application/json" });
    expect(await decodeWebSocketPayload(blobPayload)).toBe(initText);
    consumer.disconnect();
  });

  it("should_reject_event_first_malformed_explode_and_second_init_on_websocket_and_sse", async () => {
    const eventFirst = nonEmptyJsonlLines("event-before-init.jsonl")[0]!;
    await expectLiveIngestError("ws", [eventFirst], /stream must start with init at line 1/);
    await expectLiveIngestError("sse", [eventFirst], /stream must start with init at line 1/);

    const initLine = nonEmptyJsonlLines("invalid-action.jsonl")[0]!;
    await expectLiveIngestError("ws", [initLine, "{not-json"], /malformed JSONL at line 2/);
    await expectLiveIngestError("sse", [initLine, "{not-json"], /malformed JSONL at line 2/);

    const explodeLines = nonEmptyJsonlLines("invalid-action.jsonl");
    await expectLiveIngestError(
      "ws",
      explodeLines,
      /unknown action kind: explode at line 2/,
    );
    await expectLiveIngestError(
      "sse",
      explodeLines,
      /unknown action kind: explode at line 2/,
    );

    const secondInitLines = nonEmptyJsonlLines("second-init.jsonl").slice(0, 3);
    await expectLiveIngestError(
      "ws",
      secondInitLines,
      /stream must not contain a second init at line 3/,
    );
    await expectLiveIngestError(
      "sse",
      secondInitLines,
      /stream must not contain a second init at line 3/,
    );
  });

  it("should_match_recorded_representative_jsonl_when_same_messages_arrive_live", async () => {
    const representativeText = readFileSync(
      join(fixturesDir, "showcase-representative.jsonl"),
      "utf8",
    );
    const lines = representativeText.split(/\r?\n/).filter((line) => line.trim().length > 0);

    const recorded = new StreamConsumer().loadJsonlText(representativeText);

    const { url } = await startWebSocketSender((socket) => {
      for (const line of lines) {
        socket.send(line);
      }
    });

    const consumer = new StreamConsumer();
    const live: (InitMessage | EventMessage)[] = [];
    consumer.onEvent((msg) => live.push(msg));

    await consumer.connect(url);
    await vi.waitFor(() => expect(live).toHaveLength(recorded.length));
    expect(live).toEqual(recorded);
    consumer.disconnect();
  });

  it("should_decode_websocket_blob_as_utf8_json_text", async () => {
    const json = readFileSync(join(fixturesDir, "mixed-morphology-init.jsonl"), "utf8").trim();
    const blob = new Blob([json], { type: "application/json" });
    expect(await decodeWebSocketPayload(blob)).toBe(json);
  });
});