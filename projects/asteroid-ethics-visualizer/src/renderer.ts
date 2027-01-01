import type {
  ArgumentStep,
  CatalogObject,
  Deposit,
  ObjectUse,
  Point,
  Robot,
  RobotKind,
  Verdict,
  World,
} from "./types.ts";

export interface RenderedRobot {
  readonly id: string;
  readonly kind: RobotKind;
  readonly hasArms: boolean;
  readonly hasLegs: boolean;
  readonly position: Point;
  readonly status: string;
  readonly holdings: Readonly<Record<string, number>>;
}

export interface RenderedObject {
  readonly id: string;
  readonly kind: "brandished" | "used";
  readonly position: Point;
}

export interface RenderedCatalogEntry {
  readonly id: string;
  readonly category: CatalogObject["category"];
  readonly key: string;
  readonly representation: CatalogObject["representation"];
  readonly highlighted: boolean;
  readonly position?: Point;
}

function robotIdForObject(objectId: string): string {
  const match = /^(?:drill|ore)-(.+)$/.exec(objectId);
  return match?.[1] ?? objectId;
}

function positionForObject(
  object: ObjectUse,
  positions: ReadonlyMap<string, Point>,
): Point {
  const robotId = robotIdForObject(object.id);
  const point = positions.get(robotId);
  if (!point) {
    throw new Error(`missing position for object ${object.id} (robot ${robotId})`);
  }
  return point;
}

export class SceneRenderer {
  private world: World | undefined;
  private deposits: readonly Deposit[] = [];
  private robots: RenderedRobot[] = [];
  private objects: RenderedObject[] = [];
  private catalog: RenderedCatalogEntry[] = [];

  renderWorld(world: World, deposits: readonly Deposit[]): void {
    this.world = world;
    this.deposits = deposits;
  }

  renderRobots(robots: readonly Robot[]): void {
    this.robots = robots.map((robot) => ({
      id: robot.id,
      kind: robot.kind,
      hasArms: robot.morphology.hasArms,
      hasLegs: robot.morphology.hasLegs,
      position: robot.position,
      status: robot.status,
      holdings: { ...robot.holdings },
    }));
  }

  renderObjects(objects: readonly ObjectUse[], positions: ReadonlyMap<string, Point>): void {
    this.objects = objects.map((object) => ({
      id: object.id,
      kind: object.kind,
      position: positionForObject(object, positions),
    }));
  }

  getWorld(): World | undefined {
    return this.world;
  }

  getDeposits(): readonly Deposit[] {
    return this.deposits;
  }

  getRobots(): readonly RenderedRobot[] {
    return this.robots;
  }

  getObjects(): readonly RenderedObject[] {
    return this.objects;
  }

  renderCatalog(objects: readonly CatalogObject[], highlightedIds: readonly string[]): void {
    const highlights = new Set(highlightedIds);
    this.catalog = objects.map((object) => ({
      id: object.id,
      category: object.category,
      key: object.key,
      representation: object.representation,
      highlighted: highlights.has(object.id),
      ...(object.position !== undefined ? { position: object.position } : {}),
    }));
  }

  getCatalog(): readonly RenderedCatalogEntry[] {
    return this.catalog;
  }
}

export interface RenderedVerdictOverlay {
  readonly kind: "intermediate" | "final";
  readonly summary: string;
  readonly ruleNames: readonly string[];
  readonly prevailed?: string;
}

export interface RenderedArgumentOverlay {
  readonly proposal: string;
  readonly objections: readonly string[];
  readonly selfApplication: string;
  readonly ruleNames: readonly string[];
  readonly prevailed: string;
  readonly outcome?: RenderedVerdictOverlay;
}

function toVerdictOverlay(outcome: Verdict): RenderedVerdictOverlay {
  return {
    kind: outcome.kind,
    summary: outcome.summary,
    ruleNames: outcome.ruleNames,
    ...(outcome.prevailed !== undefined ? { prevailed: outcome.prevailed } : {}),
  };
}

export class OverlayRenderer {
  private argument:
    | Omit<RenderedArgumentOverlay, "outcome">
    | undefined;
  private verdict: RenderedVerdictOverlay | undefined;
  private speechText: string | undefined;
  private ruleAnnotationsVisible = true;

  setSpeechText(text: string): void {
    this.speechText = text;
  }

  getSpeechText(): string | undefined {
    return this.speechText;
  }

  setRuleAnnotationsVisible(visible: boolean): void {
    this.ruleAnnotationsVisible = visible;
  }

  areRuleAnnotationsVisible(): boolean {
    return this.ruleAnnotationsVisible;
  }

  renderArgument(argument: ArgumentStep, outcome?: Verdict): void {
    this.argument = {
      proposal: argument.proposal,
      objections: [...argument.objections],
      selfApplication: argument.selfApplication,
      ruleNames: [...argument.ruleNames],
      prevailed: argument.prevailed,
    };
    this.verdict = outcome === undefined ? undefined : toVerdictOverlay(outcome);
  }

  renderVerdict(outcome: Verdict): void {
    this.argument = undefined;
    this.verdict = toVerdictOverlay(outcome);
  }

  clearArgument(): void {
    this.argument = undefined;
    this.verdict = undefined;
  }

  clearSpeech(): void {
    this.speechText = undefined;
  }

  private withoutRuleAnnotations<T extends { ruleNames: readonly string[] }>(
    overlay: T,
  ): T {
    if (this.ruleAnnotationsVisible) {
      return overlay;
    }
    return { ...overlay, ruleNames: [] };
  }

  getArgumentOverlay(): RenderedArgumentOverlay | undefined {
    if (this.argument === undefined) {
      return undefined;
    }
    const argument = this.withoutRuleAnnotations(this.argument);
    const verdict =
      this.verdict === undefined
        ? undefined
        : this.withoutRuleAnnotations(this.verdict);
    return {
      ...argument,
      ...(verdict !== undefined ? { outcome: verdict } : {}),
    };
  }

  getVerdictOverlay(): RenderedVerdictOverlay | undefined {
    if (this.verdict === undefined) {
      return undefined;
    }
    return this.withoutRuleAnnotations(this.verdict);
  }
}