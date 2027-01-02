export {
  ACTION_KINDS,
  AFFORDANCE_KINDS,
  CATALOG_CATEGORIES,
  CATALOG_REPRESENTATIONS,
  COLONY_ACTS,
  FULL_CATALOG,
  KNOWN_CATALOG_IDS,
  ROBOT_KINDS,
  assertKnownCatalogId,
  isActionKind,
  isAffordanceKind,
  isCatalogCategory,
  isCatalogRepresentation,
  isColonyAct,
  isRobotKind,
} from "./catalog.ts";

export type {
  ActionKind,
  AffordanceKind,
  CatalogCategory,
  CatalogObject,
  CatalogRepresentation,
  ColonyAct,
  RobotKind,
} from "./catalog.ts";

import type {
  ActionKind,
  AffordanceKind,
  CatalogObject,
  ColonyAct,
  RobotKind,
} from "./catalog.ts";
import {
  FULL_CATALOG,
  assertKnownCatalogId,
  expectedCatalogIds,
  affordancesSatisfyResearch,
  isActionKind,
  isAffordanceKind,
  isCatalogCategory,
  isCatalogRepresentation,
  isColonyAct,
  isRobotKind,
} from "./catalog.ts";

export {
  affordancesSatisfyResearch,
  expectedCatalogIds,
  requiredEventAffordances,
} from "./catalog.ts";

const CANONICAL_CATALOG_BY_ID = new Map(FULL_CATALOG.map((entry) => [entry.id, entry]));

export const OBJECT_USE_KINDS = ["brandished", "used"] as const;

export type ObjectUseKind = (typeof OBJECT_USE_KINDS)[number];

export interface RobotMorphology {
  readonly hasArms: boolean;
  readonly hasLegs: boolean;
}

export interface ObjectUse {
  readonly id: string;
  readonly kind: ObjectUseKind;
}

export interface Point {
  readonly x: number;
  readonly y: number;
}

export interface LandPolygon {
  readonly id: string;
  readonly kind: string;
  readonly points: readonly Point[];
}

export interface World {
  readonly width: number;
  readonly height: number;
  readonly land: readonly LandPolygon[];
}

export interface Deposit {
  readonly id: string;
  readonly kind: string;
  readonly position: Point;
  readonly amount: number;
}

export interface Robot {
  readonly id: string;
  readonly kind: RobotKind;
  readonly owner: string;
  readonly role: string;
  readonly position: Point;
  readonly morphology: RobotMorphology;
  readonly status: string;
  readonly holdings: Readonly<Record<string, number>>;
}

export interface ArgumentStep {
  readonly proposal: string;
  readonly objections: readonly string[];
  readonly selfApplication: string;
  readonly ruleNames: readonly string[];
  readonly prevailed: string;
}

export interface Verdict {
  readonly kind: "intermediate" | "final";
  readonly summary: string;
  readonly ruleNames: readonly string[];
  readonly prevailed?: string;
}

export interface InitMessage {
  readonly type: "init";
  readonly schemaVersion: string;
  readonly seed: number;
  readonly options: string;
  readonly world: World;
  readonly deposits: readonly Deposit[];
  readonly robots: readonly Robot[];
  readonly sceneObjects: readonly CatalogObject[];
}

export interface EventMessage {
  readonly type: "event";
  readonly step: number;
  readonly action: ActionKind;
  readonly robotKind: RobotKind;
  readonly colonyAct?: ColonyAct;
  readonly affordances: readonly AffordanceKind[];
  readonly catalogIds: readonly string[];
  readonly robotIds: readonly string[];
  readonly objects: readonly ObjectUse[];
  readonly forceLevel: number;
  readonly text: string;
  readonly holdings: Readonly<Record<string, Readonly<Record<string, number>>>>;
  readonly positions: Readonly<Record<string, Point>>;
  readonly statuses: Readonly<Record<string, string>>;
  /** Full colony deposit snapshot after this event when tile piles change (FR-9). */
  readonly deposits?: readonly Deposit[];
  /** Weather, tick, or non-crew act that refreshed deposits; actor may be off init crew. */
  readonly depositSnapshot?: boolean;
  readonly argument?: ArgumentStep;
  readonly outcome?: Verdict;
}

export type StreamMessage = InitMessage | EventMessage;

