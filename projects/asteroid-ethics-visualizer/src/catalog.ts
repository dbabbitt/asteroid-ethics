export const ROBOT_KINDS = [
  "sim-f",
  "sim-d",
  "sim-drone",
  "colony-robot",
  "colony-drone",
  "colony-good",
] as const;

export type RobotKind = (typeof ROBOT_KINDS)[number];

export const AFFORDANCE_KINDS = [
  "locomotion",
  "manipulation",
  "mining-work-tools",
  "cargo-hold",
  "power",
  "force",
  "visible-arming",
  "sight",
  "speech-argument",
  "repair",
  "construction",
  "operator-guardian-link",
] as const;

export type AffordanceKind = (typeof AFFORDANCE_KINDS)[number];

export const COLONY_ACTS = [
  "Goes",
  "Uses",
  "Marks",
  "Leaves",
  "Gathers",
  "Eats",
  "Gives",
  "Sells",
  "Takes",
  "Demands",
  "Strikes",
  "Aims",
  "Asks",
  "StandsDown",
  "Refuses",
  "Disarms",
  "Holds",
  "Releases",
  "Gags",
  "Frees",
  "Accuses",
  "Cuts",
  "Queues",
  "Speaks",
  "Repays",
  "Pardons",
  "Collects",
  "Adopts",
  "Hands",
  "Abandons",
  "Repairs",
  "Harms",
  "Sends",
  "Builds",
  "TakesUp",
  "Scraps",
  "Wills",
  "Hires",
  "Joins",
  "Quits",
] as const;

export type ColonyAct = (typeof COLONY_ACTS)[number];

export const CATALOG_CATEGORIES = [
  "robot-kind",
  "affordance",
  "action-kind",
  "colony-act",
] as const;

export type CatalogCategory = (typeof CATALOG_CATEGORIES)[number];

export const CATALOG_REPRESENTATIONS = ["manipulator", "icon", "movement"] as const;

export type CatalogRepresentation = (typeof CATALOG_REPRESENTATIONS)[number];

export interface CatalogObject {
  readonly id: string;
  readonly category: CatalogCategory;
  readonly key: string;
  readonly representation: CatalogRepresentation;
  readonly position?: { readonly x: number; readonly y: number };
}

function colonyCatalogId(act: ColonyAct): string {
  const kebab = act.replace(/([a-z])([A-Z])/g, "$1-$2").toLowerCase();
  return `colony-${kebab}`;
}

function actionCatalogId(action: string): string {
  return `action-${action}`;
}

function affordanceCatalogId(kind: AffordanceKind): string {
  return `affordance-${kind}`;
}

function kindCatalogId(kind: RobotKind): string {
  return `kind-${kind}`;
}

const AFFORDANCE_REPRESENTATION: Record<AffordanceKind, CatalogRepresentation> = {
  locomotion: "movement",
  manipulation: "manipulator",
  "mining-work-tools": "manipulator",
  "cargo-hold": "icon",
  power: "icon",
  force: "manipulator",
  "visible-arming": "manipulator",
  sight: "icon",
  "speech-argument": "icon",
  repair: "manipulator",
  construction: "icon",
  "operator-guardian-link": "icon",
};

const ACTION_REPRESENTATION: Record<string, CatalogRepresentation> = {
  mine: "movement",
  claim: "icon",
  threaten: "manipulator",
  propose: "icon",
  strike: "manipulator",
  settle: "icon",
  fault: "icon",
  brandish: "manipulator",
  use: "manipulator",
  move: "movement",
};

const COLONY_ACT_REPRESENTATION: Record<ColonyAct, CatalogRepresentation> = {
  Goes: "movement",
  Uses: "movement",
  Marks: "icon",
  Leaves: "icon",
  Gathers: "manipulator",
  Eats: "icon",
  Gives: "manipulator",
  Sells: "manipulator",
  Takes: "manipulator",
  Demands: "manipulator",
  Strikes: "manipulator",
  Aims: "manipulator",
  Asks: "icon",
  StandsDown: "manipulator",
  Refuses: "icon",
  Disarms: "manipulator",
  Holds: "manipulator",
  Releases: "manipulator",
  Gags: "manipulator",
  Frees: "manipulator",
  Accuses: "icon",
  Cuts: "icon",
  Queues: "icon",
  Speaks: "icon",
  Repays: "manipulator",
  Pardons: "icon",
  Collects: "manipulator",
  Adopts: "manipulator",
  Hands: "manipulator",
  Abandons: "icon",
  Repairs: "manipulator",
  Harms: "manipulator",
  Sends: "manipulator",
  Builds: "manipulator",
  TakesUp: "manipulator",
  Scraps: "manipulator",
  Wills: "icon",
  Hires: "manipulator",
  Joins: "icon",
  Quits: "icon",
};

