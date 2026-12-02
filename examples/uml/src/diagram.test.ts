// The example's copy of the diagram when Comb refuses a part of a sidebar's edit of a pin: the
// activity node the copy keeps holds what Comb holds, its name where Comb took it and `{stream}`
// only where the node of `{stream}` stands, as Comb told it (API-edits-report-companion-moves).
// Verifies: G-20
import { expect, test } from "bun:test";
import type { Comb, GraphChange, NodeData } from "comb";
import { nodesOf } from "./activity";
import { Diagram } from "./diagram";
import { NOTATION_DIAGRAM } from "./notation-diagram";
import type {
  ActivityNode,
  DiagramDescriptor,
  Drop,
  NodeFamily,
  NodeKind,
  NodeRecord,
} from "./shared";

/** A height for any content, as Comb's least height of a node. */
const heightOf: Comb["heightOf"] = () => 64;

/** `boxOf` of a Comb that keeps the graph of `diagram`'s copy, whose nodes all lie on the canvas:
 *  a node where its data places it, as high as its data says or else as `heightOf` gives. */
const boxesIn =
  (diagram: Diagram): Comb["boxOf"] =>
  (id) => {
    const node = diagram.node(id);
    if (!node) return undefined;
    const { x = 0, y = 0, width, height = heightOf(node.content, width) } = node;
    return { x, y, width, height };
  };

/** A diagram of one action and its input pin `p` at `offset` on its right side, streaming where
 *  `stream`, kept by a Comb that tells each change it takes, as Comb's `onChange` does, and throws
 *  on adding the node of `{stream}` beside the pin where `refuse`. */
function diagramOfPin(stream: boolean, { refuse = true, offset = 40 } = {}): Diagram {
  const action: ActivityNode = { id: "act", kind: "action", name: "Act" };
  const pin: ActivityNode = { id: "p", kind: "input-pin", name: "in", ...(stream && { stream }) };
  const place = { attachedTo: "act", side: "right" as const, offset, length: 120 };
  const nodes: NodeData[] = [
    ...nodesOf(action, { x: 200, y: 200 }, heightOf),
    ...nodesOf(pin, place, heightOf),
  ];
  const tell = (change: Partial<GraphChange>) => diagram.mirror(change as GraphChange);
  const comb = {
    load: () => {},
    heightOf,
    boxOf: (id: string) => boxesIn(diagram)(id),
    updateNode: (id: string, patch: object) => tell({ kind: "nodeUpdated", id, patch }),
    removeNodes: (ids: string[]) => tell({ kind: "nodesRemoved", nodes: ids, edges: [] }),
    addNode: (node: NodeData) => {
      if (refuse && node.id === "p-stream") throw new Error("refused");
      tell({ kind: "nodeAdded", node });
    },
  } as unknown as Comb;
  const diagram = new Diagram(comb, NOTATION_DIAGRAM);
  diagram.load(
    {
      graph: { nodes, edges: [] },
      nodes: new Map([action, pin].map((each) => [each.id, each])),
      kinds: new Map(),
      transitions: new Map(),
      flows: new Map(),
    },
    NOTATION_DIAGRAM,
  );
  return diagram;
}

test("a pin renamed and checked {stream}, whose {stream} Comb refuses, keeps the new name and does not stream", () => {
  const diagram = diagramOfPin(false);
  const refusal = diagram.editNode("p", {
    id: "p",
    kind: "input-pin",
    name: "x",
    stream: true,
  });
  expect(refusal).toBeDefined();
  expect(diagram.nodes.get("p")).toEqual({ id: "p", kind: "input-pin", name: "x" });
  expect(diagram.node("p-stream")).toBeUndefined();
});

test("a streaming pin whose {stream} Comb removes to place it anew, but refuses to add again, no longer streams", () => {
  const diagram = diagramOfPin(true);
  // The node of `{stream}` stands where it is not wanted, so the edit places it anew.
  diagram.node("p-stream")!.offset = 100;
  const refusal = diagram.editNode("p", {
    id: "p",
    kind: "input-pin",
    name: "in",
    stream: true,
  });
  expect(refusal).toBeDefined();
  expect(diagram.node("p-stream")).toBeUndefined();
  expect(diagram.nodes.get("p")).toEqual({ id: "p", kind: "input-pin", name: "in" });
});

