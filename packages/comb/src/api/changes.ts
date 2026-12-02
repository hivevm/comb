// How a change the store records reaches the host application: `GraphChange`, what `onChange`
// delivers, read from the store and the engine's buffer as copies no listener can reach into
// (API-edits-report-companion-moves), and the listeners of `onChange` and `onSelectionChange`
// told from one subscription; the listeners of `onContentClick`, told of each click on an
// element (REN-node-content-and-outline-hits); and `applyChange`, which applies a change to the
// host application's copy of the graph (API-export-apply-change).
import { positionAt, type Bridge } from "../bridge";
import type { ContentClick } from "../interaction";
import {
  edgeNamed,
  type By,
  type EdgeFields,
  type EdgeSource,
  type EdgeTarget,
  type EdgeData,
  type EdgeLabelData,
  type KeptLabel,
  type Outline,
  type EdgePatch,
  type GraphData,
  type GraphState,
  type GraphStore,
  type NodeContent,
  type NodeData,
  type NodePatch,
  type RegionData,
  type Selection,
  type Side,
  type StoreChange,
} from "../store";

/** An end of an edge as `edgeAdded` tells it: one on a node with its side `S` filled in, one on
 *  an edge as given (API-edges-dock-nodes-or-edges, *Ends*). */
type SidedEnd<E, S extends string> = E extends unknown
  ? S extends keyof E
    ? E[S] extends undefined
      ? E
      : E & Required<Pick<E, S>>
    : E
  : never;

/** An edge as `edgeAdded` tells it, as Comb keeps it: its defaults filled, its labels' places
 *  among them, and the side of each end on a node. */
type AddedEdge = Readonly<
  Omit<EdgeFields, "labels"> &
    Required<Pick<EdgeFields, "color" | "arrow">> & {
      readonly labels?: readonly Readonly<KeptLabel>[];
    } & SidedEnd<EdgeSource, "sourceSide"> &
    SidedEnd<EdgeTarget, "targetSide">
>;

/** The attributes `updateEdge` changes on an edge, as `edgeUpdated` reports them merged: its
 *  colour, arrowhead, lightning bolt, dash pattern or none, and labels, their places filled in,
 *  or none (API-edits-report-companion-moves, API-edges-dock-nodes-or-edges). */
type EdgeChangePatch = {
  readonly [K in keyof EdgePatch]: K extends "labels"
    ? readonly Readonly<KeptLabel>[] | null
    : EdgePatch[K];
};

/** A region and its size along the direction of its division, as Comb keeps it now. */
export type RegionSize = { readonly id: string; readonly size: number };

/** One change of the graph, by its `kind` and by who made it, `"user"` or `"host"`, as
 *  `onChange` delivers it (API-edits-report-companion-moves). */
