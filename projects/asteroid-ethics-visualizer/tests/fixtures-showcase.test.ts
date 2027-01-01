import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import {
  CLOSED_ACTION_KINDS,
  loadFixture,
  parseJsonl,
  positionsChangeOnlyOnMove,
  type JsonRecord,
} from "./jsonl";

const fixturesDir = join(dirname(fileURLToPath(import.meta.url)), "..", "fixtures");

function eventByText(messages: JsonRecord[], text: string): JsonRecord {
  const hit = messages.find((msg) => msg.type === "event" && String(msg.text).includes(text));
  expect(hit).toBeDefined();
  return hit!;
}

function eventAt(
  messages: JsonRecord[],
  step: number,
  opts: { action?: string; textIncludes?: string } = {},
): JsonRecord {
  const hit = messages.find((msg) => {
    if (msg.type !== "event" || msg.step !== step) {
      return false;
    }
    if (opts.action && msg.action !== opts.action) {
      return false;
    }
    if (opts.textIncludes && !String(msg.text).includes(opts.textIncludes)) {
      return false;
    }
    return true;
  });
  expect(hit).toBeDefined();
  return hit!;
}

describe("showcase fixture schema", () => {
  it("should_match_seed7_status_transitions_when_showcase_jsonl_loaded", () => {
    const messages = loadFixture("showcase.jsonl", fixturesDir);
    const checks: { text: string; statuses: Record<string, string> }[] = [
      { text: "F2 twitches its drill", statuses: { F2: "armed" } },
      {
        text: "F2 is asked to stand down and does: it was a fault",
        statuses: { F2: "mining", D: "armed" },
      },
      { text: "D is asked to stand down and refuses", statuses: { D: "idle" } },
      { text: "F1 takes 3 ore from F3 by mistake", statuses: { F1: "owes ore" } },
      { text: "mining: F1 +1.5 busy · F2 +3 · F3 +3 · F4 +3 · D idle", statuses: { D: "idle" } },
      { text: "D takes 5 of F3's 10 ore", statuses: { D: "holds loot" } },
      { text: "F3 pardons D", statuses: { D: "holds loot" } },
      { text: "the others stop D", statuses: { D: "stopped" } },
      { text: "proven an aggressor: D", statuses: { D: "stopped" } },
      { text: "F4 gets its 9.5 ore back from D (restitution)", statuses: { D: "holds loot" } },
    ];

    for (const { text, statuses } of checks) {
      const ev =
        text === "F2 is asked to stand down and does: it was a fault"
          ? eventAt(messages, 2, { action: "settle", textIncludes: "stand down and does" })
          : eventByText(messages, text);
      for (const [rid, want] of Object.entries(statuses)) {
        const got = (ev.statuses as Record<string, string>)[rid];
        expect(got, `after "${text}" ${rid}`).toBe(want);
      }
    }
  });

  it("should_match_remaining_seed7_status_holds_when_showcase_jsonl_loaded", () => {
    const messages = loadFixture("showcase.jsonl", fixturesDir);
    const checks: {
      step: number;
      action?: string;
      textIncludes?: string;
      statuses: Record<string, string>;
    }[] = [
      { step: 1, action: "mine", statuses: { F2: "armed" } },
      { step: 3, action: "mine", statuses: { F2: "armed" } },
      { step: 2, action: "settle", textIncludes: "stand down and does", statuses: { D: "armed" } },
      { step: 3, action: "settle", textIncludes: "repays", statuses: { F1: "owes ore" } },
      { step: 3, action: "fault", textIncludes: "twitches", statuses: { F1: "owes ore" } },
      { step: 5, action: "threaten", textIncludes: "refuses", statuses: { D: "idle" } },
      { step: 4, action: "settle", textIncludes: "pardons D", statuses: { D: "holds loot" } },
      {
        step: 4,
        action: "propose",
        textIncludes: "F4 asks F2 to do the hauling for F4",
        statuses: { D: "holds loot" },
      },
      { step: 6, action: "settle", textIncludes: "D is pardoned", statuses: { D: "idle" } },
      { step: 6, action: "propose", textIncludes: "F2 cuts ties with F1", statuses: { D: "idle" } },
    ];

    for (const { step, action, textIncludes, statuses } of checks) {
      const ev = eventAt(messages, step, {
        ...(action !== undefined ? { action } : {}),
        ...(textIncludes !== undefined ? { textIncludes } : {}),
      });
      for (const [rid, want] of Object.entries(statuses)) {
        const got = (ev.statuses as Record<string, string>)[rid];
        expect(got, `step ${step} ${rid}`).toBe(want);
      }
    }
  });

  it("should_match_full_run_statuses_when_showcase_representative_loaded", () => {
    const full = loadFixture("showcase.jsonl", fixturesDir);
    const rep = loadFixture("showcase-representative.jsonl", fixturesDir);
    const paired = [
      { text: "D takes 5 of F3's 10 ore", robots: ["F1", "F2", "D"] },
      { step: 3, action: "mine", robots: ["F2", "D"] },
      { text: "the others stop D", robots: ["F2", "D"] },
      { text: "F4 gets its 9.5 ore back from D (restitution)", robots: ["F2", "D"] },
    ] as const;

    for (const pair of paired) {
      const fullEv =
        "text" in pair
          ? eventByText(full, pair.text)
          : eventAt(full, pair.step, { action: pair.action });
      const repEv =
        "text" in pair
          ? eventByText(rep, pair.text)
          : eventAt(rep, pair.step, { action: pair.action });
      for (const rid of pair.robots) {
        const fullStatuses = fullEv.statuses as Record<string, string>;
        const repStatuses = repEv.statuses as Record<string, string> | undefined;
        expect(repStatuses?.[rid]).toBe(fullStatuses[rid]);
      }
    }
  });

  it("should_keep_full_run_positions_stable_except_on_move", () => {
    positionsChangeOnlyOnMove(loadFixture("showcase.jsonl", fixturesDir));
    positionsChangeOnlyOnMove(loadFixture("showcase-vs-preempt-first.jsonl", fixturesDir));
  });

  it("should_fail_parse_when_malformed_jsonl_loaded", () => {
    const text = readFileSync(join(fixturesDir, "malformed.jsonl"), "utf8");
    expect(() => parseJsonl(text)).toThrow(/malformed JSONL at line 3/);
  });

  it("should_expose_unknown_action_when_invalid_action_fixture_loaded", () => {
    const messages = loadFixture("invalid-action.jsonl", fixturesDir);
    const ev = messages.find((msg) => msg.type === "event");
    expect(ev?.action).toBe("explode");
    expect(CLOSED_ACTION_KINDS.has(String(ev?.action))).toBe(false);
  });

  it("should_expose_false_morphology_flags_when_mixed_init_loaded", () => {
    const init = loadFixture("mixed-morphology-init.jsonl", fixturesDir)[0]!;
    const robots = init.robots as {
      id: string;
      morphology: { hasArms: boolean; hasLegs: boolean };
    }[];
    const f3 = robots.find((r) => r.id === "F3");
    const d = robots.find((r) => r.id === "D");
    expect(f3?.morphology.hasLegs).toBe(false);
    expect(d?.morphology.hasArms).toBe(false);
    expect(f3?.morphology.hasArms).toBe(true);
    expect(d?.morphology.hasLegs).toBe(true);
  });
});