export const FULL_CATALOG: readonly CatalogObject[] = [
  ...ROBOT_KINDS.map((key) => ({
    id: kindCatalogId(key),
    category: "robot-kind" as const,
    key,
    representation: "icon" as const,
  })),
  ...AFFORDANCE_KINDS.map((key) => ({
    id: affordanceCatalogId(key),
    category: "affordance" as const,
    key,
    representation: AFFORDANCE_REPRESENTATION[key],
  })),
  ...(
    [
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
    ] as const
  ).map((key) => ({
    id: actionCatalogId(key),
    category: "action-kind" as const,
    key,
    representation: ACTION_REPRESENTATION[key],
  })),
  ...COLONY_ACTS.map((key) => ({
    id: colonyCatalogId(key),
    category: "colony-act" as const,
    key,
    representation: COLONY_ACT_REPRESENTATION[key],
  })),
];

export const KNOWN_CATALOG_IDS = new Set(FULL_CATALOG.map((entry) => entry.id));

export function isRobotKind(value: string): value is RobotKind {
  return (ROBOT_KINDS as readonly string[]).includes(value);
}

export function isAffordanceKind(value: string): value is AffordanceKind {
  return (AFFORDANCE_KINDS as readonly string[]).includes(value);
}

export function isColonyAct(value: string): value is ColonyAct {
  return (COLONY_ACTS as readonly string[]).includes(value);
}

export function isCatalogCategory(value: string): value is CatalogCategory {
  return (CATALOG_CATEGORIES as readonly string[]).includes(value);
}

export function isCatalogRepresentation(value: string): value is CatalogRepresentation {
  return (CATALOG_REPRESENTATIONS as readonly string[]).includes(value);
}

export function assertKnownCatalogId(id: string, label: string): void {
  if (!KNOWN_CATALOG_IDS.has(id)) {
    throw new Error(`unknown catalog id: ${id} at ${label}`);
  }
}

function colonyActCatalogId(act: ColonyAct): string | undefined {
  return FULL_CATALOG.find((entry) => entry.category === "colony-act" && entry.key === act)?.id;
}

const CLAIM_AFFORDANCE_OPTIONS: readonly AffordanceKind[] = [
  "mining-work-tools",
  "speech-argument",
];

const DEMANDS_AFFORDANCE_OPTIONS: readonly AffordanceKind[] = [
  "cargo-hold",
  "force",
  "visible-arming",
];

/** Visualizer action kinds (affordance research §5). */
const ACTION_REQUIRED_AFFORDANCES: Record<string, readonly AffordanceKind[]> = {
  mine: ["mining-work-tools"],
  claim: ["mining-work-tools", "speech-argument"],
  threaten: ["visible-arming"],
  propose: ["speech-argument"],
  strike: ["force"],
  settle: ["cargo-hold", "speech-argument"],
  fault: ["visible-arming", "speech-argument"],
  brandish: ["manipulation", "visible-arming"],
  use: ["manipulation", "mining-work-tools"],
  move: ["locomotion"],
};

/** Colony unit acts (affordance research §7). */
export const COLONY_ACT_REQUIRED_AFFORDANCES: Record<ColonyAct, readonly AffordanceKind[]> = {
  Goes: ["locomotion"],
  Uses: ["locomotion", "mining-work-tools", "cargo-hold"],
  Marks: ["speech-argument"],
  Leaves: ["speech-argument"],
  Gathers: ["manipulation", "cargo-hold"],
  Eats: ["power", "cargo-hold"],
  Gives: ["speech-argument", "manipulation", "cargo-hold"],
  Sells: ["speech-argument", "manipulation", "cargo-hold"],
  Takes: ["manipulation", "cargo-hold"],
  Demands: ["cargo-hold", "force"],
  Strikes: ["force"],
  Aims: ["visible-arming", "sight"],
  Asks: ["speech-argument", "sight"],
  StandsDown: ["visible-arming"],
  Refuses: ["speech-argument", "visible-arming"],
  Disarms: ["visible-arming"],
  Holds: ["force", "manipulation"],
  Releases: ["manipulation"],
  Gags: ["manipulation"],
  Frees: ["manipulation"],
  Accuses: ["speech-argument"],
  Cuts: ["speech-argument"],
  Queues: ["speech-argument", "locomotion"],
  Speaks: ["speech-argument"],
  Repays: ["cargo-hold"],
  Pardons: ["speech-argument"],
  Collects: ["manipulation", "cargo-hold", "sight"],
  Adopts: ["speech-argument", "operator-guardian-link"],
  Hands: ["operator-guardian-link"],
  Abandons: ["operator-guardian-link"],
  Repairs: ["repair", "cargo-hold"],
  Harms: ["force"],
  Sends: ["operator-guardian-link", "manipulation"],
  Builds: ["construction", "cargo-hold", "speech-argument"],
  TakesUp: ["manipulation"],
  Scraps: ["manipulation", "cargo-hold"],
  Wills: ["speech-argument"],
  Hires: ["speech-argument", "cargo-hold"],
  Joins: ["speech-argument", "cargo-hold"],
  Quits: ["speech-argument", "cargo-hold"],
};

