// `Comb.boxOf` (API-host-asks-world-box): the world box of a node, a border node, a region, and a
// region within a region, each the box the engine keeps for its slot, near the origin and far
// from it; during a resize the box so far, and after a resize and after a drag of a line the box
// after it, asked in a listener of `onChange`; none for an identifier the graph does not hold;
// and a new object at every call. That it throws once the engine is lost is tested in a process
// of its own, `boxes-trap.fixture.ts`; that it keeps answering after `destroy`, which needs a
// Comb on a page, in `examples/metric-tree/e2e/box-of.spec.ts`.
import { beforeAll, expect, test } from "bun:test";
import { createBridgeSync } from "../bridge";
import type { Context } from "../interaction/gesture";
import { lineDrag } from "../interaction/region-line";
import { resize } from "../interaction/resize";
import { createGraphStore, type GraphData, type NodeContent } from "../store";
import { boxesOf, type WorldBox } from "./boxes";
import { listenersOf, type GraphChange } from "./changes";
import { editorsOf } from "./editors";

let bytes: ArrayBuffer;

beforeAll(async () => {
  bytes = await Bun.file(new URL("../../wasm/engine_bg.wasm", import.meta.url)).arrayBuffer();
});

/** The thickness of a region's name band, which the test states to check the boxes by, as the
 *  host application no longer needs to. */
const BAND = 24;

/** One row of one title, `title`. */
const titled = (title: string): NodeContent => [[{ kind: "text", role: "title", text: title }]];

/** A frame `f` at (`x`, `y`) divided side by side into the partitions `p1` and the named `p2`,
 *  `p2` divided one above the other into the named `p2a` and `p2b`, as the notation diagram's
 *  partitions are; the node `o` in `p2b`; and the border node `b` on the frame. */
const graph = (x: number, y: number): GraphData => ({
  nodes: [
    {
      id: "f",
      x,
      y,
      width: 400,
      height: 300,
      content: titled("f"),
      resizable: true,
      divide: "across",
      regions: [
        { id: "p1", name: "p1", size: 200, line: "solid" },
        {
          id: "p2",
          name: "p2",
          size: 200,
          line: "solid",
          divide: "down",
          regions: [
            { id: "p2a", name: "p2a", size: 100, line: "solid" },
            { id: "p2b", name: "p2b", size: 100, line: "solid" },
          ],
        },
      ],
    },
    { id: "o", x: 10, y: 10, width: 40, height: 64, content: titled("o"), container: "p2b" },
    { id: "b", attachedTo: "f", side: "right", offset: 50, width: 20, height: 20, content: [] },
  ],
  edges: [],
});

/** A Comb's store, engine, edits, `boxOf`, and the changes `onChange` told, on `graph(x, y)`. */
function comb(x = 0, y = 0) {
  const store = createGraphStore();
  const bridge = createBridgeSync(bytes);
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
  const vetoes = {
    canConnect: () => "new" as const,
    canDelete: () => true,
    canMoveInto: () => true,
  };
  const { host, user } = editorsOf(store, bridge, limits, vetoes, false);
  const boxOf = boxesOf(store, bridge);
  const told: GraphChange[] = [];
  const { onChange } = listenersOf(store, bridge);
  onChange((change) => told.push(change));
  host.load(graph(x, y));
  const context: Context = {
    store,
    bridge,
    pointer: { x: 0, y: 0 },
    hitAt: () => ({ kind: "none" }),
    click: () => {},
    moveInto: user.moveInto,
  };
  /** The box of `id`'s slot in the engine's buffers, read here apart from `boxOf`. */
  const kept = (id: string): WorldBox => {
    const slot = store.getState().slots.get(id)!;
    const { positions, sizes } = bridge.nodeBuffers();
    const at = slot * 2;
    return { x: positions[at]!, y: positions[at + 1]!, width: sizes[at]!, height: sizes[at + 1]! };
  };
  return { store, bridge, host, boxOf, told, onChange, context, kept };
}

const IDS = ["f", "p1", "p2", "p2a", "p2b", "o", "b"];

test("boxOf answers each node, border node, region, and region within a region as the engine keeps its slot, in world coordinates", () => {
  // Verifies: API-host-asks-world-box
  const { boxOf, kept } = comb();
  for (const id of IDS) expect(boxOf(id)).toEqual(kept(id));
  const [f, p1, p2, p2a, p2b, o] = ["f", "p1", "p2", "p2a", "p2b", "o"].map((id) => boxOf(id)!);
  // The partitions side by side below the frame's content, down to its bottom.
  expect(f).toEqual({ x: 0, y: 0, width: 400, height: 300 });
  expect([p1!.x, p1!.width, p2!.x, p2!.width]).toEqual([0, 200, 200, 200]);
  expect(p1!.y).toBeGreaterThan(0);
  expect([p2!.y, p1!.y + p1!.height, p2!.y + p2!.height]).toEqual([p1!.y, 300, 300]);
  // The nested ones below the band of p2, each whole with its own band.
  expect(p2a).toEqual({ x: 200, y: p2!.y + BAND, width: 200, height: 100 });
  expect(p2b).toEqual({ x: 200, y: p2a!.y + 100, width: 200, height: 300 - p2a!.y - 100 });
  // A node in a nested region, absolute and never relative to it.
  expect(o).toEqual({ x: p2b!.x + 10, y: p2b!.y + 10, width: 40, height: 64 });
});

