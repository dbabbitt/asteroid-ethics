import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { loadFixture, positionsChangeOnlyOnMove, type JsonRecord } from "./jsonl";

const fixturesDir = join(dirname(fileURLToPath(import.meta.url)), "..", "fixtures");

interface VsManifest {
  readonly schemaVersion: string;
  readonly seed: number;
  readonly left: { readonly path: string };
  readonly right: { readonly path: string };
  readonly representative: { readonly left: string; readonly right: string };
}

function shiftZeroSignature(messages: JsonRecord[]): string[] {
  return messages
    .filter((msg) => msg.type === "event" && msg.step === 0)
    .map((msg) =>
      [
        msg.action,
        (msg.robotIds as string[]).join(","),
        msg.text,
        JSON.stringify(msg.positions),
      ].join("|"),
    );
}

describe("vs showcase fixtures", () => {
  it("should_resolve_both_streams_when_vs_manifest_loaded", () => {
    const manifest = JSON.parse(
      readFileSync(join(fixturesDir, "vs-showcase-preempt-first.json"), "utf8"),
    ) as VsManifest;

    expect(manifest.schemaVersion).toBe("1");
    expect(manifest.seed).toBe(7);

    const left = loadFixture(manifest.left.path, fixturesDir);
    const right = loadFixture(manifest.right.path, fixturesDir);
    const repLeft = loadFixture(manifest.representative.left, fixturesDir);
    const repRight = loadFixture(manifest.representative.right, fixturesDir);

    expect(left[0]?.type).toBe("init");
    expect(right[0]?.type).toBe("init");
    expect(repLeft[0]?.type).toBe("init");
    expect(repRight[0]?.type).toBe("init");

    expect(left[0]?.options).toBe("--showcase --seed 7");
    expect(right[0]?.options).toBe("--showcase --seed 7 --preempt first");
  });

  it("should_match_shift_0_events_when_vs_pair_compared", () => {
    const manifest = JSON.parse(
      readFileSync(join(fixturesDir, "vs-showcase-preempt-first.json"), "utf8"),
    ) as VsManifest;

    const left = loadFixture(manifest.left.path, fixturesDir);
    const right = loadFixture(manifest.right.path, fixturesDir);

    expect(shiftZeroSignature(left)).toEqual(shiftZeroSignature(right));
  });

  it("should_keep_representative_positions_stable_except_on_move", () => {
    positionsChangeOnlyOnMove(loadFixture("showcase-representative.jsonl", fixturesDir));
    positionsChangeOnlyOnMove(loadFixture("showcase-vs-preempt-first-representative.jsonl", fixturesDir));
  });

  it("should_mark_all_mining_drills_used_in_showcase_representative", () => {
    const messages = loadFixture("showcase-representative.jsonl", fixturesDir);
    const mine = messages.find((msg) => msg.action === "mine");
    expect(mine).toBeDefined();
    const objects = mine!.objects as { id: string; kind: string }[];
    expect(objects.map((o) => o.id).sort()).toEqual(
      ["drill-F1", "drill-F2", "drill-F3", "drill-F4"].sort(),
    );
  });
});