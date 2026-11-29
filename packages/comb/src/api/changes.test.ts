// What `onChange` delivers and what the vetoes are asked: the fields `nodeUpdated` reads, and,
// for every kind of change, that no object or array handed to the host application is one the
// store keeps (API-edits-report-division-moves, *Delivery*; the convention *Hand the host
// copies*).
import { beforeAll, expect, test } from "bun:test";
import { createBridgeSync } from "../bridge";
import { deleteSelection } from "../interaction/delete";
import {
  createGraphStore,
  type GraphData,
  type GraphStore,
  type NodeContent,
  type NodePatch,
} from "../store";
import { listenersOf, NODE_PATCH_READS, type GraphChange } from "./changes";
import { editorsOf, type Vetoes } from "./editors";

/** Each key of `NodePatch`, which the type checker holds complete: a key it lacks or one
 *  `NodePatch` does not have fails to compile. */
const keys: { readonly [K in keyof Required<NodePatch>]: K } = {
  content: "content",
  height: "height",
  resizable: "resizable",
  outline: "outline",
  divide: "divide",
  regions: "regions",
  side: "side",
  offset: "offset",
};

test("the delivery of nodeUpdated names for each field of a patch where it reads it, once", () => {
  // Verifies: API-edits-report-division-moves
  expect(Object.keys(NODE_PATCH_READS).sort()).toEqual(Object.keys(keys).sort());
});

let bytes: ArrayBuffer;

beforeAll(async () => {
  bytes = await Bun.file(new URL("../../wasm/engine_bg.wasm", import.meta.url)).arrayBuffer();
});

/** One row of one title, `title`. */
const titled = (title: string): NodeContent => [[{ kind: "text", role: "title", text: title }]];

/** A graph that holds an object of every sort a change can tell: dashed outlines, a container
 *  divided into regions, one of them divided again, a border node, a node in a region, an edge
 *  with a dash and a label, and an edge that ends on that edge. */
const graph = (): GraphData => ({
  nodes: [
    {
      id: "c",
      x: 0,
      y: 0,
      width: 400,
      height: 300,
      content: titled("c"),
      outline: [6, 3],
      resizable: true,
      divide: "across",
      regions: [
        { id: "r1", size: 200, line: [3, 3] },
        {
          id: "r2",
          name: "r2",
          size: 200,
          line: "solid",
          divide: "down",
          regions: [
            { id: "r2a", size: 100, line: [2, 2] },
            { id: "r2b", size: 100, line: "solid" },
          ],
        },
      ],
    },
    { id: "n", x: 20, y: 60, width: 80, content: titled("n"), container: "r1", outline: [4, 2] },
    { id: "m", x: 600, y: 0, width: 100, content: titled("m") },
    { id: "b", attachedTo: "m", side: "top", offset: 10, width: 16, content: [], outline: [1, 1] },
  ],
  edges: [
    {
      id: "n-m",
      source: "n",
      target: "m",
      dash: [5, 5],
      labels: [{ id: "l", text: "label", background: 0xffffff }],
    },
    { id: "e-m", sourceEdge: "n-m", sourceT: 0.5, target: "m", targetSide: "outline" },
  ],
});

/** Every object and array the store's state reaches, through maps and sets too. */
function keptBy(store: GraphStore): Set<object> {
  const kept = new Set<object>();
  const visit = (value: unknown) => {
    if (typeof value !== "object" || value === null || kept.has(value)) return;
    kept.add(value);
    if (value instanceof Map) for (const entry of value) visit(entry);
    else if (value instanceof Set) for (const item of value) visit(item);
    else for (const item of Object.values(value)) visit(item);
  };
  visit(store.getState());
  return kept;
}

/** The path within `value`, from `at`, of each object or array in it, `value` among them, that
 *  is one of `kept`. */
function shared(value: unknown, kept: Set<object>, at: string): string[] {
  if (typeof value !== "object" || value === null) return [];
  const own = kept.has(value) ? [at] : [];
  return own.concat(
    Object.entries(value).flatMap(([key, item]) => shared(item, kept, `${at}.${key}`)),
  );
}

/** A Comb's store, engine, edits, and `onChange` on the graph above, with every veto allowing:
 *  the kind of each change delivered, the vetoes asked, and, of each change and each veto's
 *  arguments, the paths in it to an object the store keeps at that moment. */
function comb() {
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
  const kinds: GraphChange["kind"][] = [];
  const found: string[] = [];
  const vetoesAsked = new Set<string>();
  const asked = (veto: string, argument: unknown) => {
    vetoesAsked.add(veto);
    found.push(...shared(argument, keptBy(store), veto));
  };
  const vetoes: Vetoes = {
    canConnect: (proposal) => (asked("canConnect", proposal), "new"),
    canDelete: (deletion) => (asked("canDelete", deletion), true),
    canMoveInto: (move) => (asked("canMoveInto", move), true),
  };
  const { host, user } = editorsOf(store, bridge, limits, vetoes, false);
  listenersOf(store, bridge).onChange((change) => {
    kinds.push(change.kind);
    found.push(...shared(change, keptBy(store), change.kind));
  });
  host.load(graph());
  kinds.length = 0;
  return { store, bridge, host, user, kinds, found, vetoesAsked };
}