export type GraphChange =
  /** `load` replaced the graph. */
  | { readonly kind: "loaded"; readonly by: "host" }
  /** `addNode` added `node`, as Comb took it. */
  | { readonly kind: "nodeAdded"; readonly by: "host"; readonly node: Readonly<NodeData> }
  /** `updateNode` changed the node `id` by `patch`, its content as Comb keeps it; of a node
   *  given a height, by its data, a patch, or a resize, the height Comb holds where the patch
   *  changed what the height follows, its content, its division, or its height, as raised
   *  (API-export-apply-change). */
  | {
      readonly kind: "nodeUpdated";
      readonly by: "host";
      readonly id: string;
      readonly patch: Readonly<NodePatch>;
    }
  /** A drag left the node `id` at `x`, `y`, relative to `container`, the identifier of the
   *  container it lies in, or on the canvas for `null` (API-edits-report-companion-moves); or, by
   *  the host, `updateNode` moved it into the first region of a region it divided anew, or, of
   *  the node it divided while that node held it, into the region at its position, else the
   *  first (ARCH-regions-are-container-slots). */
  | {
      readonly kind: "nodeMoved";
      readonly by: By;
      readonly id: string;
      readonly x: number;
      readonly y: number;
      readonly container: string | null;
    }
  /** A drag left the border node `id` on `side` of the node it rides, at `offset` along it
   *  (ARCH-border-nodes-and-companions, API-edits-report-companion-moves); or a change of the place
   *  of the leader it rides as a companion moved it there, by whoever made that change
   *  (API-edits-report-companion-moves). */
  | {
      readonly kind: "nodeMoved";
      readonly by: By;
      readonly id: string;
      readonly side: Side;
      readonly offset: number;
    }
  /** A resize left the node `id` at `x`, `y`, relative to its container, `width` × `height`; of
   *  the nodes that lie directly in it, `moved` names each whose position relative to it changed,
   *  with that position, since a resize at the left or the top keeps them where they lie in the
   *  world (API-edits-report-companion-moves). */
  | {
      readonly kind: "nodeResized";
      readonly by: "user";
      readonly id: string;
      readonly x: number;
      readonly y: number;
      readonly width: number;
      readonly height: number;
      readonly moved: readonly { readonly id: string; readonly x: number; readonly y: number }[];
      /** Its regions whose size the resize changed, each with its size now
       *  (ARCH-regions-are-container-slots). */
      readonly regions: readonly RegionSize[];
    }
  /** A drag of a line of the divided node `node` changed the sizes of its regions `regions`, and
   *  the positions relative to their region of the nodes `moved`, each with that position
   *  (ARCH-regions-are-container-slots, *Lines*). */
  | {
      readonly kind: "regionsMoved";
      readonly by: "user";
      readonly node: string;
      readonly regions: readonly RegionSize[];
      readonly moved: readonly { readonly id: string; readonly x: number; readonly y: number }[];
    }
  /** The nodes `nodes` were removed, and with them the edges `edges`. */
  | {
      readonly kind: "nodesRemoved";
      readonly by: By;
      readonly nodes: readonly string[];
      readonly edges: readonly string[];
    }
  /** The edge `edge` was added, as Comb keeps it, its defaults filled, its labels' places among
   *  them. */
  | {
      readonly kind: "edgeAdded";
      readonly by: By;
      readonly edge: AddedEdge;
    }
  /** `updateEdge` changed the edge `id` by `patch`, as Comb merged it. */
  | {
      readonly kind: "edgeUpdated";
      readonly by: "host";
      readonly id: string;
      readonly patch: EdgeChangePatch;
    }
  /** The edges `edges` were removed. */
  | {
      readonly kind: "edgesRemoved";
      readonly by: By;
      readonly edges: readonly string[];
    }
  /** A drag left the label `label` of the edge `edge` at path parameter `t` and label offset
   *  `offset`; the edge's other labels stayed (API-edges-dock-nodes-or-edges). */
  | {
      readonly kind: "labelMoved";
      readonly by: "user";
      readonly edge: string;
      readonly label: string;
      readonly t: number;
      readonly offset: number;
    };

/** The change of an edge `change` names, as `onChange` delivers it: the edge as the store keeps
 *  it, its colour and arrowhead filled, or the patch as merged. */
function edgeDeliveryOf(
  change: Extract<StoreChange, { kind: "edgeAdded" | "edgeUpdated" }>,
  state: GraphState,
): GraphChange {
  if (change.kind === "edgeUpdated") {
    // Copies all down, so that no listener reaches into what the store keeps.
    const { dash, labels, ...patch } = change.patch;
    return {
      kind: change.kind,
      by: change.by,
      id: change.id,
      patch: {
        ...patch,
        ...(dash === undefined ? {} : { dash: dash && ([dash[0], dash[1]] as const) }),
        ...(labels === undefined ? {} : { labels: labels && copiedLabels(labels) }),
      },
    };
  }
  const { dash, labels, ...edge } = edgeNamed(state, change.id).edge;
  return {
    kind: change.kind,
    by: change.by,
    // The snapshot filled in the side of each end on a node, and no other.
    edge: {
      ...edge,
      color: edge.color!,
      arrow: edge.arrow!,
      ...(dash ? { dash: [dash[0], dash[1]] as const } : {}),
      ...(labels ? { labels: copiedLabels(labels) } : {}),
    } as AddedEdge,
  };
}

