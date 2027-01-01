import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { CatalogObject } from "../src/types.ts";

const fixturesDir = join(dirname(fileURLToPath(import.meta.url)), "..", "fixtures");

export function loadSceneObjects(): CatalogObject[] {
  return JSON.parse(readFileSync(join(fixturesDir, "catalog-objects.json"), "utf8")) as CatalogObject[];
}

export function loadInitTemplate(): Record<string, unknown> {
  const line = readFileSync(join(fixturesDir, "mixed-morphology-init.jsonl"), "utf8").split(/\r?\n/)[0];
  return JSON.parse(line!) as Record<string, unknown>;
}