function isBreachFaultText(text: string): boolean {
  const lower = text.toLowerCase();
  return lower.includes("break") || lower.includes("breach");
}

function faultAffordancesForText(text: string): readonly AffordanceKind[] {
  const lower = text.toLowerCase();
  if (lower.includes("takes") && lower.includes("mistake")) {
    return ["manipulation", "speech-argument"];
  }
  if (text.includes("twitches its drill")) {
    return ["visible-arming", "speech-argument"];
  }
  if (isBreachFaultText(text)) {
    return ["speech-argument"];
  }
  return ACTION_REQUIRED_AFFORDANCES.fault!;
}

function sortedAffordanceKinds(kinds: readonly AffordanceKind[]): AffordanceKind[] {
  return kinds.slice().sort();
}

function affordanceListsEqual(
  left: readonly AffordanceKind[],
  right: readonly AffordanceKind[],
): boolean {
  return left.length === right.length && left.every((kind, index) => kind === right[index]);
}

function claimAffordancesMatch(affordances: readonly AffordanceKind[]): boolean {
  const sorted = sortedAffordanceKinds(affordances);
  if (sorted.length === 0) {
    return false;
  }
  return sorted.every((kind) => CLAIM_AFFORDANCE_OPTIONS.includes(kind));
}

function demandsAffordancesMatch(affordances: readonly AffordanceKind[]): boolean {
  const sorted = sortedAffordanceKinds(affordances);
  if (sorted.length === 0) {
    return false;
  }
  if (!sorted.every((kind) => DEMANDS_AFFORDANCE_OPTIONS.includes(kind))) {
    return false;
  }
  if (!sorted.includes("cargo-hold")) {
    return false;
  }
  return sorted.includes("force") || sorted.includes("visible-arming");
}

export function affordancesSatisfyResearch(
  action: string,
  text: string,
  colonyAct: ColonyAct | undefined,
  affordances: readonly AffordanceKind[],
): boolean {
  if (colonyAct === "Demands") {
    return demandsAffordancesMatch(affordances);
  }
  if (colonyAct !== undefined) {
    const required = sortedAffordanceKinds(COLONY_ACT_REQUIRED_AFFORDANCES[colonyAct]);
    return affordanceListsEqual(sortedAffordanceKinds(affordances), required);
  }
  if (action === "claim") {
    return claimAffordancesMatch(affordances);
  }
  if (action === "fault") {
    const required = sortedAffordanceKinds(faultAffordancesForText(text));
    return affordanceListsEqual(sortedAffordanceKinds(affordances), required);
  }
  const required = ACTION_REQUIRED_AFFORDANCES[action];
  if (required === undefined) {
    return false;
  }
  return affordanceListsEqual(sortedAffordanceKinds(affordances), sortedAffordanceKinds(required));
}

export function requiredEventAffordances(
  action: string,
  text: string,
  colonyAct?: ColonyAct,
): readonly AffordanceKind[] {
  if (colonyAct === "Demands") {
    return sortedAffordanceKinds(COLONY_ACT_REQUIRED_AFFORDANCES.Demands);
  }
  if (colonyAct !== undefined) {
    return sortedAffordanceKinds(COLONY_ACT_REQUIRED_AFFORDANCES[colonyAct]);
  }
  if (action === "claim") {
    return sortedAffordanceKinds(CLAIM_AFFORDANCE_OPTIONS);
  }
  if (action === "fault") {
    return sortedAffordanceKinds(faultAffordancesForText(text));
  }
  const required = ACTION_REQUIRED_AFFORDANCES[action];
  if (required === undefined) {
    throw new Error(`missing action affordance mapping for ${action}`);
  }
  return sortedAffordanceKinds(required);
}

export function expectedCatalogIds(
  robotKind: RobotKind,
  action: string,
  affordances: readonly AffordanceKind[],
  colonyAct?: ColonyAct,
): readonly string[] {
  const ids = [
    kindCatalogId(robotKind),
    actionCatalogId(action),
    ...affordances.map((affordance) => affordanceCatalogId(affordance)),
  ];
  if (colonyAct !== undefined) {
    const colonyId = colonyActCatalogId(colonyAct);
    if (colonyId !== undefined) {
      ids.push(colonyId);
    }
  }
  return ids.slice().sort();
}