/** A copy of `labels` the store keeps, their places filled in, so that no listener reaches into
 *  it. */
function copiedLabels(labels: readonly EdgeLabelData[]): readonly KeptLabel[] {
  return labels.map((label) => ({ ...(label as KeptLabel) }));
}

/** The height the node in `slot` has, as the engine keeps it. */
function heightAt(bridge: Bridge, slot: number): number {
  return bridge.nodeBuffers().sizes[slot * 2 + 1]!;
}

/** Where the delivery of `nodeUpdated` reads what it tells of the node in `slot`. */
interface PatchRead {
  readonly state: GraphState;
  readonly bridge: Bridge;
  readonly slot: number;
}

/** For each field of `NodePatch`, where the delivery of `nodeUpdated` reads it once the patch
 *  changed it: what the engine keeps from the engine, what the store keeps from the node's view,
 *  each a copy no listener reaches into, none where the node has none. A new field of a patch
 *  takes its entry here, which the type checker asks for. */
export const NODE_PATCH_READS: {
  readonly [K in keyof Required<NodePatch>]: (read: PatchRead) => NodePatch[K];
} = {
  // The content the engine keeps, built for this delivery (REN-node-content-and-outline-hits).
  content: ({ bridge, slot }) => bridge.content(slot),
  // The height the node has, raised where the patch's was below its content's.
  height: ({ bridge, slot }) => heightAt(bridge, slot),
  resizable: ({ state, slot }) => state.nodes[slot]!.resizable,
  // How its outline is drawn (REN-node-shapes-cover-uml).
  outline: ({ state, slot }) => {
    const { outline } = state.nodes[slot]!;
    return typeof outline === "object" ? [outline[0], outline[1]] : outline;
  },
  divide: ({ state, slot }) => state.nodes[slot]!.divide,
  regions: ({ state, bridge, slot }) => regionsAt(state, bridge, slot),
  // A border node's side, and its offset as the engine holds it within that side, so that the
  // host's copy follows what Comb took (ARCH-border-nodes-and-companions).
  side: ({ bridge, slot }) => bridge.borderOf(slot)?.side,
  offset: ({ bridge, slot }) => bridge.borderOf(slot)?.offset,
};

/** The fields of a patch the height of a node follows: the engine lays the node out anew from its
 *  content, its division, and the height given, raising that height to what they need
 *  (REN-node-content-and-outline-hits, *Layout*; ARCH-regions-are-container-slots, *Division*). */
const HEIGHT_FOLLOWS: readonly (keyof NodePatch)[] = ["content", "divide", "regions", "height"];

/** The change `nodeUpdated` as `onChange` delivers it: each field the patch changed, read where
 *  `NODE_PATCH_READS` names, and left out where the node has none; and, of a node given a
 *  height, the height the engine holds where the patch changed a field it follows, so that the
 *  host's copy holds it as the engine does (API-export-apply-change). */
function nodeUpdatedOf(
  change: Extract<StoreChange, { kind: "nodeUpdated" }>,
  state: GraphState,
  bridge: Bridge,
): GraphChange {
  const read: PatchRead = { state, bridge, slot: state.slots.get(change.id)! };
  const heightTold =
    state.nodes[read.slot]!.heightGiven === true &&
    HEIGHT_FOLLOWS.some((field) => change.fields.includes(field));
  const patch: NodePatch = {};
  // In the table's order, whatever order the host's patch named its fields in.
  for (const field of Object.keys(NODE_PATCH_READS) as (keyof NodePatch)[])
    if (change.fields.includes(field) || (field === "height" && heightTold))
      readInto(patch, field, read);
  return { kind: change.kind, by: change.by, id: change.id, patch };
}

