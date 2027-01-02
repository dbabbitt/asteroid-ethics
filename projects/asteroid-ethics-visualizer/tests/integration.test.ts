import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { PlaybackController } from "../src/playback.ts";
import { StreamConsumer } from "../src/stream.ts";
import type { EventMessage, InitMessage, StreamMessage } from "../src/types.ts";
import { VisualizerState } from "../src/visualizer.ts";

const fixturesDir = join(dirname(fileURLToPath(import.meta.url)), "..", "fixtures");

function fixtureFile(name: string): File {
  const text = readFileSync(join(fixturesDir, name), "utf8");
  return new File([text], name, { type: "application/jsonl" });
}

function loadMessages(name: string): StreamMessage[] {
  const consumer = new StreamConsumer();
  return consumer.loadJsonlText(readFileSync(join(fixturesDir, name), "utf8"));
}

function loadEvents(name: string): EventMessage[] {
  return loadMessages(name).filter((message): message is EventMessage => message.type === "event");
}

async function loadIntoState(state: VisualizerState, name: string): Promise<void> {
  const consumer = new StreamConsumer();
  consumer.onEvent((message) => state.apply(message));
  await consumer.loadJsonl(fixtureFile(name));
}

function applyAll(messages: readonly StreamMessage[], state: VisualizerState): void {
  for (const message of messages) {
    state.apply(message);
  }
}

function applyUntil(
  messages: readonly StreamMessage[],
  state: VisualizerState,
  stopWhen: (message: InitMessage | EventMessage) => boolean,
): void {
  for (const message of messages) {
    state.apply(message);
    if (stopWhen(message)) {
      break;
    }
  }
}

