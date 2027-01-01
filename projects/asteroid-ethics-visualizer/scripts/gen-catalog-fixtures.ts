import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { FULL_CATALOG, expectedCatalogIds } from "../src/catalog.ts";

const fixturesDir = join(dirname(fileURLToPath(import.meta.url)), "..", "fixtures");

const minimalWorld = {
  width: 100,
  height: 60,
  land: [
    {
      id: "asteroid-surface",
      kind: "regolith",
      points: [
        { x: 6, y: 10 },
        { x: 94, y: 28 },
        { x: 72, y: 56 },
        { x: 4, y: 22 },
      ],
    },
  ],
};

function catalogInit(robots: unknown[] = []) {
  return {
    type: "init",
    schemaVersion: "1",
    seed: 0,
    options: "--catalog",
    world: minimalWorld,
    deposits: [],
    robots,
    sceneObjects: FULL_CATALOG,
  };
}

writeFileSync(
  join(fixturesDir, "catalog-objects.json"),
  `${JSON.stringify(FULL_CATALOG, null, 0)}\n`,
  "utf8",
);

writeFileSync(
  join(fixturesDir, "catalog-full-init.jsonl"),
  `${JSON.stringify(catalogInit())}\n`,
  "utf8",
);

const highlightInit = catalogInit([
  {
    id: "F1",
    kind: "sim-f",
    owner: "Helix Mining",
    role: "miner",
    position: { x: 22, y: 18 },
    morphology: { hasArms: true, hasLegs: true },
    status: "mining",
    holdings: { ore: 4 },
  },
]);

const claimEvent = {
  type: "event",
  step: 0,
  action: "claim",
  robotKind: "sim-f",
  affordances: ["speech-argument", "mining-work-tools"],
  catalogIds: [...expectedCatalogIds("sim-f", "claim", ["speech-argument", "mining-work-tools"])],
  robotIds: ["F1"],
  objects: [],
  forceLevel: 0,
  text: "F1 claims deposit-ore-1 by first use",
  holdings: { F1: { ore: 4 } },
  positions: { F1: { x: 22, y: 18 } },
  statuses: { F1: "mining" },
};

writeFileSync(
  join(fixturesDir, "catalog-highlight-event.jsonl"),
  `${JSON.stringify(highlightInit)}\n${JSON.stringify(claimEvent)}\n`,
  "utf8",
);

const collectsEvent = {
  type: "event",
  step: 1,
  action: "settle",
  robotKind: "sim-f",
  colonyAct: "Collects",
  affordances: ["manipulation", "cargo-hold", "sight"],
  catalogIds: [
    ...expectedCatalogIds("sim-f", "settle", ["manipulation", "cargo-hold", "sight"], "Collects"),
  ],
  robotIds: ["F1"],
  objects: [],
  forceLevel: 0,
  text: "F1 collects ore it saw taken wrongly",
  holdings: { F1: { ore: 4 } },
  positions: { F1: { x: 22, y: 18 } },
  statuses: { F1: "mining" },
};

writeFileSync(
  join(fixturesDir, "catalog-colony-highlight-event.jsonl"),
  `${JSON.stringify(highlightInit)}\n${JSON.stringify(collectsEvent)}\n`,
  "utf8",
);

const badSceneObjects = FULL_CATALOG.map((entry) => ({ ...entry }));
badSceneObjects[0] = { ...badSceneObjects[0]!, id: "catalog-bogus" };
const badCatalogIdInit = {
  ...catalogInit(),
  sceneObjects: badSceneObjects,
};

const mismatchedRepresentation = FULL_CATALOG.map((entry) => ({ ...entry }));
mismatchedRepresentation[0] = { ...mismatchedRepresentation[0]!, representation: "hologram" };
const badRepresentationInit = {
  ...catalogInit(),
  sceneObjects: mismatchedRepresentation,
};

writeFileSync(join(fixturesDir, "invalid-catalog-id.jsonl"), `${JSON.stringify(badCatalogIdInit)}\n`, "utf8");

writeFileSync(
  join(fixturesDir, "invalid-catalog-representation.jsonl"),
  `${JSON.stringify(badRepresentationInit)}\n`,
  "utf8",
);