/** `patch` with its field `field` read where `NODE_PATCH_READS` names, none where the node has
 *  none. */
function readInto<K extends keyof NodePatch>(patch: NodePatch, field: K, read: PatchRead): void {
  const value = NODE_PATCH_READS[field](read);
  if (value !== undefined) patch[field] = value;
}

/** The size of the region in `slot` as the engine holds it, apart from its extent, which the
 *  last region of a division stretches to the rest: what a load of the host's data gives again
 *  (ARCH-regions-are-container-slots, *Division*). */
function sizeAt(bridge: Bridge, slot: number): number {
  return bridge.regionSize(slot)!;
}

/** The regions of the node in `slot` as the host application's type has them, each with its
 *  size as the engine holds it, at every depth (ARCH-regions-are-container-slots). */
function regionsAt(state: GraphState, bridge: Bridge, slot: number): RegionData[] {
  const order = [...bridge.regionsOf(slot)];
  const byId = new Map<string, RegionData[]>();
  const top: RegionData[] = [];
  const own = state.nodes[slot]!.id;
  for (const at of order) {
    const view = state.nodes[at]!;
    const { name, line, divide } = view.region!;
    const region: RegionData = { id: view.id, size: sizeAt(bridge, at), line };
    if (typeof line !== "string") region.line = [line[0], line[1]];
    if (name !== undefined) region.name = name;
    if (divide !== undefined) region.divide = divide;
    const into = view.container === own ? top : byId.get(view.container!)!;
    into.push(region);
    const inner: RegionData[] = [];
    byId.set(view.id, inner);
    if (divide !== undefined) region.regions = inner;
  }
  return top;
}

/** Each of `regions`, by identifier, with its size as the engine holds it now. */
function regionSizes(state: GraphState, bridge: Bridge, regions: readonly string[]) {
  return regions.map((id) => ({ id, size: sizeAt(bridge, state.slots.get(id)!) }));
}

/** The change `nodeResized` as `onChange` delivers it: the node's box, its position relative to
 *  its container, and the positions relative to it of the nodes the resize moved there. */
function nodeResizedOf(
  change: Extract<StoreChange, { kind: "nodeResized" }>,
  state: GraphState,
  bridge: Bridge,
): GraphChange {
  const slot = state.slots.get(change.id)!;
  // Read before the next call into the engine, which may detach the view.
  const { sizes } = bridge.nodeBuffers();
  const [width, height] = [sizes[slot * 2]!, sizes[slot * 2 + 1]!];
  const { x, y } = placeOf(state, bridge, slot);
  const moved = movedOf(state, bridge, change.moved);
  const regions = regionSizes(state, bridge, change.regions);
  return { kind: change.kind, by: change.by, id: change.id, x, y, width, height, moved, regions };
}

/** Each node of `moved` with its position relative to its container now. */
function movedOf(state: GraphState, bridge: Bridge, moved: readonly string[]) {
  return moved.map((id) => {
    const at = placeOf(state, bridge, state.slots.get(id)!);
    return { id, x: at.x, y: at.y };
  });
}

/** The border node in `slot` as `nodeAdded` delivers it: `width` wide, with `outline` where it has
 *  one, on `side` at the offset the engine held within it (ARCH-border-nodes-and-companions), with
 *  its height as raised where given, and as a companion with the leader it rides
 *  (API-edits-report-companion-moves). */
function borderAddedOf(
  state: GraphState,
  bridge: Bridge,
  slot: number,
  {
    width,
    outline,
    side,
    offset,
  }: { width: number; outline?: Outline; side: Side; offset: number },
): NodeData {
  const { id, shape, attachedTo, rides, heightGiven } = state.nodes[slot]!;
  const content = bridge.content(slot);
  const border: NodeData = { id, width, shape, content, attachedTo: attachedTo!, side, offset };
  if (rides !== undefined) border.rides = rides;
  if (outline !== undefined) border.outline = outline;
  if (heightGiven) border.height = heightAt(bridge, slot);
  return border;
}

