// What `onChange` delivers, what the vetoes are asked, and what `onSelectionChange` tells: the
// fields `nodeUpdated` reads, and, for every kind of change and for the selection, that no object
// or array handed to the host application is one the store keeps
// (API-edits-report-companion-moves, *Delivery*; the convention *Hand the host copies*); and that
// a copy `applyChange` keeps from those changes alone follows the graph Comb holds
// (API-export-apply-change).
import { beforeAll, expect, test } from "bun:test";
import { createBridgeSync } from "../bridge";
import type { Context } from "../interaction/gesture";
import { deleteSelection } from "../interaction/delete";
import { nodeDrag } from "../interaction/node-drag";
import { lineDrag } from "../interaction/region-line";
import { resize } from "../interaction/resize";
import {
  createGraphStore,
  type GraphData,
  type GraphStore,
  type NodeContent,
  type BorderNodeData,
  type NodeData,
  type NodePatch,
  type PlacedNodeData,
  type Selection,
} from "../store";
import {
  applyChange,
  deliveryOf,
  listenersOf,
  NODE_PATCH_READS,
  type GraphChange,
} from "./changes";
import { editorsOf, type Vetoes } from "./editors";
import type { Comb } from ".";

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
  // Verifies: API-edits-report-companion-moves
  expect(Object.keys(NODE_PATCH_READS).sort()).toEqual(Object.keys(keys).sort());
});

let bytes: ArrayBuffer;

beforeAll(async () => {
  bytes = await Bun.file(new URL("../../wasm/engine_bg.wasm", import.meta.url)).arrayBuffer();
});

/** One row of one title, `title`. */
const titled = (title: string): NodeContent => [[{ kind: "text", role: "title", text: title }]];

/** Eight rows of one title each, `title`: content that needs more than a height of 60 or 100. */
const tall = (title: string): NodeContent =>
  Array.from({ length: 8 }, (_, i) => [{ kind: "text", role: "title", text: `${title} ${i}` }]);

/** The nodes `m` and `b` of the graph below: `m`, whose content holds a metric and a progress
 *  bar, whose trend and segments are objects of their own, and the border node `b` on it. */
const nodesMAndB = (): NodeData[] => [
  {
    id: "m",
    x: 600,
    y: 0,
    width: 100,
    height: 60,
    content: [
      ...titled("m"),
      [
        {
          kind: "metric",
          caption: "c",
          value: "1",
          trend: { text: "+1", direction: "up", color: 0x00ff00 },
        },
        { kind: "progress", segments: [{ fraction: 0.5, color: 0x0000ff }] },
      ],
    ],
  },
  {
    id: "b",
    attachedTo: "m",
    side: "top",
    offset: 10,
    width: 16,
    height: 16,
    content: [],
    outline: [1, 1],
  },
  // A companion of b, which goes with it (ARCH-border-nodes-and-companions).
  { id: "bc", attachedTo: "m", side: "top", offset: 30, rides: "b", width: 12, content: [] },
];

/** Each key of `NodeData`, of both its variants, which the type checker holds complete: a key
 *  either variant has that it lacks, or one neither has, fails to compile. */
const nodeKeys: {
  readonly [K in keyof Required<PlacedNodeData> | keyof Required<BorderNodeData>]: K;
} = {
  id: "id",
  shape: "shape",
  outline: "outline",
  width: "width",
  height: "height",
  content: "content",
  x: "x",
  y: "y",
  container: "container",
  isContainer: "isContainer",
  resizable: "resizable",
  divide: "divide",
  regions: "regions",
  attachedTo: "attachedTo",
  side: "side",
  offset: "offset",
  rides: "rides",
};

/** The node `shaped` of the graph below: an empty container of its own node shape. */
const shaped = (): NodeData => ({
  id: "shaped",
  x: 800,
  y: 0,
  width: 80,
  height: 60,
  content: titled("shaped"),
  shape: "rounded-rectangle",
  isContainer: true,
});

/** A graph that holds an object of every sort a change can tell, and every key of `NodeData`:
 *  dashed outlines, a container divided into regions, one of them divided again, an empty
 *  container `shaped` of its own node shape, a border node and its companion, a node in a region
 *  and one, `o`, in an inner region, which a drag of a line before it moves, content with a metric
 *  and a progress bar, an edge with a dash and a label, and an edge that ends on that edge. Each
 *  node is given a height, so that a copy of the host's holds it as the engine does. */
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
    {
      id: "n",
      x: 20,
      y: 60,
      width: 80,
      height: 60,
      content: titled("n"),
      container: "r1",
      outline: [4, 2],
    },
    { id: "o", x: 10, y: 10, width: 40, height: 60, content: titled("o"), container: "r2b" },
    shaped(),
    ...nodesMAndB(),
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

