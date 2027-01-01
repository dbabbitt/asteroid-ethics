import type {
  Deposit,
  ObjectUse,
  Point,
  Robot,
  World,
} from "./types.ts";

export interface RenderedRobot {
  readonly id: string;
  readonly hasArms: boolean;
  readonly hasLegs: boolean;
  readonly position: Point;
}

export interface RenderedObject {
  readonly id: string;
  readonly kind: "brandished" | "used";
  readonly position: Point;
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

  renderWorld(world: World, deposits: readonly Deposit[]): void {
    this.world = world;
    this.deposits = deposits;
  }

  renderRobots(robots: readonly Robot[]): void {
    this.robots = robots.map((robot) => ({
      id: robot.id,
      hasArms: robot.morphology.hasArms,
      hasLegs: robot.morphology.hasLegs,
      position: robot.position,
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
}