/** The change `nodeAdded` as `onChange` delivers it: the node as Comb took it, its position
 *  relative to its container, its height as raised, and its content built for this delivery. */
function nodeAddedOf(
  change: Extract<StoreChange, { kind: "nodeAdded" }>,
  state: GraphState,
  bridge: Bridge,
): GraphChange {
  const slot = state.slots.get(change.id)!;
  const { id, shape, isContainer, heightGiven, resizable, divide } = state.nodes[slot]!;
  // A copy of the store's outline, as nodeUpdated delivers it, which no listener reaches into.
  const outline = NODE_PATCH_READS.outline({ state, bridge, slot });
  // As wide as the engine keeps it, of a divided node as its regions made it.
  const width = bridge.nodeBuffers().sizes[slot * 2]!;
  const place = bridge.borderOf(slot);
  if (place) {
    const border = borderAddedOf(state, bridge, slot, { width, outline, ...place });
    return { kind: change.kind, by: change.by, node: border };
  }
  const { x, y, container } = placeOf(state, bridge, slot);
  const node: NodeData = { id, x, y, width, shape, content: bridge.content(slot) };
  if (container !== null) node.container = container;
  if (outline !== undefined) node.outline = outline;
  if (isContainer !== undefined) node.isContainer = isContainer;
  // The height as Comb took it: raised where it was below its content's.
  if (heightGiven) node.height = heightAt(bridge, slot);
  if (resizable !== undefined) node.resizable = resizable;
  if (divide !== undefined) {
    node.divide = divide;
    node.regions = regionsAt(state, bridge, slot);
  }
  return { kind: change.kind, by: change.by, node };
}

/** Where the node in `slot` lies: its position relative to its container, the difference of the
 *  world positions the engine keeps, or its world position on the canvas, and the identifier of
 *  its container, or `null` on the canvas (API-edits-report-companion-moves). */
function placeOf(state: GraphState, bridge: Bridge, slot: number) {
  const positions = bridge.positions();
  const { container } = state.nodes[slot]!;
  const at = positionAt(positions, slot);
  if (container === undefined) return { ...at, container: null };
  const origin = positionAt(positions, state.slots.get(container)!);
  return { x: at.x - origin.x, y: at.y - origin.y, container };
}

/** The change `nodeMoved` as `onChange` delivers it: where the node lies relative to its
 *  container, or a border node's side and offset (ARCH-border-nodes-and-companions). */
function nodeMovedOf(
  change: Extract<StoreChange, { kind: "nodeMoved" }>,
  state: GraphState,
  bridge: Bridge,
): GraphChange {
  const slot = state.slots.get(change.id)!;
  const place = bridge.borderOf(slot);
  if (place) {
    const { side, offset } = place;
    return { kind: change.kind, by: change.by, id: change.id, side, offset };
  }
  const { x, y, container } = placeOf(state, bridge, slot);
  return { kind: change.kind, by: change.by, id: change.id, x, y, container };
}

/** A change of one node, which `nodeChangeOf` delivers. */
type NodeChange = Extract<StoreChange, { kind: "nodeAdded" | "nodeUpdated" | "nodeResized" }>;

/** The kinds of `NodeChange`. */
const NODE_CHANGES: ReadonlySet<StoreChange["kind"]> = new Set([
  "nodeAdded",
  "nodeUpdated",
  "nodeResized",
]);

/** Whether `change` is a change of one node. */
const isNodeChange = (change: StoreChange): change is NodeChange => NODE_CHANGES.has(change.kind);

/** The change of a node `change` names, as `onChange` delivers it. */
function nodeChangeOf(change: NodeChange, state: GraphState, bridge: Bridge): GraphChange {
  switch (change.kind) {
    case "nodeAdded":
      return nodeAddedOf(change, state, bridge);
    case "nodeUpdated":
      return nodeUpdatedOf(change, state, bridge);
    case "nodeResized":
      return nodeResizedOf(change, state, bridge);
  }
}