test("the round-trip graph sets every key of NodeData on one of its nodes", () => {
  // Verifies: API-export-apply-change
  const set = new Set(
    graph().nodes.flatMap((node) =>
      Object.entries(node).flatMap(([key, value]) => (value === undefined ? [] : [key])),
    ),
  );
  expect(Object.keys(nodeKeys).filter((key) => !set.has(key))).toEqual([]);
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

/** A Comb's store, engine, edits, `onChange`, and `onSelectionChange` on the graph above, with
 *  every veto allowing: the kind of each change delivered, the vetoes asked, and, of each change,
 *  each veto's arguments, and each selection told, the paths in it to an object the store keeps
 *  at that moment; and the host's copy `copy`, kept by `applyChange` from every change told since
 *  the load of an empty graph, the graph above built by `addNode` and `addEdge`, and `told`,
 *  those changes. */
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
  const copy: GraphData = { nodes: [], edges: [] };
  const told: GraphChange[] = [];
  const listeners = listenersOf(store, bridge);
  listeners.onChange((change) => {
    kinds.push(change.kind);
    found.push(...shared(change, keptBy(store), change.kind));
    told.push(change);
    applyChange(copy, change);
  });
  listeners.onSelectionChange((selection) =>
    found.push(...shared(selection, keptBy(store), "selection")),
  );
  host.load({ nodes: [], edges: [] });
  const built = graph();
  for (const node of built.nodes) host.addNode(node);
  for (const edge of built.edges) host.addEdge(edge);
  kinds.length = 0;
  // The context a gesture of the user's is driven in, its press at the screen's origin.
  const context: Context = {
    store,
    bridge,
    pointer: { x: 0, y: 0 },
    hitAt: () => ({ kind: "none" }),
    click: () => {},
    moveInto: user.moveInto,
  };
  return { store, bridge, host, user, kinds, found, vetoesAsked, copy, told, context };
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
      host.addNode({
        id: "p",
        x: 0,
        y: 400,
        width: 50,
        height: 60,
        content: titled("p"),
        outline: [2, 1],
      }),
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
        height: 12,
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
    // Leaves out r1, which holds n, a border node on it, and the edges at n: a nodesRemoved by the
    // host before the nodeUpdated.
    ({ host }) => {
      host.addNode({
        id: "nb",
        attachedTo: "n",
        side: "right",
        offset: 4,
        width: 10,
        height: 10,
        content: [],
      });
      host.updateNode("c", {
        regions: [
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
      });
    },
    // Content that needs more than the height n is given, which the engine raises it to.
    ({ host }) => host.updateNode("n", { content: tall("n") }),
    // A division whose region needs more than the height n is given, which grows n.
    ({ host }) =>
      host.updateNode("n", {
        divide: "down",
        regions: [{ id: "nr", name: "nr", size: 200, line: "solid" }],
      }),
    // A node added without a height, then resized, which leaves it one, then given content
    // that needs more than that height.
    ({ host, store, context }) => {
      host.addNode({ id: "u", x: 0, y: 900, width: 80, content: titled("u"), resizable: true });
      const slot = store.getState().slots.get("u")!;
      const gesture = resize(context, { kind: "handle", slot, handle: "bottom" }, 0, 0)!;
      gesture.move(0, 10);
      gesture.end(true);
      host.updateNode("u", { content: tall("u") });
    },
    // A node added without a height, its content changed to content that needs more: the copy
    // holds no height for it (API-export-apply-change).
    ({ host }) => {
      host.addNode({ id: "w", x: 0, y: 1000, width: 80, content: titled("w") });
      host.updateNode("w", { content: tall("w") });
    },
    // No regions: c is undivided, and Comb tells no `divide`.
    ({ host }) => host.updateNode("c", { regions: [] }),
    // Divides a container that holds a node, which moves it into the region at its position.
    ({ host }) => {
      host.addNode({
        id: "k",
        x: 0,
        y: 700,
        width: 300,
        height: 200,
        content: titled("k"),
        isContainer: true,
      });
      host.addNode({
        id: "kn",
        x: 200,
        y: 120,
        width: 40,
        height: 60,
        content: titled("kn"),
        container: "k",
      });
      host.updateNode("k", {
        divide: "across",
        regions: [
          { id: "k1", size: 150, line: "solid" },
          { id: "k2", size: 150, line: [3, 3] },
        ],
      });
    },
  ],
  nodeMoved: [
    ({ user }) => user.moveInto({ node: "n", container: null }),
    ({ user }) => user.moveInto({ node: "m", container: "r2a" }),
    ({ store }) => store.getState().nodeMoved("b", null),
    // A border node dragged along to another side, as the drag of a border node moves it, its
    // companion with it, each told.
    ({ store, bridge }) => {
      const { moved } = bridge.slide(store.getState().slots.get("b")!, 700, 30);
      store.getState().nodeMoved("b", null);
      for (const slot of moved) store.getState().nodeMoved(store.getState().nodes[slot]!.id, null);
    },
  ],
  nodeResized: [
    ({ store }) => store.getState().nodeResized("c", ["n"], ["r1", "r2"]),
    // At the left, which moves the content of c relative to it and changes the size of r1.
    ({ store, context }) => {
      const slot = store.getState().slots.get("c")!;
      const gesture = resize(context, { kind: "handle", slot, handle: "left" }, 0, 0)!;
      gesture.move(-40, 0);
      gesture.end(true);
    },
    // At the bottom, dragged up past what the content of a node given a height needs, which the
    // engine holds it at.
    ({ host, store, context }) => {
      host.addNode({ id: "t", x: 0, y: 900, width: 80, height: 300, content: tall("t") });
      host.updateNode("t", { resizable: true });
      const slot = store.getState().slots.get("t")!;
      const gesture = resize(context, { kind: "handle", slot, handle: "bottom" }, 0, 0)!;
      gesture.move(0, -1000);
      gesture.end(true);
    },
    // At the right, which changes the size of r2.
    ({ store, context }) => {
      const slot = store.getState().slots.get("c")!;
      const gesture = resize(context, { kind: "handle", slot, handle: "right" }, 0, 0)!;
      gesture.move(60, 0);
      gesture.end(true);
    },
  ],
  regionsMoved: [
    ({ store }) => store.getState().regionsMoved("c", ["r1", "r2"], ["n"]),
    // The line after r1 dragged to the right, which moves r2 and the node in it.
    ({ store, context }) => {
      const slot = store.getState().slots.get("r1")!;
      const gesture = lineDrag(context, { kind: "line", slot, divide: "across" }, 0, 0)!;
      gesture.move(30, 0);
      gesture.end(true);
    },
    // The line after the inner region r2a dragged down, which changes the sizes of regions within
    // a region and moves the node in r2b.
    ({ store, context }) => {
      const slot = store.getState().slots.get("r2a")!;
      const gesture = lineDrag(context, { kind: "line", slot, divide: "down" }, 0, 0)!;
      gesture.move(0, 20);
      gesture.end(true);
    },
  ],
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

/** The timeout of a test that drives a whole Comb through every edit of `DRIVES`, with headroom
 *  over the 5 s default, which a loaded machine has run such a test past. */
const HEAVY = 30_000;

test(
  "no change onChange delivers, no veto's arguments, and no selection onSelectionChange tells hold an object or array the store keeps",
  () => {
    // Verifies: API-edits-report-companion-moves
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
  },
  HEAVY,
);

test("a listener of onSelectionChange that writes into what it hears changes neither the store's selection nor a later one", () => {
  // Verifies: API-edits-report-companion-moves
  const { store, bridge, context } = comb();
  const listeners = listenersOf(store, bridge);
  const heard: Selection[] = [];
  listeners.onSelectionChange((selection) => heard.push(selection && { ...selection }));
  // Typed as `Comb.onSelectionChange` types it for the host application.
  type Heard = Parameters<Parameters<Comb["onSelectionChange"]>[0]>[0];
  listeners.onSelectionChange((selection: Heard) => {
    if (selection?.id === "n")
      // @ts-expect-error: what a listener hears is read-only, so the type checker refuses it.
      selection.id = "x";
  });
  // The user presses the node `id` and releases it where it was pressed, which selects it.
  const press = (id: string) =>
    nodeDrag(context, { kind: "node", slot: store.getState().slots.get(id)! }, 0, 0)!.end(true);
  press("n");
  expect(store.getState().selection).toEqual({ kind: "node", id: "n" });
  press("m");
  expect(store.getState().selection).toEqual({ kind: "node", id: "m" });
  expect(heard).toEqual([
    { kind: "node", id: "n" },
    { kind: "node", id: "m" },
  ]);
});

test("onSelectionChange tells every listener of a selection one copy of it, never the store's object, and null once it is cleared", () => {
  // Verifies: API-edits-report-companion-moves
  const { store, bridge } = comb();
  const listeners = listenersOf(store, bridge);
  const first: Readonly<Selection>[] = [];
  const second: Readonly<Selection>[] = [];
  const kept: boolean[] = [];
  listeners.onSelectionChange((selection) => {
    first.push(selection);
    kept.push(selection === store.getState().selection);
  });
  listeners.onSelectionChange((selection) => second.push(selection));
  store.getState().select({ kind: "node", id: "n" });
  store.getState().select({ kind: "edge", id: "n-m" });
  store.getState().select(null);
  expect(first).toEqual([{ kind: "node", id: "n" }, { kind: "edge", id: "n-m" }, null]);
  // The cleared selection is `null` in the store as in what is told; only the copies differ.
  expect(kept).toEqual([false, false, true]);
  expect(second.map((selection, i) => selection === first[i])).toEqual([true, true, true]);
});

/** The graph the Comb `driven` holds: each node as `nodeAdded` would tell it, with its width as
 *  the engine holds it, and its height where `nodeAdded` tells one, as the engine holds it, and
 *  each edge as `edgeAdded` would tell it. */
function held({ store, bridge }: Driven): GraphData {
  const state = store.getState();
  const nodes = [...state.slots]
    .filter(([, slot]) => !state.nodes[slot]!.region)
    .map(([id, slot]) => {
      const told = deliveryOf({ kind: "nodeAdded", by: "host", id }, state, bridge);
      const { node } = told as Extract<GraphChange, { kind: "nodeAdded" }>;
      // Read after the delivery's calls into the engine, which may detach the view.
      const { sizes } = bridge.nodeBuffers();
      const height = node.height === undefined ? {} : { height: sizes[slot * 2 + 1]! };
      return { ...node, width: sizes[slot * 2]!, ...height };
    });
  const edges = [...state.edgeSlots.keys()].map((id) => {
    const told = deliveryOf({ kind: "edgeAdded", by: "host", id }, state, bridge);
    return (told as Extract<GraphChange, { kind: "edgeAdded" }>).edge;
  });
  return { nodes, edges } as GraphData;
}

/** `data` with its nodes and its edges in the order of their identifiers. */
function ordered(data: GraphData): GraphData {
  const byId = (a: { id: string }, b: { id: string }) => (a.id < b.id ? -1 : a.id > b.id ? 1 : 0);
  return { nodes: [...data.nodes].sort(byId), edges: [...data.edges].sort(byId) };
}

/** Every object and array `values` reach. */
function reachedBy(values: readonly unknown[]): Set<object> {
  const reached = new Set<object>();
  const visit = (value: unknown) => {
    if (typeof value !== "object" || value === null || reached.has(value)) return;
    reached.add(value);
    for (const item of Object.values(value)) visit(item);
  };
  for (const value of values) visit(value);
  return reached;
}

let driven: { name: string; comb: Driven }[] | undefined;

/** Each edit of `DRIVES`, by the name of its kind and its place, made on a Comb of its own, once
 *  for the tests below, which only read them: an engine and a graph per edit is the cost of this
 *  file, which a timeout under load holds them to. */
function drivenEach(): { name: string; comb: Driven }[] {
  driven ??= Object.entries(DRIVES).flatMap(([kind, drives]) =>
    drives.map((drive, i) => {
      const made = comb();
      drive(made);
      return { name: `${kind}[${i}]`, comb: made };
    }),
  );
  return driven;
}

test(
  "a copy applyChange keeps from onChange alone equals, after every edit, the graph Comb holds, field by field",
  () => {
    // Verifies: API-export-apply-change
    const copies: Record<string, GraphData> = {};
    const graphs: Record<string, GraphData> = {};
    for (const { name, comb: made } of drivenEach()) {
      copies[name] = ordered(made.copy);
      graphs[name] = ordered(held(made));
    }
    expect(copies).toEqual(graphs);
  },
  HEAVY,
);

test("a content patch of a node given a height tells the height the engine holds, raised where the content needs more, and of a node given none tells none", () => {
  // Verifies: API-export-apply-change
  const made = comb();
  const { host, store, bridge, copy, told } = made;
  host.addNode({ id: "w", x: 0, y: 1000, width: 80, content: titled("w") });
  const heights = () => {
    const { sizes } = bridge.nodeBuffers();
    const engine = (id: string) => sizes[store.getState().slots.get(id)! * 2 + 1]!;
    const kept = (id: string) => copy.nodes.find((node) => node.id === id)!.height;
    return { engine: { n: engine("n"), w: engine("w") }, copy: { n: kept("n"), w: kept("w") } };
  };
  const before = heights();
  const updates = () =>
    told.flatMap((change) => (change.kind === "nodeUpdated" ? [change.patch] : []));
  // Content that fits the height n is given: the height told is the one it keeps.
  host.updateNode("n", { content: titled("n fits") });
  const fits = heights();
  // Content that needs more: the height told is the one the engine raised it to.
  host.updateNode("n", { content: tall("n") });
  const raised = heights();
  // A node given no height: none told, none in the copy.
  host.updateNode("w", { content: tall("w") });
  expect(fits.copy.n).toBe(before.copy.n);
  expect(raised.engine.n).toBeGreaterThan(before.engine.n);
  expect(updates()).toEqual([
    { content: [[expect.objectContaining({ text: "n fits" })]], height: fits.engine.n },
    { content: expect.any(Array), height: raised.engine.n },
    { content: expect.any(Array) },
  ]);
  expect(heights().copy).toEqual({ n: raised.engine.n, w: undefined });
});

test("a resize released on the box it began at gives the node back the height it was given at the press, so that a later edit changes nothing the host is not told", () => {
  // Verifies: API-bridge-counts-index-builds
  // Verifies: API-edits-report-companion-moves, API-export-apply-change
  const { host, store, bridge, context, copy, told } = comb();
  // `v` given no height, `g` given one below what its content needs; each with a twin never
  // resized.
  for (const id of ["v", "v twin"])
    host.addNode({ id, x: 0, y: 900, width: 80, content: tall(id), resizable: true });
  for (const id of ["g", "g twin"])
    host.addNode({ id, x: 0, y: 900, width: 80, height: 10, content: tall(id), resizable: true });
  const slot = (id: string) => store.getState().slots.get(id)!;
  const heightOf = (id: string) => bridge.nodeBuffers().sizes[slot(id) * 2 + 1]!;
  told.length = 0;
  for (const id of ["v", "g"]) {
    const gesture = resize(context, { kind: "handle", slot: slot(id), handle: "bottom" }, 0, 0)!;
    gesture.move(0, 40);
    gesture.move(0, 0);
    gesture.end(true);
  }
  expect(told).toEqual([]);
  // Content that needs less: each lays out as its twin does, as a load of the copy would.
  for (const id of ["v", "v twin", "g", "g twin"]) host.updateNode(id, { content: titled(id) });
  expect([heightOf("v"), heightOf("g")]).toEqual([heightOf("v twin"), heightOf("g twin")]);
  const kept = (id: string) => copy.nodes.find((node) => node.id === id)!.height;
  expect([kept("v"), kept("g")]).toEqual([undefined, heightOf("g")]);
});

test("a resize released where it began gives back a height past the world's limit that a node near its far end holds", () => {
  // Verifies: API-bridge-counts-index-builds
  const { host, store, bridge, context, told } = comb();
  // At y -2^120, the world's limit, a height of 2^121 puts the far side on the limit.
  const [y, height] = [-(2 ** 120), 2 ** 121];
  host.addNode({ id: "far", x: 0, y, width: 80, height, content: titled("far"), resizable: true });
  const slot = store.getState().slots.get("far")!;
  told.length = 0;
  const gesture = resize(context, { kind: "handle", slot, handle: "bottom" }, 0, 0)!;
  gesture.move(0, 40);
  gesture.move(0, 0);
  expect(() => gesture.end(true)).not.toThrow();
  expect(told).toEqual([]);
  expect(bridge.givenHeight(slot)).toBe(height);
});

test("a patch of a node's height during its resize takes the gesture, which gives nothing back", () => {
  // Verifies: API-bridge-counts-index-builds
  const { host, store, bridge, context, told } = comb();
  host.addNode({ id: "r", x: 0, y: 900, width: 80, content: titled("r"), resizable: true });
  const slot = store.getState().slots.get("r")!;
  told.length = 0;
  const gesture = resize(context, { kind: "handle", slot, handle: "bottom" }, 0, 0)!;
  gesture.move(0, 40);
  // A patch of its content leaves the given height to the release; one of its height does not.
  host.updateNode("r", { content: tall("r") });
  expect(gesture.taken(store.getState())).toBe(false);
  host.updateNode("r", { height: 300 });
  expect(gesture.taken(store.getState())).toBe(true);
  gesture.drop();
  expect(store.getState().dragged).toBeNull();
  expect(bridge.givenHeight(slot)).toBe(300);
  expect(told.map((change) => change.kind)).toEqual(["nodeUpdated", "nodeUpdated"]);
});

test(
  "the copy applyChange keeps shares no object with the store, nor with a change it was handed",
  () => {
    // Verifies: API-export-apply-change
    const found: string[] = [];
    for (const { name, comb: made } of drivenEach()) {
      found.push(...shared(made.copy, keptBy(made.store), `${name}: store`));
      found.push(...shared(made.copy, reachedBy(made.told), `${name}: change`));
    }
    expect(found).toEqual([]);
  },
  HEAVY,
);

test("a change naming a node, a region, an edge, or a label the copy does not hold leaves the copy as it was", () => {
  // Verifies: API-export-apply-change
  const { copy } = comb();
  const c = copy.nodes.find(({ id }) => id === "c")!;
  const { x, y, width } = c as { x: number; y: number; width: number };
  const height = c.height!;
  const moved = [{ id: "unheld", x: 1, y: 2 }];
  const unheld: GraphChange[] = [
    { kind: "nodeUpdated", by: "host", id: "unheld", patch: { height: 9, regions: [] } },
    { kind: "nodeMoved", by: "user", id: "unheld", x: 1, y: 2, container: null },
    { kind: "nodeMoved", by: "user", id: "unheld", side: "left", offset: 3 },
    {
      kind: "nodeResized",
      by: "user",
      id: "unheld",
      x: 1,
      y: 2,
      width: 9,
      height: 9,
      moved,
      regions: [{ id: "r1", size: 9 }],
    },
    // A node the copy holds, with a node and a region it does not.
    { kind: "nodeResized", by: "user", id: "c", x, y, width, height, moved, regions: [] },
    {
      kind: "nodeResized",
      by: "user",
      id: "c",
      x,
      y,
      width,
      height,
      moved: [],
      regions: [{ id: "unheld", size: 9 }],
    },
    { kind: "regionsMoved", by: "user", node: "unheld", regions: [{ id: "r1", size: 9 }], moved },
    { kind: "regionsMoved", by: "user", node: "c", regions: [{ id: "unheld", size: 9 }], moved },
    { kind: "nodesRemoved", by: "user", nodes: ["unheld"], edges: ["unheld"] },
    {
      kind: "edgeUpdated",
      by: "host",
      id: "unheld",
      patch: { color: 1, dash: null, labels: null },
    },
    { kind: "edgesRemoved", by: "host", edges: ["unheld"] },
    { kind: "labelMoved", by: "user", edge: "unheld", label: "l", t: 0.1, offset: 1 },
    { kind: "labelMoved", by: "user", edge: "n-m", label: "unheld", t: 0.1, offset: 1 },
    // An edge the copy holds that has no labels.
    { kind: "labelMoved", by: "user", edge: "e-m", label: "l", t: 0.1, offset: 1 },
  ];
  const changed = unheld.flatMap((change, i) => {
    const after = structuredClone(copy);
    applyChange(after, change);
    return Bun.deepEquals(after, copy, true) ? [] : [`${i}: ${change.kind}`];
  });
  expect(changed).toEqual([]);
});

test(
  "the changes a Comb told, replayed by applyChange with no store and no engine, give the copy kept while it ran",
  () => {
    // Verifies: API-export-apply-change
    // Recorded first, as plain data that reaches nothing of a Comb's.
    const recorded = drivenEach().map(({ name, comb: made }) => ({
      name,
      told: structuredClone(made.told),
      copy: structuredClone(made.copy),
    }));
    const replayed: Record<string, GraphData> = {};
    const kept: Record<string, GraphData> = {};
    for (const { name, told, copy } of recorded) {
      const fresh: GraphData = { nodes: [], edges: [] };
      for (const change of told) applyChange(fresh, change);
      replayed[name] = fresh;
      kept[name] = copy;
    }
    expect(replayed).toEqual(kept);
  },
  HEAVY,
);
