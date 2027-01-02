import {
  ensureInventorySnapshotBuilt,
  printInventoryJoin,
  runInventoryHarness,
} from "../src/inventory.ts";

ensureInventorySnapshotBuilt();
const reports = runInventoryHarness();
printInventoryJoin(reports);