/** The change of the graph `change` names, as `onChange` delivers it: what it carries read from
 *  `state` and, for a position, from the engine's buffer as it is now. */
export function deliveryOf(change: StoreChange, state: GraphState, bridge: Bridge): GraphChange {
  if (isNodeChange(change)) return nodeChangeOf(change, state, bridge);
  switch (change.kind) {
    case "loaded":
      return { kind: change.kind, by: change.by };
    case "nodeMoved":
      return nodeMovedOf(change, state, bridge);
    case "nodesRemoved":
      return {
        kind: change.kind,
        by: change.by,
        nodes: [...change.nodes],
        edges: [...change.edges],
      };
    case "edgesRemoved":
      return { kind: change.kind, by: change.by, edges: [...change.edges] };
    case "edgeAdded":
    case "edgeUpdated":
      return edgeDeliveryOf(change, state);
    case "regionsMoved":
      return {
        kind: change.kind,
        by: change.by,
        node: change.node,
        regions: regionSizes(state, bridge, change.regions),
        moved: movedOf(state, bridge, change.moved),
      };
    case "labelMoved": {
      const labels = edgeNamed(state, change.edge).edge.labels!;
      const { t, offset } = labels.find(({ id }) => id === change.label)!;
      const { kind, by, edge, label } = change;
      return { kind, by, edge, label, t, offset };
    }
  }
}

/** A copy of `content`, all down, as `applyChange` takes it into the host's copy. */
function copiedContent(content: NodeContent): NodeContent {
  return content.map((row) =>
    row === "separator"
      ? row
      : row.map((element) => {
          if (element.kind === "progress")
            return { ...element, segments: element.segments.map((segment) => ({ ...segment })) };
          if (element.kind === "metric") return { ...element, trend: { ...element.trend } };
          return { ...element };
        }),
  );
}

/** A copy of `outline`. */
const copiedOutline = (outline: Outline): Outline =>
  typeof outline === "string" ? outline : [outline[0], outline[1]];

/** A copy of `regions`, at every depth. A walk that does not recurse, so that a tree of any depth
 *  is copied. */
function copiedRegions(regions: readonly RegionData[]): RegionData[] {
  const top: RegionData[] = [];
  const pending: [readonly RegionData[], RegionData[]][] = [[regions, top]];
  for (let next = pending.pop(); next; next = pending.pop()) {
    const [from, into] = next;
    for (const { line, regions: inner, ...region } of from) {
      const copy: RegionData = {
        ...region,
        line: typeof line === "string" ? line : [line[0], line[1]],
      };
      if (inner) {
        copy.regions = [];
        pending.push([inner, copy.regions]);
      }
      into.push(copy);
    }
  }
  return top;
}

/** A copy of `node`, all down. */
function copiedNode(node: Readonly<NodeData>): NodeData {
  const { content, outline, regions, ...rest } = node;
  const copy = { ...rest, content: copiedContent(content) } as NodeData;
  if (outline !== undefined) copy.outline = copiedOutline(outline);
  if (regions !== undefined) (copy as { regions?: RegionData[] }).regions = copiedRegions(regions);
  return copy;
}

/** A copy of `edge`, all down. */
function copiedEdge(edge: Readonly<EdgeData>): EdgeData {
  const { dash, labels, ...rest } = edge;
  const copy = { ...rest } as EdgeData;
  if (dash !== undefined) copy.dash = [dash[0], dash[1]];
  if (labels !== undefined) copy.labels = copiedLabels(labels);
  return copy;
}

/** The nodes of `graph` by identifier, each of a list a change names found in one pass. */
function nodesById(graph: GraphData): Map<string, NodeData> {
  return new Map(graph.nodes.map((node) => [node.id, node]));
}

/** Gives `regions`, at every depth, the sizes `sizes` names by identifier; a region they do not
 *  name keeps its size. A walk that does not recurse, so that a tree of any depth takes them. */