describe("integration", () => {
  it("should_render_all_robots_and_deposits_when_showcase_jsonl_loaded", () => {
    const state = new VisualizerState();
    const messages = loadMessages("showcase.jsonl");
    applyAll(messages, state);

    expect(messages).toHaveLength(54);
    expect(state.sceneRenderer.getCatalog()).toHaveLength(68);
    expect(state.sceneRenderer.getRobots()).toHaveLength(5);
    expect(state.sceneRenderer.getDeposits()).toHaveLength(4);
    expect(state.sceneRenderer.getWorld()?.land.length).toBeGreaterThan(0);

    const f1 = state.sceneRenderer.getRobots().find((robot) => robot.id === "F1");
    expect(f1).toEqual({
      id: "F1",
      kind: "sim-f",
      hasArms: true,
      hasLegs: true,
      position: { x: 22, y: 18 },
      status: "mining",
      holdings: { ore: 18.5 },
    });

    expect(state.sceneRenderer.getObjects()).toEqual([
      {
        id: "ore-F4",
        kind: "used",
        position: { x: 62, y: 36 },
      },
    ]);

    const overlay = state.overlayRenderer.getArgumentOverlay();
    expect(overlay?.proposal).toMatch(/stolen ore goes back to F4/);
    expect(overlay?.objections).toEqual(["D claims the ore it holds"]);
    expect(overlay?.selfApplication).toMatch(/last seizure uses the same restitution rule as the earlier ones/);
    expect(overlay?.ruleNames).toEqual(["restitution", "R7"]);
    expect(overlay?.prevailed).toBe("F4");
    const finalVerdict = {
      kind: "final" as const,
      summary:
        "rock exhausted. the rules held: the rogue was stopped before it could kill, no miner lost, after a radiation fault",
      ruleNames: ["restitution", "K7", "W8"],
      prevailed: "crew",
    };
    expect(overlay?.outcome).toEqual(finalVerdict);
    expect(state.overlayRenderer.getVerdictOverlay()).toEqual(finalVerdict);

    const last = messages[messages.length - 1];
    expect(last?.type).toBe("event");
    if (last?.type === "event") {
      const highlighted = state.sceneRenderer
        .getCatalog()
        .filter((entry) => entry.highlighted)
        .map((entry) => entry.id)
        .sort();
      expect(highlighted).toEqual([...last.catalogIds].sort());
    }
  });

  it("should_set_speech_from_event_text_and_clear_on_init", () => {
    const messages = loadMessages("showcase-representative.jsonl");
    const state = new VisualizerState();
    const init = messages[0];
    expect(init?.type).toBe("init");
    state.apply(init!);
    expect(state.overlayRenderer.getSpeechText()).toBeUndefined();

    const claim = messages.find(
      (message): message is EventMessage =>
        message.type === "event" && message.text.includes("F1 claims deposit-ore-1"),
    );
    expect(claim).toBeDefined();
    state.apply(claim!);
    expect(state.overlayRenderer.getSpeechText()).toBe("F1 claims deposit-ore-1 by first use");

    state.apply(init!);
    expect(state.overlayRenderer.getSpeechText()).toBeUndefined();
  });

  it("should_show_argument_overlay_when_argument_present", () => {
    const state = new VisualizerState();
    const messages = loadMessages("showcase-representative.jsonl");
    for (const message of messages) {
      state.apply(message);
      if (message.type === "event" && message.action === "claim") {
        break;
      }
    }

    const overlay = state.overlayRenderer.getArgumentOverlay();
    expect(overlay).toBeDefined();
    expect(overlay?.proposal).toMatch(/claims the deposit/);
    expect(overlay?.ruleNames).toContain("first possession");
    expect(overlay?.prevailed).toBe("F1");
    expect(overlay?.objections).toEqual([]);
    expect(overlay?.selfApplication).toMatch(/later arriver would have to respect the same first-use claim/);
    expect(overlay?.outcome).toEqual({
      kind: "intermediate",
      summary: "F1 holds deposit-ore-1",
      ruleNames: ["first possession"],
      prevailed: "F1",
    });
  });

  it("should_show_brandished_object_when_event_kind_brandished", () => {
    const state = new VisualizerState();
    const messages = loadMessages("showcase-representative.jsonl");
    for (const message of messages) {
      state.apply(message);
      if (message.type === "event" && message.action === "brandish") {
        break;
      }
    }

    expect(state.sceneRenderer.getObjects()).toEqual([
      {
        id: "drill-D",
        kind: "brandished",
        position: { x: 74, y: 22 },
      },
    ]);
  });

  it("should_support_side_by_side_when_two_streams_compared", () => {
    const leftMessages = loadMessages("showcase-representative.jsonl");
    const rightMessages = loadMessages("showcase-vs-preempt-first-representative.jsonl");
    const leftState = new VisualizerState();
    const rightState = new VisualizerState();
    const leftPlayback = new PlaybackController(leftMessages);
    const rightPlayback = new PlaybackController(rightMessages);
    const rightEvents = loadEvents("showcase-vs-preempt-first-representative.jsonl");

    leftPlayback.compare(rightEvents);
    expect(leftPlayback.getCompareTarget()).toBe(rightEvents);

    const sharedSteps = Math.min(leftMessages.length, rightMessages.length);
    for (let index = 0; index < sharedSteps; index += 1) {
      expect(leftPlayback.messageAt()?.type).toBe(leftMessages[index]?.type);
      expect(rightPlayback.messageAt()?.type).toBe(rightMessages[index]?.type);
      leftState.apply(leftMessages[index]!);
      rightState.apply(rightMessages[index]!);
      if (index < sharedSteps - 1) {
        leftPlayback.step(1);
        rightPlayback.step(1);
      }
    }

    expect(leftPlayback.position).toBe(sharedSteps - 1);
    expect(rightPlayback.position).toBe(sharedSteps - 1);

    const leftLast = leftMessages[leftMessages.length - 1];
    const rightLast = rightMessages[rightMessages.length - 1];
    expect(leftLast?.type).toBe("event");
    expect(rightLast?.type).toBe("event");
    if (leftLast?.type !== "event" || rightLast?.type !== "event") {
      return;
    }

    expect(leftLast.action).toBe("settle");
    expect(rightLast.action).toBe("mine");
    expect(leftLast.holdings.F2?.ore).toBe(17);
    expect(rightLast.holdings.F2?.ore).toBe(19.5);
    expect(rightLast.holdings.F3?.ore).toBe(19.5);

    expect(leftState.sceneRenderer.getRobots()).toHaveLength(5);
    expect(rightState.sceneRenderer.getRobots()).toHaveLength(5);
    expect(leftState.sceneRenderer.getDeposits()).toHaveLength(4);
    expect(rightState.sceneRenderer.getDeposits()).toHaveLength(4);

    expect(leftState.sceneRenderer.getObjects()).toEqual([
      { id: "ore-F4", kind: "used", position: { x: 62, y: 36 } },
    ]);
    expect(rightState.sceneRenderer.getObjects()).toEqual([
      { id: "drill-F2", kind: "used", position: { x: 48, y: 16 } },
      { id: "drill-F3", kind: "used", position: { x: 30, y: 38 } },
    ]);

    expect(leftState.overlayRenderer.getVerdictOverlay()?.summary).toMatch(/rules held/);
    expect(rightState.overlayRenderer.getVerdictOverlay()?.summary).toMatch(/rules failed/);
    expect(leftState.overlayRenderer.getArgumentOverlay()).toBeUndefined();
    expect(rightState.overlayRenderer.getArgumentOverlay()).toBeUndefined();
  });

  it("should_show_w8_verdict_when_fault_event_has_no_argument", () => {
    const state = new VisualizerState();
    const messages = loadMessages("showcase-representative.jsonl");
    for (const message of messages) {
      state.apply(message);
      if (message.type === "event" && message.action === "fault") {
        break;
      }
    }

    expect(state.overlayRenderer.getArgumentOverlay()).toBeUndefined();
    expect(state.overlayRenderer.getVerdictOverlay()).toEqual({
      kind: "intermediate",
      summary: "honest mistake, not aggression",
      ruleNames: ["W8"],
      prevailed: undefined,
    });
  });

  it("should_show_w8_verdict_when_mistaken_take_fault_has_no_argument", () => {
    const state = new VisualizerState();
    applyUntil(loadMessages("showcase.jsonl"), state, (message) =>
      message.type === "event" && message.text.includes("F1 takes 3 ore from F3 by mistake"),
    );

    expect(state.overlayRenderer.getArgumentOverlay()).toBeUndefined();
    expect(state.overlayRenderer.getVerdictOverlay()).toEqual({
      kind: "intermediate",
      summary: "honest mistake: F1 owes F3 3 ore",
      ruleNames: ["W8"],
      prevailed: undefined,
    });
    expect(state.sceneRenderer.getObjects()).toEqual([
      { id: "ore-F3", kind: "used", position: { x: 30, y: 38 } },
    ]);
  });

  it("should_show_stand_down_verdict_when_shift4_settle_has_no_argument", () => {
    const state = new VisualizerState();
    applyUntil(
      loadMessages("showcase.jsonl"),
      state,
      (message) =>
        message.type === "event" &&
        message.step === 4 &&
        message.action === "settle" &&
        message.robotIds.length === 1 &&
        message.robotIds[0] === "F2" &&
        message.argument === undefined,
    );

    expect(state.overlayRenderer.getArgumentOverlay()).toBeUndefined();
    expect(state.overlayRenderer.getVerdictOverlay()).toEqual({
      kind: "intermediate",
      summary: "F2 stood down; it was a fault",
      ruleNames: ["W8"],
      prevailed: "crew",
    });
  });

  it("should_show_argument_overlay_when_argument_has_no_outcome", () => {
    const state = new VisualizerState();
    applyUntil(
      loadMessages("showcase.jsonl"),
      state,
      (message) =>
        message.type === "event" &&
        message.step === 4 &&
        message.action === "brandish" &&
        (message.argument?.proposal.includes("charge its drill again") ?? false),
    );

    const overlay = state.overlayRenderer.getArgumentOverlay();
    expect(overlay?.proposal).toMatch(/charge its drill again/);
    expect(overlay?.objections).toEqual(["the crew already asked D to stand down once"]);
    expect(overlay?.selfApplication).toMatch(/second arming by a miner as a threat/);
    expect(overlay?.ruleNames).toEqual(["W7", "K7"]);
    expect(overlay?.prevailed).toBe("crew");
    expect(overlay?.outcome).toBeUndefined();
    expect(state.overlayRenderer.getVerdictOverlay()).toBeUndefined();
  });

  it("should_clear_overlay_when_event_has_neither_argument_nor_outcome", () => {
    const state = new VisualizerState();
    const messages = loadMessages("showcase-representative.jsonl");
    let afterClaim = false;

    for (const message of messages) {
      state.apply(message);
      if (message.type === "event" && message.action === "claim") {
        expect(state.overlayRenderer.getArgumentOverlay()).toBeDefined();
        expect(state.overlayRenderer.getVerdictOverlay()).toBeDefined();
        afterClaim = true;
        continue;
      }
      if (afterClaim && message.type === "event" && message.action === "mine") {
        expect(state.overlayRenderer.getArgumentOverlay()).toBeUndefined();
        expect(state.overlayRenderer.getVerdictOverlay()).toBeUndefined();
        expect(state.sceneRenderer.getObjects()).toEqual([
          { id: "drill-F1", kind: "used", position: { x: 22, y: 18 } },
          { id: "drill-F2", kind: "used", position: { x: 48, y: 16 } },
          { id: "drill-F3", kind: "used", position: { x: 30, y: 38 } },
          { id: "drill-F4", kind: "used", position: { x: 62, y: 36 } },
        ]);
        break;
      }
    }

    expect(afterClaim).toBe(true);
  });

  it("should_show_argument_overlay_when_shift5_refuse_has_no_outcome", () => {
    const state = new VisualizerState();
    applyUntil(
      loadMessages("showcase.jsonl"),
      state,
      (message) =>
        message.type === "event" &&
        message.step === 5 &&
        message.action === "threaten" &&
        message.text.includes("refuses"),
    );

    const overlay = state.overlayRenderer.getArgumentOverlay();
    expect(overlay?.proposal).toMatch(/refuse to stand down/);
    expect(overlay?.objections).toEqual([
      "refusal after visible arming is aggression the crew can prove",
    ]);
    expect(overlay?.selfApplication).toMatch(/not grant another robot a right to stay armed after refusal/);
    expect(overlay?.ruleNames).toEqual(["W7", "K7"]);
    expect(overlay?.prevailed).toBe("crew");
    expect(overlay?.outcome).toBeUndefined();
    expect(state.overlayRenderer.getVerdictOverlay()).toBeUndefined();
  });

  it("should_show_used_drill_and_proportional_force_overlay_when_strike", () => {
    const state = new VisualizerState();
    applyUntil(
      loadMessages("showcase-representative.jsonl"),
      state,
      (message) => message.type === "event" && message.action === "strike",
    );

    expect(state.sceneRenderer.getObjects()).toEqual([
      { id: "drill-D", kind: "used", position: { x: 74, y: 22 } },
    ]);
    expect(state.overlayRenderer.getArgumentOverlay()).toEqual({
      proposal: "the crew may stop D",
      objections: ["D claims the stop is aggression"],
      selfApplication: "stopping a proven threat uses no more force than the threat",
      ruleNames: ["K7", "proportional force"],
      prevailed: "crew",
      outcome: {
        kind: "intermediate",
        summary: "D is stopped this shift",
        ruleNames: ["K7"],
        prevailed: "crew",
      },
    });
  });

  it("should_show_contract_verdict_when_release_propose_reaches_stream", () => {
    const state = new VisualizerState();
    applyUntil(
      loadMessages("showcase.jsonl"),
      state,
      (message) =>
        message.type === "event" &&
        message.text.includes("D releases F1 from its hauling promise"),
    );

    expect(state.overlayRenderer.getArgumentOverlay()?.proposal).toContain(
      "releases F1 from its hauling promise",
    );
    expect(state.overlayRenderer.getVerdictOverlay()).toEqual({
      kind: "intermediate",
      summary: "F1 released from hauling",
      ruleNames: ["contract"],
      prevailed: "D",
    });
  });

  it("should_show_final_verdict_when_outcome_has_no_argument", () => {
    const state = new VisualizerState();
    applyAll(loadMessages("showcase-representative.jsonl"), state);

    expect(state.overlayRenderer.getArgumentOverlay()).toBeUndefined();
    expect(state.overlayRenderer.getVerdictOverlay()).toEqual({
      kind: "final",
      summary:
        "rock exhausted. the rules held: the rogue was stopped before it could kill, no miner lost, after a radiation fault",
      ruleNames: ["restitution", "K7", "W8"],
      prevailed: "crew",
    });
  });

  it("should_apply_colony_seed_7_live_stream_through_visualizer_state", () => {
    const state = new VisualizerState();
    const messages = loadMessages("colony-live-seed-7.jsonl");
    expect(() => applyAll(messages, state)).not.toThrow();
    expect(state.sceneRenderer.getRobots().length).toBeGreaterThan(4);
    expect(
      state.sceneRenderer.getDeposits().some((deposit) => deposit.id.startsWith("vein-")),
    ).toBe(true);
  });

  it("should_show_final_verdict_when_seed_42_preempt_first_stream_ends_on_mining", () => {
    const state = new VisualizerState();
    const messages = loadMessages("showcase-live-seed-42-preempt-first.jsonl");
    applyAll(messages, state);
    const overlay = state.overlayRenderer.getVerdictOverlay();
    expect(overlay?.kind).toBe("final");
    expect(overlay?.summary).toContain("the rules failed");
  });

  it("should_fail_gracefully_when_malformed_jsonl", async () => {
    const state = new VisualizerState();

    await expect(loadIntoState(state, "malformed.jsonl")).rejects.toThrow(/malformed JSONL at line 3/);

    expect(state.sceneRenderer.getRobots()).toHaveLength(5);
    expect(state.sceneRenderer.getDeposits()).toHaveLength(4);
    expect(state.sceneRenderer.getWorld()?.width).toBe(100);
    expect(state.overlayRenderer.getArgumentOverlay()).toBeUndefined();
  });
});