test("a pin dragged past its name and checked {stream} takes {stream} on the side away from its name as it stands", () => {
  // The pin at 60 has its name before it, at 16, since the side leaves no room after it.
  const diagram = diagramOfPin(false, { refuse: false, offset: 60 });
  expect(diagram.node("p-name")?.offset).toBe(16);
  // A border node is dragged alone, so the name stays at 16 as the pin passes it to 30.
  diagram.mirror({
    kind: "nodeMoved",
    id: "p",
    side: "right",
    offset: 30,
  } as unknown as GraphChange);
  expect(
    diagram.editNode("p", { id: "p", kind: "input-pin", name: "in", stream: true }),
  ).toBeUndefined();
  // After the pin, away from the name: 30 + 8 + 4 + 32.
  expect(diagram.node("p-stream")?.offset).toBe(74);
  expect(diagram.nodes.get("p")).toMatchObject({ stream: true });
});

/** A family no diagram of the example shows: a box, which lands where it is dropped, and a pin,
 *  which rides a box with a tag of its name beside it, the tag riding the pin. */
const STAND_IN: NodeFamily = {
  kinds: ["stand-in-box", "stand-in-pin"] as unknown as NodeKind[],
  create: (id, kind) => ({ id, kind, name: "new" }) as NodeRecord,
  contentOf: ({ name = "" }) => [[{ kind: "text", role: "title", text: name }]],
  nodesOf: (record, place) => {
    const content = STAND_IN.contentOf(record);
    if (!("attachedTo" in place))
      return [{ id: record.id, x: place.x - 50, y: place.y - 32, width: 100, content }];
    const { attachedTo, side, offset } = place;
    const tag = {
      id: `${record.id}-tag`,
      width: 60,
      content,
      attachedTo,
      side,
      offset: offset + 40,
      rides: record.id,
    };
    return [{ id: record.id, width: 16, content: [], attachedTo, side, offset }, tag];
  },
  nameOf: ({ id, name }) =>
    id.includes("pin")
      ? { id: `${id}-tag`, content: STAND_IN.contentOf({ name } as NodeRecord) }
      : undefined,
  companionsOf: ({ id }) => (id.includes("pin") ? [`${id}-tag`] : []),
  borders: { ["stand-in-pin" as NodeKind]: ["stand-in-box" as NodeKind] },
};

/** A diagram described by a descriptor of the stand-in family, kept by a Comb that tells each
 *  change it takes, as Comb's `onChange` does. */
function standInDiagram(): Diagram {
  const tell = (change: Partial<GraphChange>) => diagram.mirror(change as GraphChange);
  const comb = {
    load: () => {},
    heightOf,
    boxOf: (id: string) => boxesIn(diagram)(id),
    updateNode: (id: string, patch: object) => tell({ kind: "nodeUpdated", id, patch }),
    removeNodes: (ids: string[]) => tell({ kind: "nodesRemoved", nodes: ids, edges: [] }),
    addNode: (node: NodeData) => tell({ kind: "nodeAdded", node }),
  } as unknown as Comb;
  const descriptor: DiagramDescriptor = {
    ...NOTATION_DIAGRAM,
    id: "stand-in",
    family: STAND_IN,
    nodes: [],
    partition: undefined,
  };
  const diagram = new Diagram(comb, descriptor);
  return diagram;
}

test("a node of a family no diagram shows is dropped, edited, and deleted through the diagram by its descriptor alone", () => {
  // Verifies: G-12
  const diagram = standInDiagram();
  const box = diagram.dropped("stand-in-box", "box-1", 100, 100);
  expect(box).toMatchObject({ nodes: [{ id: "box-1", x: 50, y: 68 }] });
  diagram.add(box as Drop);
  // On the right side of the box, 20 below its top.
  const pin = diagram.dropped("stand-in-pin", "pin-1", 150, 88);
  expect(pin).toMatchObject({
    nodes: [{ id: "pin-1", attachedTo: "box-1", side: "right", offset: 20 }, { id: "pin-1-tag" }],
  });
  diagram.add(pin as Drop);
  expect(diagram.kindOf("pin-1")).toBe("stand-in-pin" as NodeKind);
  expect(
    diagram.editNode("pin-1", {
      id: "pin-1",
      kind: "stand-in-pin",
      name: "renamed",
    } as unknown as NodeRecord),
  ).toBeUndefined();
  expect(diagram.node("pin-1-tag")?.content).toEqual([
    [{ kind: "text", role: "title", text: "renamed" }],
  ]);
  expect(diagram.nodes.get("pin-1")).toMatchObject({ name: "renamed" });
  expect(diagram.deletable(["pin-1-tag"])).toBe(false);
  expect(diagram.deletable(["pin-1"])).toBe(true);
  // Comb removes the tag with the pin it rides, and its removal names both; the stand-in Comb tells
  // what it is handed, so this decides only that the copy drops what a removal names.
  const removal = { kind: "nodesRemoved", nodes: ["pin-1", "pin-1-tag"], edges: [] };
  diagram.mirror(removal as unknown as GraphChange);
  expect(diagram.node("pin-1-tag")).toBeUndefined();
  expect(diagram.nodes.has("pin-1")).toBe(false);
});