function sized(regions: readonly RegionData[] | undefined, sizes: readonly RegionSize[]): void {
  const size = new Map(sizes.map((each) => [each.id, each.size]));
  const pending = [...(regions ?? [])];
  for (let region = pending.pop(); region; region = pending.pop()) {
    region.size = size.get(region.id) ?? region.size;
    pending.push(...(region.regions ?? []));
  }
}

/** Sets the position relative to its container of each node of `moved` that `graph` holds. */
function placed(
  graph: GraphData,
  moved: readonly { readonly id: string; readonly x: number; readonly y: number }[],
): void {
  if (moved.length === 0) return;
  const nodes = nodesById(graph);
  for (const { id, x, y } of moved) {
    const node = nodes.get(id);
    if (node) Object.assign(node, { x, y });
  }
}

/** Drops from `graph` the nodes `nodes` and the edges `edges` name. */
function without(graph: GraphData, nodes: readonly string[], edges: readonly string[]): void {
  const [goneNodes, goneEdges] = [new Set(nodes), new Set(edges)];
  if (goneNodes.size > 0) graph.nodes = graph.nodes.filter(({ id }) => !goneNodes.has(id));
  if (goneEdges.size > 0) graph.edges = graph.edges.filter(({ id }) => !goneEdges.has(id));
}

/** The node of `graph` named `id`, as one whose fields a change may set. */
const nodeIn = (graph: GraphData, id: string) =>
  graph.nodes.find((node) => node.id === id) as Record<string, unknown> | undefined;

/** The edge of `graph` named `id`. */
const edgeIn = (graph: GraphData, id: string) => graph.edges.find((edge) => edge.id === id);

/** How `applyChange` applies each kind of change to the host application's copy; the type
 *  checker fails it where a kind is left out (API-export-apply-change). */
const APPLY: {
  readonly [K in GraphChange["kind"]]: (
    graph: GraphData,
    change: Extract<GraphChange, { kind: K }>,
  ) => void;
} = {
  // The host sets its copy to what it loads; the defaults Comb filled in are not told.
  loaded: () => {},
  nodeAdded: (graph, { node }) => void graph.nodes.push(copiedNode(node)),
  nodeUpdated: (graph, { id, patch }) => {
    const node = nodeIn(graph, id);
    if (!node) return;
    const { content, outline, regions, ...rest } = patch;
    Object.assign(node, rest);
    if (content !== undefined) node.content = copiedContent(content);
    if (outline !== undefined) node.outline = copiedOutline(outline);
    if (regions === undefined) return;
    if (regions.length > 0) node.regions = copiedRegions(regions);
    else {
      // Undivided: Comb tells no `divide` then.
      delete node.divide;
      delete node.regions;
    }
  },
  nodeMoved: (graph, change) => {
    const node = nodeIn(graph, change.id);
    if (!node) return;
    if ("side" in change)
      return void Object.assign(node, { side: change.side, offset: change.offset });
    Object.assign(node, { x: change.x, y: change.y });
    if (change.container === null) delete node.container;
    else node.container = change.container;
  },
  nodeResized: (graph, { id, x, y, width, height, moved, regions }) => {
    const node = nodeIn(graph, id);
    if (node) {
      Object.assign(node, { x, y, width, height });
      sized(node.regions as RegionData[] | undefined, regions);
    }
    placed(graph, moved);
  },
  regionsMoved: (graph, { node, regions, moved }) => {
    sized(nodeIn(graph, node)?.regions as RegionData[] | undefined, regions);
    placed(graph, moved);
  },
  nodesRemoved: (graph, { nodes, edges }) => without(graph, nodes, edges),
  edgeAdded: (graph, { edge }) => void graph.edges.push(copiedEdge(edge as EdgeData)),
  edgeUpdated: (graph, { id, patch }) => {
    const edge = edgeIn(graph, id) as Record<string, unknown> | undefined;
    if (!edge) return;
    const { dash, labels, ...rest } = patch;
    Object.assign(edge, rest);
    // `null` clears a dash or the labels, which a patch replaces whole.
    if (dash === null) delete edge.dash;
    else if (dash !== undefined) edge.dash = [dash[0], dash[1]];
    if (labels === null) delete edge.labels;
    else if (labels !== undefined) edge.labels = copiedLabels(labels);
  },
  edgesRemoved: (graph, { edges }) => without(graph, [], edges),
  labelMoved: (graph, { edge: id, label: moved, t, offset }) => {
    const edge = edgeIn(graph, id);
    if (edge?.labels?.some((label) => label.id === moved))
      edge.labels = edge.labels.map((label) =>
        label.id === moved ? { ...label, t, offset } : label,
      );
  },
};