type Driven = ReturnType<typeof comb>;

/** An edit of a Comb that `comb()` gave. */
type Drive = (comb: Driven) => void;

/** For each kind of `GraphChange`, the edits that make it, by the host and by the user where
 *  either can, as the gesture's release records it where the user makes it. The type checker
 *  holds the table complete: a kind it lacks, or one without an edit, fails to compile. */
const DRIVES: { readonly [K in GraphChange["kind"]]: readonly [Drive, ...Drive[]] } = {
  loaded: [({ host }) => host.load(graph())],
  nodeAdded: [
    ({ host }) =>
      host.addNode({ id: "p", x: 0, y: 400, width: 50, content: titled("p"), outline: [2, 1] }),
    ({ host }) =>
      host.addNode({
        id: "d",
        x: 0,
        y: 500,
        width: 200,
        height: 100,
        content: titled("d"),
        resizable: true,
        divide: "down",
        regions: [
          { id: "d1", name: "d1", size: 50, line: [1, 2], divide: "across", regions: [] },
          { id: "d2", size: 50, line: "solid" },
        ],
      }),
    ({ host }) =>
      host.addNode({
        id: "q",
        attachedTo: "m",
        side: "left",
        offset: 5,
        width: 12,
        content: [],
        outline: [1, 2],
      }),
  ],
  nodeUpdated: [
    ({ host }) =>
      host.updateNode("n", {
        content: titled("n again"),
        height: 70,
        resizable: true,
        outline: [7, 7],
      }),
    // Divides r1 anew, which moves the node in it: a nodeMoved by the host after it.
    ({ host }) =>
      host.updateNode("c", {
        divide: "across",
        regions: [
          {
            id: "r1",
            size: 200,
            line: [3, 3],
            divide: "down",
            regions: [{ id: "r1a", size: 100, line: [4, 4] }],
          },
          { id: "r2", size: 200, line: "solid" },
        ],
      }),
    ({ host }) => host.updateNode("b", { side: "right", offset: 4, outline: [2, 2] }),
  ],
  nodeMoved: [
    ({ user }) => user.moveInto({ node: "n", container: null }),
    ({ store }) => store.getState().nodeMoved("b", null),
  ],
  nodeResized: [({ store }) => store.getState().nodeResized("c", ["n"], ["r1", "r2"])],
  regionsMoved: [({ store }) => store.getState().regionsMoved("c", ["r1", "r2"], ["n"])],
  nodesRemoved: [
    ({ host }) => host.removeNodes(["c"]),
    ({ store, bridge, user }) => {
      store.getState().select({ kind: "node", id: "c" });
      deleteSelection(store, bridge, user.delete);
    },
  ],
  edgeAdded: [
    ({ host }) =>
      host.addEdge({
        id: "m-n",
        source: "m",
        target: "n",
        dash: [1, 1],
        labels: [{ id: "k", text: "k", t: 0.2 }],
      }),
    ({ user }) =>
      user.connect!({ source: "m", sourceSide: "left", target: "n", targetSide: "top" }),
  ],
  edgeUpdated: [
    ({ host }) =>
      host.updateEdge("n-m", {
        color: 0x112233,
        arrow: "open",
        lightning: true,
        sourceSide: "bottom",
        targetSide: "outline",
        dash: [9, 1],
        labels: [{ id: "l", text: "relabelled", offset: 3 }],
      }),
    ({ host }) => host.updateEdge("n-m", { dash: null, labels: null }),
  ],
  edgesRemoved: [
    ({ host }) => host.removeEdges(["n-m"]),
    ({ store, bridge, user }) => {
      store.getState().select({ kind: "edge", id: "n-m" });
      deleteSelection(store, bridge, user.delete);
    },
  ],
  labelMoved: [({ store }) => store.getState().labelMoved("n-m", 0, 0.3, 4)],
};

test("no change onChange delivers, and no veto's arguments, hold an object or array the store keeps", () => {
  // Verifies: API-edits-report-division-moves
  const unmade: string[] = [];
  const found: string[] = [];
  const vetoesAsked = new Set<string>();
  for (const [kind, drives] of Object.entries(DRIVES)) {
    drives.forEach((drive, i) => {
      const driven = comb();
      drive(driven);
      // Each edit makes the kind it stands for; a case that made none would check nothing.
      if (!driven.kinds.includes(kind as GraphChange["kind"])) unmade.push(`${kind}[${i}]`);
      found.push(...driven.found.map((path) => `${kind}[${i}]: ${path}`));
      for (const veto of driven.vetoesAsked) vetoesAsked.add(veto);
    });
  }
  expect({ unmade, found }).toEqual({ unmade: [], found: [] });
  // The edits above asked each veto at least once, so the walk covered its arguments.
  expect([...vetoesAsked].sort()).toEqual(["canConnect", "canDelete", "canMoveInto"]);
});
