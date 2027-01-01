import { VisualizerState } from "./visualizer.ts";

export function bootstrapVisualizer(root: HTMLElement): VisualizerState {
  root.replaceChildren();
  const heading = document.createElement("h1");
  heading.textContent = "Asteroid Ethics Visualizer";
  root.append(heading);
  return new VisualizerState();
}

const root = document.querySelector("#app");
if (!(root instanceof HTMLElement)) {
  throw new Error("missing #app root element");
}
bootstrapVisualizer(root);