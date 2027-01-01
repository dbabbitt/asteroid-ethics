export const ACTION_KINDS = [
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
] as const;

export type ActionKind = (typeof ACTION_KINDS)[number];

export interface RobotMorphology {
  readonly hasArms: boolean;
  readonly hasLegs: boolean;
}

export interface ObjectUse {
  readonly id: string;
  readonly kind: "brandished" | "used";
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
}

export interface EventMessage {
  readonly type: "event";
  readonly step: number;
  readonly action: ActionKind;
  readonly robotIds: readonly string[];
  readonly objects: readonly ObjectUse[];
  readonly forceLevel: number;
  readonly text: string;
  readonly holdings: Readonly<Record<string, Readonly<Record<string, number>>>>;
  readonly positions: Readonly<Record<string, Point>>;
  readonly statuses: Readonly<Record<string, string>>;
  readonly argument?: ArgumentStep;
  readonly outcome?: Verdict;
}

export type StreamMessage = InitMessage | EventMessage;

export function isActionKind(value: string): value is ActionKind {
  return (ACTION_KINDS as readonly string[]).includes(value);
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
  if (raw.kind !== "brandished" && raw.kind !== "used") {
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
  const verdict: Verdict = {
    kind: raw.kind,
    summary: raw.summary,
    ruleNames: parseStringArray(raw.ruleNames, `${label}.ruleNames`),
  };
  if (raw.prevailed !== undefined) {
    if (typeof raw.prevailed !== "string") {
      throw new Error(`${label}: outcome.prevailed must be a string when present`);
    }
    verdict.prevailed = raw.prevailed;
  }
  return verdict;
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

  return {
    type: "event",
    step,
    action: raw.action,
    robotIds: parseRobotIds(raw.robotIds, line),
    objects: raw.objects.map((object, index) => parseObjectUse(object, index, line)),
    forceLevel,
    text: raw.text,
    holdings: parseEventHoldings(raw.holdings, line),
    positions: parseEventPositions(raw.positions, line),
    statuses: parseEventStatuses(raw.statuses, line),
    ...(raw.argument !== undefined
      ? { argument: parseArgumentStep(raw.argument, `event at line ${line}`) }
      : {}),
    ...(raw.outcome !== undefined ? { outcome: parseVerdict(raw.outcome, `event at line ${line}`) } : {}),
  };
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