test("boxOf answers far from the origin the box the engine keeps, where f32 rounds by more than a world unit", () => {
  // Verifies: API-host-asks-world-box
  const far = 2 ** 25 + 1;
  const { boxOf, kept } = comb(far, -far);
  for (const id of IDS) expect(boxOf(id)).toEqual(kept(id));
  // 2^25 + 1 is no f32: the engine keeps the nearest, which a host summing in f64 would miss.
  expect(boxOf("f")!.x).toBe(Math.fround(far));
  expect(boxOf("f")!.x).not.toBe(far);
});

test("boxOf answers during a resize the box it has given so far, and in a listener of onChange the box after a resize of the divided node and after a drag of a line between its regions", () => {
  // Verifies: API-host-asks-world-box
  const { store, boxOf, onChange, context, kept } = comb();
  const heard: { kind: string; p2: WorldBox; p2b: WorldBox; o: WorldBox }[] = [];
  onChange((change) =>
    heard.push({ kind: change.kind, p2: boxOf("p2")!, p2b: boxOf("p2b")!, o: boxOf("o")! }),
  );
  const before = boxOf("p2")!;

  const frame = store.getState().slots.get("f")!;
  const resizing = resize(context, { kind: "handle", slot: frame, handle: "right" }, 0, 0)!;
  resizing.move(60, 0);
  // During the gesture, before any change is told, the box it has given so far.
  expect(heard).toEqual([]);
  expect(boxOf("p2")).toEqual({ ...before, width: before.width + 60 });
  expect(boxOf("f")).toEqual({ x: 0, y: 0, width: 460, height: 300 });
  resizing.end(true);
  expect(heard.map(({ kind }) => kind)).toEqual(["nodeResized"]);
  expect(heard[0]!.p2).toEqual({ ...before, width: before.width + 60 });
  expect(heard[0]!.p2).toEqual(kept("p2"));

  const p1 = store.getState().slots.get("p1")!;
  const dragging = lineDrag(context, { kind: "line", slot: p1, divide: "across" }, 0, 0)!;
  dragging.move(30, 0);
  dragging.end(true);
  expect(heard.map(({ kind }) => kind)).toEqual(["nodeResized", "regionsMoved"]);
  const { p2, p2b, o } = heard[1]!;
  // The line moved right until it met `o`, which kept its place in the world: p2 starts further
  // right and still ends at the frame's right side.
  expect(p2.x).toBeGreaterThan(before.x);
  expect([p2.y, p2.height, p2.x + p2.width]).toEqual([before.y, before.height, 460]);
  expect([p2b.x, o.x]).toEqual([p2.x, 210]);
  expect([p2, p2b, o]).toEqual([kept("p2"), kept("p2b"), kept("o")]);
});

test("boxOf answers none for an identifier the graph does not hold, a removed one, or no string, and changes nothing", () => {
  // Verifies: API-host-asks-world-box
  const { store, host, boxOf, told } = comb();
  host.removeNodes(["o"]);
  const [state, count] = [store.getState(), told.length];
  for (const id of ["never", "o", "", "__proto__", 7, undefined, null, { id: "f" }])
    expect(boxOf(id as string)).toBeUndefined();
  expect(store.getState()).toBe(state);
  expect(told.length).toBe(count);
});

test("boxOf hands a new object at every call, which the host application writes into without changing the graph", () => {
  // Verifies: API-host-asks-world-box
  const { boxOf, kept } = comb();
  const first = boxOf("p2a")!;
  const answer = { ...first };
  expect(boxOf("p2a")).not.toBe(first);
  Object.assign(first, { x: 999, y: 999, width: 1, height: 1 });
  expect(boxOf("p2a")).toEqual(answer);
  expect(kept("p2a")).toEqual(answer);
});

test("boxOf throws an EngineLostError once the engine is lost, for a held identifier and an unknown one alike", () => {
  // Verifies: API-host-asks-world-box
  const fixture = new URL("./boxes-trap.fixture.ts", import.meta.url).pathname;
  const run = Bun.spawnSync([process.execPath, "run", fixture], {
    env: { ...process.env, NODE_ENV: "test" },
  });
  expect(run.stderr.toString()).toBe("");
  expect(JSON.parse(run.stdout.toString())).toEqual({
    before: "box",
    after: ["EngineLostError", "EngineLostError"],
  });
});