export function isObjectUseKind(value: string): value is ObjectUseKind {
  return (OBJECT_USE_KINDS as readonly string[]).includes(value);
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function readBoolean(obj: Record<string, unknown>, key: string, label: string): boolean {
  const value = obj[key];
  if (typeof value !== "boolean") {
    throw new Error(`${label}: ${key} must be a boolean`);
  }
  return value;
}

function assertFiniteNumber(value: unknown, label: string): number {
  if (typeof value !== "number" || !Number.isFinite(value)) {
    throw new Error(`${label} must be a finite number`);
  }
  return value;
}

function parsePoint(raw: unknown, label: string): Point {
  if (!isRecord(raw)) {
    throw new Error(`${label}: position must have numeric x and y`);
  }
  return {
    x: assertFiniteNumber(raw.x, `${label}.x`),
    y: assertFiniteNumber(raw.y, `${label}.y`),
  };
}

function parseStringArray(raw: unknown, label: string): string[] {
  if (!Array.isArray(raw)) {
    throw new Error(`${label}: must be an array of strings`);
  }
  for (const [index, item] of raw.entries()) {
    if (typeof item !== "string") {
      throw new Error(`${label}: entry ${index} must be a string`);
    }
  }
  return raw;
}

function parseLandPolygon(raw: unknown, index: number, initLabel: string): LandPolygon {
  const label = `${initLabel}: world.land[${index}]`;
  if (!isRecord(raw) || typeof raw.id !== "string" || typeof raw.kind !== "string") {
    throw new Error(`${label}: id and kind must be strings`);
  }
  if (!Array.isArray(raw.points)) {
    throw new Error(`${label}: points must be an array`);
  }
  return {
    id: raw.id,
    kind: raw.kind,
    points: raw.points.map((point, pointIndex) => parsePoint(point, `${label}.points[${pointIndex}]`)),
  };
}

function parseDeposit(raw: unknown, index: number, initLabel: string): Deposit {
  const label = `${initLabel}: deposits[${index}]`;
  if (!isRecord(raw) || typeof raw.id !== "string" || typeof raw.kind !== "string") {
    throw new Error(`${label}: id and kind must be strings`);
  }
  return {
    id: raw.id,
    kind: raw.kind,
    position: parsePoint(raw.position, `${label}.position`),
    amount: assertFiniteNumber(raw.amount, `${label}.amount`),
  };
}

function parseObjectUse(raw: unknown, index: number, line: number): ObjectUse {
  const label = `event at line ${line}: objects[${index}]`;
  if (!isRecord(raw) || typeof raw.id !== "string") {
    throw new Error(`${label}: id must be a string`);
  }
  if (typeof raw.kind !== "string" || !isObjectUseKind(raw.kind)) {
    throw new Error(`unknown object kind: ${String(raw.kind)} at line ${line}`);
  }
  return { id: raw.id, kind: raw.kind };
}

function parseRobotIds(raw: unknown, line: number): string[] {
  if (!Array.isArray(raw)) {
    throw new Error(`event at line ${line}: robotIds must be an array`);
  }
  for (const [index, id] of raw.entries()) {
    if (typeof id !== "string") {
      throw new Error(`event at line ${line}: robotIds[${index}] must be a string`);
    }
  }
  return raw;
}

function parseEventHoldings(raw: unknown, line: number): EventMessage["holdings"] {
  const label = `event at line ${line}: holdings`;
  if (!isRecord(raw)) {
    throw new Error(`${label} must be an object`);
  }
  const holdings: Record<string, Record<string, number>> = {};
  for (const [robotId, commodities] of Object.entries(raw)) {
    if (!isRecord(commodities)) {
      throw new Error(`${label}.${robotId} must be an object`);
    }
    const robotHoldings: Record<string, number> = {};
    for (const [commodity, amount] of Object.entries(commodities)) {
      robotHoldings[commodity] = assertFiniteNumber(
        amount,
        `${label}.${robotId}.${commodity}`,
      );
    }
    holdings[robotId] = robotHoldings;
  }
  return holdings;
}

function parseEventPositions(raw: unknown, line: number): EventMessage["positions"] {
  const label = `event at line ${line}: positions`;
  if (!isRecord(raw)) {
    throw new Error(`${label} must be an object`);
  }
  const positions: Record<string, Point> = {};
  for (const [robotId, point] of Object.entries(raw)) {
    positions[robotId] = parsePoint(point, `${label}.${robotId}`);
  }
  return positions;
}

function parseEventStatuses(raw: unknown, line: number): EventMessage["statuses"] {
  const label = `event at line ${line}: statuses`;
  if (!isRecord(raw)) {
    throw new Error(`${label} must be an object`);
  }
  const statuses: Record<string, string> = {};
  for (const [robotId, status] of Object.entries(raw)) {
    if (typeof status !== "string") {
      throw new Error(`${label}.${robotId} must be a string`);
    }
    statuses[robotId] = status;
  }
  return statuses;
}

function parseRobotKindValue(raw: unknown, label: string): RobotKind {
  if (raw === undefined) {
    throw new Error(`${label} is required`);
  }
  if (typeof raw !== "string" || !isRobotKind(raw)) {
    throw new Error(`${label}: unknown robot kind ${String(raw)}`);
  }
  return raw;
}

function parseAffordanceKinds(raw: unknown, label: string): AffordanceKind[] {
  if (raw === undefined) {
    throw new Error(`${label}: affordances is required`);
  }
  if (!Array.isArray(raw)) {
    throw new Error(`${label}: affordances must be an array`);
  }
  const kinds: AffordanceKind[] = [];
  for (const [index, item] of raw.entries()) {
    if (typeof item !== "string" || !isAffordanceKind(item)) {
      throw new Error(`${label}: unknown affordance kind ${String(item)} at index ${index}`);
    }
    kinds.push(item);
  }
  if (kinds.length === 0) {
    throw new Error(`${label}: affordances must name at least one affordance kind`);
  }
  if (new Set(kinds).size !== kinds.length) {
    throw new Error(`${label}: affordances must be unique`);
  }
  return kinds;
}

function parseCatalogIds(raw: unknown, label: string): string[] {
  if (raw === undefined) {
    throw new Error(`${label}: catalogIds is required`);
  }
  if (!Array.isArray(raw)) {
    throw new Error(`${label}: catalogIds must be an array`);
  }
  for (const [index, item] of raw.entries()) {
    if (typeof item !== "string") {
      throw new Error(`${label}: catalogIds[${index}] must be a string`);
    }
    assertKnownCatalogId(item, `${label}: catalogIds[${index}]`);
  }
  if (raw.length === 0) {
    throw new Error(`${label}: catalogIds must highlight at least one catalog entry`);
  }
  return raw;
}

function parseCatalogObject(raw: unknown, index: number, label: string): CatalogObject {
  const objectLabel = `${label}: sceneObjects[${index}]`;
  if (!isRecord(raw) || typeof raw.id !== "string") {
    throw new Error(`${objectLabel}: id must be a string`);
  }
  assertKnownCatalogId(raw.id, objectLabel);
  if (typeof raw.category !== "string" || !isCatalogCategory(raw.category)) {
    throw new Error(`${objectLabel}: unknown catalog category ${String(raw.category)}`);
  }
  if (typeof raw.key !== "string") {
    throw new Error(`${objectLabel}: key must be a string`);
  }
  if (typeof raw.representation !== "string" || !isCatalogRepresentation(raw.representation)) {
    throw new Error(`${objectLabel}: unknown catalog representation ${String(raw.representation)}`);
  }
  const catalog: CatalogObject = {
    id: raw.id,
    category: raw.category,
    key: raw.key,
    representation: raw.representation,
  };
  if (raw.position !== undefined) {
    return { ...catalog, position: parsePoint(raw.position, `${objectLabel}.position`) };
  }
  return catalog;
}

function parseSceneObjects(raw: unknown, label: string): CatalogObject[] {
  if (raw === undefined) {
    throw new Error(`${label}: sceneObjects is required`);
  }
  if (!Array.isArray(raw)) {
    throw new Error(`${label}: sceneObjects must be an array`);
  }
  const objects = raw.map((item, index) => parseCatalogObject(item, index, label));
  if (objects.length !== FULL_CATALOG.length) {
    throw new Error(
      `${label}: sceneObjects must include all ${FULL_CATALOG.length} catalog entries (got ${objects.length})`,
    );
  }
  const ids = new Set(objects.map((object) => object.id));
  if (ids.size !== FULL_CATALOG.length) {
    throw new Error(`${label}: sceneObjects catalog ids must be unique`);
  }
  for (const entry of FULL_CATALOG) {
    if (!ids.has(entry.id)) {
      throw new Error(`${label}: sceneObjects missing catalog id ${entry.id}`);
    }
  }
  for (const object of objects) {
    const canonical = CANONICAL_CATALOG_BY_ID.get(object.id);
    if (canonical === undefined) {
      continue;
    }
    if (
      object.category !== canonical.category ||
      object.key !== canonical.key ||
      object.representation !== canonical.representation
    ) {
      throw new Error(
        `${label}: sceneObjects[${object.id}] does not match affordance research assignment`,
      );
    }
  }
  return objects;
}

function parseMorphology(raw: unknown, label: string): RobotMorphology {
  if (!isRecord(raw)) {
    throw new Error(`${label}: morphology must be an object`);
  }
  return {
    hasArms: readBoolean(raw, "hasArms", label),
    hasLegs: readBoolean(raw, "hasLegs", label),
  };
}

function parseRobot(raw: unknown, index: number, initLabel: string): Robot {
  const label = `${initLabel}: robot[${index}]`;
  if (!isRecord(raw) || typeof raw.id !== "string") {
    throw new Error(`${label}: id must be a string`);
  }
  if (typeof raw.owner !== "string" || typeof raw.role !== "string" || typeof raw.status !== "string") {
    throw new Error(`${label}: owner, role, and status must be strings`);
  }
  if (!isRecord(raw.holdings)) {
    throw new Error(`${label}: holdings must be an object`);
  }
  const holdings: Record<string, number> = {};
  for (const [key, value] of Object.entries(raw.holdings)) {
    holdings[key] = assertFiniteNumber(value, `${label}: holdings.${key}`);
  }
  return {
    id: raw.id,
    kind: parseRobotKindValue(raw.kind, `${label}: kind`),
    owner: raw.owner,
    role: raw.role,
    position: parsePoint(raw.position, `${label}.position`),
    morphology: parseMorphology(raw.morphology, label),
    status: raw.status,
    holdings,
  };
}

function parseArgumentStep(raw: unknown, label: string): ArgumentStep {
  if (!isRecord(raw) || typeof raw.proposal !== "string" || typeof raw.selfApplication !== "string") {
    throw new Error(`${label}: argument missing required string fields`);
  }
  if (!Array.isArray(raw.objections) || !Array.isArray(raw.ruleNames) || typeof raw.prevailed !== "string") {
    throw new Error(`${label}: argument objections, ruleNames, and prevailed are required`);
  }
  return {
    proposal: raw.proposal,
    objections: parseStringArray(raw.objections, `${label}.objections`),
    selfApplication: raw.selfApplication,
    ruleNames: parseStringArray(raw.ruleNames, `${label}.ruleNames`),
    prevailed: raw.prevailed,
  };
}

function parseVerdict(raw: unknown, label: string): Verdict {
  if (!isRecord(raw) || (raw.kind !== "intermediate" && raw.kind !== "final")) {
    throw new Error(`${label}: outcome.kind must be intermediate or final`);
  }
  if (typeof raw.summary !== "string" || !Array.isArray(raw.ruleNames)) {
    throw new Error(`${label}: outcome summary and ruleNames are required`);
  }
  if (raw.prevailed !== undefined && typeof raw.prevailed !== "string") {
    throw new Error(`${label}: outcome.prevailed must be a string when present`);
  }
  return {
    kind: raw.kind,
    summary: raw.summary,
    ruleNames: parseStringArray(raw.ruleNames, `${label}.ruleNames`),
    ...(typeof raw.prevailed === "string" ? { prevailed: raw.prevailed } : {}),
  };
}

export function parseInitMessage(raw: unknown, line: number): InitMessage {
  const label = `init at line ${line}`;
  if (!isRecord(raw) || raw.type !== "init") {
    throw new Error(`${label}: must have type init`);
  }
  if (typeof raw.schemaVersion !== "string" || typeof raw.options !== "string") {
    throw new Error(`${label}: missing schemaVersion or options`);
  }
  const seed = assertFiniteNumber(raw.seed, `${label}: seed`);
  if (!isRecord(raw.world)) {
    throw new Error(`${label}: world must be an object`);
  }
  const width = assertFiniteNumber(raw.world.width, `${label}: world.width`);
  const height = assertFiniteNumber(raw.world.height, `${label}: world.height`);
  if (!Array.isArray(raw.world.land) || !Array.isArray(raw.deposits) || !Array.isArray(raw.robots)) {
    throw new Error(`${label}: must include world.land, deposits, and robots arrays`);
  }
  return {
    type: "init",
    schemaVersion: raw.schemaVersion,
    seed,
    options: raw.options,
    world: {
      width,
      height,
      land: raw.world.land.map((polygon, index) => parseLandPolygon(polygon, index, label)),
    },
    deposits: raw.deposits.map((deposit, index) => parseDeposit(deposit, index, label)),
    robots: raw.robots.map((robot, index) => parseRobot(robot, index, label)),
    sceneObjects: parseSceneObjects(raw.sceneObjects, label),
  };
}

export function parseEventMessage(raw: unknown, line: number): EventMessage {
  if (!isRecord(raw) || raw.type !== "event") {
    throw new Error(`event at line ${line}: must have type event`);
  }
  if (typeof raw.action !== "string" || !isActionKind(raw.action)) {
    throw new Error(`unknown action kind: ${String(raw.action)} at line ${line}`);
  }
  if (typeof raw.text !== "string") {
    throw new Error(`event at line ${line}: text is required`);
  }
  const step = assertFiniteNumber(raw.step, `event at line ${line}: step`);
  const forceLevel = assertFiniteNumber(raw.forceLevel, `event at line ${line}: forceLevel`);
  if (!Array.isArray(raw.objects)) {
    throw new Error(`event at line ${line}: objects must be an array`);
  }

  const eventLabel = `event at line ${line}`;
  let colonyAct: ColonyAct | undefined;
  if (raw.colonyAct !== undefined) {
    if (typeof raw.colonyAct !== "string" || !isColonyAct(raw.colonyAct)) {
      throw new Error(`${eventLabel}: unknown colony act ${String(raw.colonyAct)}`);
    }
    colonyAct = raw.colonyAct;
  }

  let eventDeposits: readonly Deposit[] | undefined;
  if (raw.deposits !== undefined) {
    if (!Array.isArray(raw.deposits)) {
      throw new Error(`${eventLabel}: deposits must be an array when present`);
    }
    eventDeposits = raw.deposits.map((deposit, index) =>
      parseDeposit(deposit, index, eventLabel),
    );
  }

  return {
    type: "event",
    step,
    action: raw.action,
    robotKind: parseRobotKindValue(raw.robotKind, eventLabel),
    ...(colonyAct !== undefined ? { colonyAct } : {}),
    affordances: parseAffordanceKinds(raw.affordances, eventLabel),
    catalogIds: parseCatalogIds(raw.catalogIds, eventLabel),
    robotIds: parseRobotIds(raw.robotIds, line),
    objects: raw.objects.map((object, index) => parseObjectUse(object, index, line)),
    forceLevel,
    text: raw.text,
    holdings: parseEventHoldings(raw.holdings, line),
    positions: parseEventPositions(raw.positions, line),
    statuses: parseEventStatuses(raw.statuses, line),
    ...(eventDeposits !== undefined ? { deposits: eventDeposits } : {}),
    ...(raw.depositSnapshot === true ? { depositSnapshot: true } : {}),
    ...(raw.argument !== undefined
      ? { argument: parseArgumentStep(raw.argument, `event at line ${line}`) }
      : {}),
    ...(raw.outcome !== undefined ? { outcome: parseVerdict(raw.outcome, `event at line ${line}`) } : {}),
  };
}

export function validateEventCatalog(
  event: EventMessage,
  robotKindById: Readonly<Record<string, RobotKind>>,
  line: number,
): void {
  const label = `event at line ${line}`;
  const actor = event.robotIds[0];
  if (actor === undefined) {
    throw new Error(`${label}: robotIds must name the acting robot`);
  }
  const initKind = robotKindById[actor];
  if (
    initKind !== undefined &&
    event.robotKind !== initKind &&
    event.depositSnapshot !== true
  ) {
    throw new Error(
      `${label}: robotKind ${event.robotKind} does not match init kind ${initKind} for ${actor}`,
    );
  }
  if (initKind === undefined && event.depositSnapshot !== true) {
    throw new Error(`${label}: acting robot ${actor} was not on init`);
  }
  if (
    !affordancesSatisfyResearch(
      event.action,
      event.text,
      event.colonyAct,
      event.affordances,
    )
  ) {
    throw new Error(
      `${label}: affordances do not match affordance research for the action kind and colony act`,
    );
  }
  const expected = expectedCatalogIds(
    event.robotKind,
    event.action,
    event.affordances,
    event.colonyAct,
  );
  const actual = event.catalogIds.slice().sort();
  if (actual.length !== expected.length || actual.some((id, index) => id !== expected[index])) {
    throw new Error(
      `${label}: catalogIds do not match acting kind, action, affordances, and colony act`,
    );
  }
}

export function parseStreamMessage(raw: unknown, line: number): StreamMessage {
  if (!isRecord(raw) || typeof raw.type !== "string") {
    throw new Error(`malformed message at line ${line}`);
  }
  if (raw.type === "init") {
    return parseInitMessage(raw, line);
  }
  if (raw.type === "event") {
    return parseEventMessage(raw, line);
  }
  throw new Error(`unknown message type ${raw.type} at line ${line}`);
}