/** Applies `change`, as `onChange` delivered it, to the host application's copy of the graph
 *  `graph`, in place, as Comb applied it; a node, a region, an edge, or a label the change names
 *  that `graph` does not hold is left alone. It needs no Comb and no engine
 *  (API-export-apply-change). */
export function applyChange(graph: GraphData, change: GraphChange): void {
  (APPLY[change.kind] as (graph: GraphData, change: GraphChange) => void)(graph, change);
}

/** `onChange` and `onSelectionChange` of one Comb, told from one subscription to `store`, so that
 *  a change of the graph reaches its listeners before the selection it cleared reaches theirs.
 *  Deliveries wait in one queue, so that a change a listener makes reaches every listener after
 *  the one being delivered, in the order made; a listener that throws keeps no other from being
 *  told, and the first error is thrown on once the queue is empty. */
export function listenersOf(store: GraphStore, bridge: Bridge) {
  const changes = new Set<(change: GraphChange) => void>();
  const selections = new Set<(selection: Readonly<Selection>) => void>();
  const add =
    <A>(set: Set<(value: A) => void>) =>
    (listener: (value: A) => void) => {
      // A registration of its own, so that one listener registered twice is told twice.
      const registration = (value: A) => listener(value);
      set.add(registration);
      return () => void set.delete(registration);
    };
  const queue: (() => void)[] = [];
  let delivering = false;
  const tell = <A>(set: Set<(value: A) => void>, value: A) =>
    queue.push(...[...set].map((listener) => () => listener(value)));
  store.subscribe((state, previous) => {
    if (state.change !== previous.change && state.change && changes.size > 0)
      tell(changes, deliveryOf(state.change, state, bridge));
    // A copy, one per delivery, so that a listener that writes into it changes nothing the store
    // keeps (the convention *Hand the host copies*).
    if (state.selection !== previous.selection)
      tell(selections, state.selection && { ...state.selection });
    if (delivering) return;
    delivering = true;
    const failed: unknown[] = [];
    try {
      for (let next = queue.shift(); next; next = queue.shift()) {
        try {
          next();
        } catch (error) {
          failed.push(error);
        }
      }
    } finally {
      delivering = false;
    }
    if (failed.length > 0) throw failed[0];
  });
  return { onChange: add(changes), onSelectionChange: add(selections) };
}

/** `onContentClick` of one Comb, and the function that tells its listeners of a click: each is
 *  told, a listener that throws keeping no other from being told, and the first error is thrown
 *  on once all were. */
export function contentClicksOf(): {
  onContentClick(listener: (click: ContentClick) => void): () => void;
  tell(click: ContentClick): void;
} {
  const listeners = new Set<(click: ContentClick) => void>();
  return {
    onContentClick(listener) {
      // A registration of its own, so that one listener registered twice is told twice.
      const registration = (click: ContentClick) => listener(click);
      listeners.add(registration);
      return () => void listeners.delete(registration);
    },
    tell(click) {
      const failed: unknown[] = [];
      for (const listener of [...listeners]) {
        try {
          listener(click);
        } catch (error) {
          failed.push(error);
        }
      }
      if (failed.length > 0) throw failed[0];
    },
  };
}
