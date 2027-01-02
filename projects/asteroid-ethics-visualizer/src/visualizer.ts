import { OverlayRenderer, SceneRenderer } from "./renderer.ts";
import type { CatalogObject, EventMessage, InitMessage, Robot } from "./types.ts";

export class VisualizerState {
  private readonly scene = new SceneRenderer();
  private readonly overlay = new OverlayRenderer();
  private robots: Robot[] = [];
  private catalog: CatalogObject[] = [];

  get sceneRenderer(): SceneRenderer {
    return this.scene;
  }

  get overlayRenderer(): OverlayRenderer {
    return this.overlay;
  }

  apply(message: InitMessage | EventMessage): void {
    if (message.type === "init") {
      this.robots = message.robots.map((robot) => ({ ...robot }));
      this.scene.renderWorld(message.world, message.deposits);
      this.scene.renderRobots(this.robots);
      this.catalog = [...message.sceneObjects];
      this.scene.renderCatalog(this.catalog, []);
      this.overlay.clearArgument();
      this.overlay.clearSpeech();
      return;
    }

    if (message.deposits !== undefined) {
      const world = this.scene.getWorld();
      if (world !== undefined) {
        this.scene.renderWorld(world, message.deposits);
      }
    }

    this.robots = this.robots.map((robot) => ({
      ...robot,
      position: message.positions[robot.id] ?? robot.position,
      holdings: message.holdings[robot.id] ?? robot.holdings,
      status: message.statuses[robot.id] ?? robot.status,
    }));
    this.scene.renderRobots(this.robots);
    this.scene.renderObjects(message.objects, new Map(Object.entries(message.positions)));
    this.scene.renderCatalog(this.catalog, message.catalogIds);

    if (message.argument !== undefined) {
      this.overlay.renderArgument(message.argument, message.outcome);
    } else if (message.outcome !== undefined) {
      this.overlay.renderVerdict(message.outcome);
    } else {
      this.overlay.clearArgument();
    }
    this.overlay.setSpeechText(message.text);
  }
}