// A trap loses the engine for the process, as for a page (API-trapped-engine-is-lost), and Bun runs
// every test file in one process: boxes.test.ts runs this in a process of its own and reads what
// it prints, what `boxOf` answers before the trap and how it ends after it
// (API-host-asks-world-box).
import { createBridgeSync, EngineLostError, trapNextCall } from "../bridge";
import { createGraphStore } from "../store";
import { boxesOf } from "./boxes";
import { editorsOf } from "./editors";

const url = new URL("../../wasm/test-mode/engine_bg.wasm", import.meta.url);
const bridge = createBridgeSync(await Bun.file(url).arrayBuffer());
const store = createGraphStore();
const limits = {
  text: bridge.textLimit(),
  id: bridge.idLimit(),
  idBudget: bridge.idBudget(),
  contentBudget: bridge.contentBudget(),
  rows: bridge.rowLimit(),
  columns: bridge.columnLimit(),
  segments: bridge.segmentLimit(),
  labels: bridge.labelLimit(),
};
const vetoes = { canConnect: () => "new" as const, canDelete: () => true, canMoveInto: () => true };
const { host } = editorsOf(store, bridge, limits, vetoes, false);
const node = { id: "a", x: 0, y: 0, width: 100, height: 64, content: [] };
host.load({ nodes: [node], edges: [] });
const boxOf = boxesOf(store, bridge);

/** How `boxOf(id)` ended: `box` where it answered one, else the name of the error it threw. */
function outcome(id: string): string {
  try {
    return boxOf(id) ? "box" : "none";
  } catch (error) {
    return error instanceof EngineLostError ? error.name : `untyped: ${String(error)}`;
  }
}

const before = outcome("a");
trapNextCall();
try {
  host.load({ nodes: [node], edges: [] });
} catch {
  // The trap, which loses the engine.
}
console.log(JSON.stringify({ before, after: [outcome("a"), outcome("never")] }));
