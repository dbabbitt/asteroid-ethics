import { readFileSync } from "node:fs";
import { join } from "node:path";

export type JsonRecord = Record<string, unknown>;

export const CLOSED_ACTION_KINDS = new Set([
  "mine",
  "claim",
  "threaten",
  "propose",
  "strike",
  "settle",
  "fault",
  "brandish",
  "use",
  "move",
]);

export function parseJsonl(text: string): JsonRecord[] {
  const lines = text.split(/\r?\n/).filter((line) => line.trim().length > 0);
  return lines.map((line, index) => {
    try {
      return JSON.parse(line) as JsonRecord;
    } catch {
      throw new Error(`malformed JSONL at line ${index + 1}`);
    }
  });
}

export function loadFixture(relativePath: string, fixturesDir: string): JsonRecord[] {
  const text = readFileSync(join(fixturesDir, relativePath), "utf8");
  return parseJsonl(text);
}

export function positionsChangeOnlyOnMove(messages: JsonRecord[]): void {
  let previous: Record<string, { x: number; y: number }> | null = null;

  for (const msg of messages) {
    if (msg.type !== "event") {
      continue;
    }
    const positions = msg.positions as Record<string, { x: number; y: number }>;
    if (previous) {
      const changedIds = (Object.keys(positions) as string[]).filter((rid) => {
        const a = previous![rid];
        const b = positions[rid];
        return (
          a !== undefined &&
          b !== undefined &&
          (a.x !== b.x || a.y !== b.y)
        );
      });
      if (changedIds.length > 0 && msg.action !== "move") {
        throw new Error(
          `position change on non-move action ${String(msg.action)} at step ${String(msg.step)}: ${changedIds.join(",")}`,
        );
      }
    }
    previous = positions;
  }
}