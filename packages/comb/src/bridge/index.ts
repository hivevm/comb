// The facade of the engine, in the bridge, the one module that imports the WebAssembly package
// (ARCH-one-workspace-per-example), beside the writers of a load's columns in `columns.ts`.
// Structured data crosses as generated types through serde-wasm-bindgen, but for a load's nodes and
// edges, which cross as columns of strings in pieces or one typed array each; node positions and
// the results of a viewport query are read through views on the engine's buffers, created anew on
// every read because growing memory detaches older views (API-bridge-counts-index-builds). Every
// answer of more than one value is a generated type, and the bridge decodes nothing by index.
import init, {
  checkGraphSize,
  checkContentBudget,
  badgePaddingX,
  badgePaddingY,
  bandThickness,
  checkIdBudget,
  columnLimit,
  contentBudget,
  DetailLevel,
  EdgeField,
  idBudget,
  idLimit,
  labelLimit,
  rowLimit,
  segmentLimit,
  textLimit,
  Engine,
  initSync,
  MeshBuffer,
  MeshDetail,
  MeshOf,
  NodeField,
  KindCode,
  type BorderPlace,
  type ContainerError,
  type ContentElement,
  type InitOutput,
  type EdgeInput,
  type EdgePatch,
  type ElementHit,
  type ElementKind,
  type Hit,
  type GraphDataProblem,
  type InnerRect,
  type LabelPlace,
  type NodeBox,
  type NodeContent,
  type NodeInput,
  type NodePatch,
  type NodeShape,
  type NumberError,
  type Outline,
  type Removal,
  type ResizeHandle,
  type ShapePart,
  type ShapePrimitive,
  type SidePlace,
  type SlotError,
  type TextRole,
  type WorldPoint,
} from "../../wasm/engine.js";
import { ROLES, type EdgeColumns, type NodeColumns } from "./columns";

export type {
  BorderPlace,
  ContainerError,
  ContentElement,
  EdgeField,
  ElementHit,
  ElementKind,
  GraphDataProblem,
  NodeContent,
  NodeField,
  Hit,
  InnerRect,
  LabelPlace,
  NodeBox,
  NodeInput,
  NodePatch,
  NodeShape,
  NumberError,
  Outline,
  Removal,
  ResizeHandle,
  ShapePart,
  ShapePrimitive,
  SidePlace,
  SlotError,
  TextRole,
  WorldPoint,
};

/** The code of a separator's line among the elements a query placed
 *  (REN-node-content-and-outline-hits, *Separator*). */
export const SEPARATOR_KIND: number = KindCode.Separator;

export {
  edgeColumns,
  KIND_NAMES,
  NO_SLOT,
  nodeColumns,
  PIECE_BOUND,
  ROLE_NAMES,
  type ContentColumns,
  type EdgeColumns,
  type EdgeColumnWriter,
  type EndValues,
  type NodeColumns,
  type NodeColumnWriter,
  type RegionColumns,
  type RegionRead,
} from "./columns";

/** The refusal of `translate`'s delta, under the name it had before `NumberError` held it. */
export type TranslateError = NumberError;

/** The mark of plain data `api/snapshot.ts` read once from the host application's value
 *  (ARCH-one-workspace-per-example). It is exported nowhere, so that handing the bridge a value of
 *  the host
 *  application, which may hold a getter or a Proxy, takes a cast a reviewer sees. */
declare const read: unique symbol;

/** The snapshot of a load: what `snapshotOf` hands the bridge, its nodes and its edges as
 *  columns. */
export type GraphSnapshot = { readonly nodes: NodeColumns; readonly edges: EdgeColumns } & {
  readonly [read]: "graph";
};

/** The node of `addNode` read once: what `nodeSnapshotOf` returns, and the node the bridge
 *  takes. */
export type NodeSnapshot = NodeInput & { readonly [read]: "node" };

/** The plain patch of `updateNode`: what `patchOf` returns, and the patch the bridge takes. */
export type PlainPatch = NodePatch & { readonly [read]: "patch" };

/** The edge of `addEdge` read once: what `edgeSnapshotOf` returns, and the edge the bridge
 *  takes. */
export type EdgeSnapshot = EdgeInput & { readonly [read]: "edge" };

/** The plain patch of `updateEdge`: what `edgePatchOf` returns, and the patch the bridge takes. */
export type PlainEdgePatch = EdgePatch & { readonly [read]: "edgePatch" };

/** A rectangle in world coordinates. */
export interface Rect {
  minX: number;
  minY: number;
  maxX: number;
  maxY: number;
}

/** The triangles of the found edges: per vertex its position `x, y`, its distance along its
 *  path, its colour as RGBA bytes, and its dash pattern `dash, gap` (0, 0 for solid); three
 *  vertex indices per triangle. */
export interface EdgeMesh {
  positions: Float32Array;
  distances: Float32Array;
  colors: Uint32Array;
  dashes: Float32Array;
  indices: Uint32Array;
}

/** The detail of a query's edge mesh (REN-virtualized-nested-scene): complete, or coarsened where
 *  an edge was drawn
 *  as its chord, or left out, for the mesh budget or for memory. */
export type Detail = "complete" | "coarsened";

const DETAILS: Record<MeshDetail, Detail> = {
  [MeshDetail.Complete]: "complete",
  [MeshDetail.Coarsened]: "coarsened",
};

/** Where the elements of the content of the nodes a query found lie and what they draw
 *  (REN-node-content-and-outline-hits), at the near and the middle level: per found node, in their
 *  order, the boundaries of its elements in the other columns, one more than there are found nodes;
 *  per element, its node's elements in the order of its rows and theirs, its rectangle
 *  `x, y, width, height` relative to its node's top-left corner, its kind's code, the role whose
 *  font draws its text, body for an action, a badge, and a progress bar, its colour as `0xRRGGBB`,
 *  a badge's pill's and 0 for an element of no colour, and what is drawn of its text, the text or
 *  as much of it as fits followed by an ellipsis, those strings one after another in `texts`, cut
 *  by `textBounds`; and per element the boundaries of the pieces of its bar in `barBounds`, one
 *  more than there are elements, a progress bar's segments and then its track and no piece of
 *  another kind, each piece's rectangle `x, y, width, height` relative to its node in `bars`, and
 *  its colour in `barColors`, a segment's, 0 for the track. A metric's colour is its trend's, its
 *  role body's, and its drawn text its caption's, value's, and trend's text's one after another:
 *  per element the boundaries of its parts in `partBounds`, a metric's three and no part of another
 *  kind, each part's rectangle relative to its node in `parts`, and where its text ends in `texts`
 *  in `partEnds`, each starting where the one before it in its element ends, the first where its
 *  element's text starts; and per element the boundaries of its arrows in `arrowBounds`, a
 *  metric's one where its column holds it, each arrow's triangle as three points `x, y` relative
 *  to its node in `arrows`. An icon's rectangle is its square, and its text in `texts` its
 *  registered name, whole, which the shell draws as the image registered under it. Of each node
 *  it holds the elements drawn at the query's level, at the middle level its texts of role title
 *  alone; at the far level it holds no node. */
export interface Placed {
  bounds: Uint32Array;
  rects: Float32Array;
  kinds: Uint8Array;
  roles: Uint8Array;
  colors: Uint32Array;
  texts: string;
  textBounds: Uint32Array;
  barBounds: Uint32Array;
  bars: Float32Array;
  barColors: Uint32Array;
  partBounds: Uint32Array;
  parts: Float32Array;
  partEnds: Uint32Array;
  arrowBounds: Uint32Array;
  arrows: Float32Array;
  /** Per found node, in their order, the boundaries of its dash segments, one more than there are
   *  found nodes, none for a node whose outline is not dashed; and each segment's two ends
   *  `x0, y0, x1, y1` relative to its node, laid by the engine along its outline within the
   *  query's rectangle (REN-node-shapes-cover-uml, *Outline*). */
  dashBounds: Uint32Array;
  dashes: Float32Array;
  /** The space between a badge's text and its pill's left side and its top, the engine's. */
  badgePadding: { x: number; y: number };
}

/** What a viewport query found: the containers in the order they are drawn and the other node
 *  slots by rank (ARCH-engine-edits-nested-graph), the edge slots it found in
 *  ascending order and the first of each one's vertex indices in the mesh, each found edge label
 *  as its edge's slot and its place in that edge's list of labels, a pair per label in `labels`,
 *  and its point (API-bridge-counts-index-builds), the mesh of the found edges and its detail,
 *  where the found nodes' content lies, and the positions and sizes buffers, all read after the
 *  same call. The label points and the mesh's positions are relative to `origin`, a world point
 *  near the query's rectangle, so that `f32` rounds them by their distance from it
 *  (API-bridge-counts-index-builds); the positions buffer is not. */
export interface Visible {
  positions: Float32Array;
  sizes: Float32Array;
  containers: Uint32Array;
  nodes: Uint32Array;
  /** Where the content of each node found lies, the containers' first, then the other nodes'. */
  content: Placed;
  edges: Uint32Array;
  edgeStarts: Uint32Array;
  labels: Uint32Array;
  labelPoints: Float32Array;
  mesh: EdgeMesh;
  detail: Detail;
  origin: { x: number; y: number };
}

/** What `meshAt` meshed for the moving layer: the slots of the edges at the nodes a drag moves
 *  and of those an edit at the far level added, each once, in ascending order, their mesh
 *  relative to the last query's origin, and its detail (REN-moving-layer-follows-pinned-pixijs).
 *  Fresh views; do not keep them across calls. */
export interface Moving {
  edges: Uint32Array;
  mesh: EdgeMesh;
  detail: Detail;
}

/** The level of detail a query serves (REN-virtualized-nested-scene): near with edge labels, middle
 *  without, far
 *  with edges as plain lines one pixel wide. */
export type Level = "near" | "middle" | "far";

const LEVELS: Record<Level, DetailLevel> = {
  near: DetailLevel.Near,
  middle: DetailLevel.Middle,
  far: DetailLevel.Far,
};

/** The edges the last query found and those the moving layer's mesh holds, of a drag and of
 *  edits, by slot, with the point each leaves its source and enters its target, `x, y` each. */
export interface DrawnEdges {
  slots: Uint32Array;
  ends: Float32Array;
}

/** The metrics of a font the shell draws the texts of a role with, in world units: the advance
 *  of the glyph of each code point of `codes` in `advances`, of every other character
 *  `fallback`, and the height of a line (REN-node-content-and-outline-hits). */
export interface FontMetrics {
  codes: Uint32Array;
  advances: Float64Array;
  fallback: number;
  lineHeight: number;
}

export interface Bridge {
  /** Replaces the graph; node slot `i` is the batch's node `i`, edge slot `i` its edge `i`.
   *  Throws a `GraphDataProblem`. */
  loadGraph(batch: GraphSnapshot): number;
  /** Checks `node` as a load checks a node and adds it into the container in the slot
   *  `container`, which `api` resolved, at its position relative to it, or onto the canvas for
   *  none, drawn and hit above every other node of its kind, and returns the slot the engine chose
   *  for it (ARCH-engine-edits-nested-graph). A border node rides the node in the slot `attached`
   *  and a companion the leader in the slot `rides`, `NO_SLOT` for one the graph does not hold
   *  (ARCH-border-nodes-and-companions). Throws a `GraphDataProblem`, the graph as it was. */
  addNode(node: NodeSnapshot, container?: number, attached?: number, rides?: number): number;
  /** Where the border node in `slot` sits: the slot of the node it rides, its side, its offset
   *  as the engine keeps it, and the slots of its companions; none for a slot that holds no
   *  border node (ARCH-border-nodes-and-companions). */
  borderOf(slot: number): BorderPlace | undefined;
  /** Slides the border node in `slot` to the point of its node's outline nearest the world point
   *  `(x, y)`, onto the side of the box nearest it, takes each companion to that side at its
   *  difference of offsets in `gaps`, in the order `borderOf` lists them, and returns its side,
   *  its offset, and the companions whose place changed (ARCH-border-nodes-and-companions,
   *  *Drag*, *Leader moves*). A companion past the end of `gaps` keeps the difference it has.
   *  Throws a `SlotError` where `slot` holds no border node, and a `NumberError`
   *  `nonFinitePoint` for a point or a difference that is not finite, before anything moves. */
  slide(slot: number, x: number, y: number, gaps?: Float64Array): SidePlace;
  /** The height, in world units, the content of `node` lays out to at its width, checked as
   *  `addNode` checks a node and added to nothing; `api` names it `""` and puts it at the origin
   *  (REN-node-content-and-outline-hits). Throws a `GraphDataProblem`. */
  heightOf(node: NodeSnapshot): number;
  /** Checks `edge` as a load checks an edge, refuses one from a node to itself unless `loops`
   *  allows loops (API-edges-dock-nodes-or-edges), and adds it between the node slots `source` and
   *  `target`, which `api` resolved; returns the slot the engine chose for it
   *  (ARCH-engine-edits-nested-graph). Throws a `GraphDataProblem`, and a `SlotError` where a
   *  slot of an end holds no node, the graph as it
   *  was. */
  addEdge(edge: EdgeSnapshot, source: number, target: number, loops: boolean): number;
  /** Checks the patch of the edge `id` in `slot` as a load checks those fields and gives the edge
   *  its new style and label placement. Throws a `GraphDataProblem`, and a `SlotError` where
   *  `slot` holds no edge, the graph as it was. */
  updateEdge(slot: number, id: string, patch: PlainEdgePatch): void;
  /** Checks the patch of the node `id` in `slot` as a load checks a node's content and gives the
   *  node its new content and the height it lays out to (REN-node-content-and-outline-hits); a
   *  patch of regions divides it anew, `kept` naming per region of the patch, depth first, the slot
   *  of the region of its identifier the node has, or `NO_SLOT`, and returns what went with the
   *  regions it had, those regions among it (ARCH-regions-are-container-slots). Throws a
   *  `GraphDataProblem`, and a `SlotError` where `slot` holds no node, the graph as it was. */
  updateNode(slot: number, id: string, patch: PlainPatch, kept: Uint32Array): Removal;
  /** The regions of the node or region in `slot`, at every depth, each followed by its own, in
   *  the order of each division (ARCH-regions-are-container-slots). */
  regionsOf(slot: number): Uint32Array;
  /** The slot of the container or region the node in `slot` lies in, none on the canvas or for a
   *  slot that holds no node: where the engine chose it, as a division moves what a node held
   *  into its regions (ARCH-regions-are-container-slots). */
  containerOf(slot: number): number | undefined;
  /** The size of the region in `slot` along the direction of its division, as the engine holds it
   *  apart from its extent, which the last region of a division stretches to the rest; none for a
   *  slot that holds no region (ARCH-regions-are-container-slots). */
  regionSize(slot: number): number | undefined;
  /** Moves the line after the region in `slot` to the world coordinate `to` along its division,
   *  as far as the regions beside it allow, and returns where it now stands
   *  (ARCH-regions-are-container-slots, *Lines*): only toward `to`, never back past where it
   *  stands. Throws a `LineRefusal` where `slot` holds no node or no region with a region after
   *  it, the shell's mistakes. */
  moveLine(slot: number, to: number): number;
  /** `name` as the band of a region `length` world units long draws it: whole, or cut and
   *  followed by an ellipsis (ARCH-regions-are-container-slots, *Name band*). */
  bandName(name: string, length: number): string;
  /** The thickness of the band of a named region, the engine's. */
  bandThickness(): number;
  /** Hands over the metrics of the font the texts of `role` are drawn with, for every layout
   *  from then on (REN-node-content-and-outline-hits). Throws a `NumberError` `invalidFont` for
   *  metrics the engine cannot take, and one `fontBeyondWorld`, naming the slot and the axis, for a
   *  font that would lay a node or a region of the graph out past the world's limit
   *  (ARCH-one-workspace-per-example, *World*); a refused font changes nothing. `createComb` hands
   *  each font over before any graph exists, which no font can push past the limit. */
  setFont(role: TextRole, font: FontMetrics): void;
  /** The most UTF-16 code units of a text of content or a label text the bridge accepts. */
  textLimit(): number;
  /** The most edge labels of one edge the bridge accepts (API-edges-dock-nodes-or-edges). */
  labelLimit(): number;
  /** The most rows of a node's content the bridge accepts. */
  rowLimit(): number;
  /** The most columns of a row the bridge accepts. */
  columnLimit(): number;
  /** The most segments of a progress bar the bridge accepts. */
  segmentLimit(): number;
  /** The most UTF-16 code units of an identifier the bridge accepts. */
  idLimit(): number;
  /** The most UTF-16 code units of all identifiers of one load the bridge accepts. */
  idBudget(): number;
  /** Checks how many UTF-16 code units the identifiers of one load hold. Throws a
   *  `GraphDataProblem`. */
  checkIdBudget(units: number): void;
  /** The most UTF-16 code units of the texts of content of one load the bridge accepts. */
  contentBudget(): number;
  /** Checks how many UTF-16 code units the texts of content of one load hold, the node `node`
   *  the one whose text passed the budget. Throws a `GraphDataProblem`. */
  checkContentBudget(units: number, node: string): void;
  /** Checks how many nodes and edges a graph holds, before any is copied. Throws a
   *  `GraphDataProblem`. */
  checkGraphSize(nodes: number, edges: number): void;
  /** Removes the nodes in `slots`, everything they hold at every depth, and every edge at any of
   *  them, and returns the slots of what it removed as `removalOf` names them
   *  (ARCH-engine-edits-nested-graph). Throws a `SlotError`, a mistake of the shell's, never one
   *  of graph data, the graph as it was. */
  removeNodes(slots: Uint32Array): Removal;
  /** What a removal of the nodes in `slots` would take along, named before anything is removed:
   *  the nodes, each followed by what it holds, depth first, each once, and the edges at any of
   *  them and every edge that ends on one of those in ascending order
   *  (ARCH-engine-edits-nested-graph, API-edges-dock-nodes-or-edges). Throws a `SlotError`. */
  removalOf(slots: Uint32Array): Removal;
  /** Records the half width and half height of the pill of the label at `label` of the list of
   *  labels of the edge in `slot`, in world units, as the labels layer draws it; a label not
   *  measured is not hit (REN-node-content-and-outline-hits). Throws a `SlotError`. */
  setLabelSize(slot: number, label: number, halfWidth: number, halfHeight: number): void;
  /** The world point of the label at `label` of the edge in `slot`, or none where it holds no edge
   *  with a label there. */
  labelPoint(slot: number, label: number): WorldPoint | undefined;
  /** Places the label at `label` of the edge in `slot` at the world point `(x, y)`: at the path
   *  parameter nearest it and its distance along the normal there, which it returns (G-6); the
   *  edge's other labels stay. Throws a `SlotError`, and a `NumberError` `nonFinitePoint` for a
   *  point that is not finite, before anything moves (API-shell-mistake-refused-as-shells). */
  moveLabel(slot: number, label: number, x: number, y: number): LabelPlace;
  /** The slots of the edges at the nodes in `slots`, in ascending order, as a removal of them
   *  would take along, named before anything is removed (ARCH-engine-edits-nested-graph). Throws
   *  a `SlotError`. */
  edgesAt(slots: Uint32Array): Uint32Array;
  /** The slots of the edges in `slots`, in the order first named, and of every other edge that
   *  ends on one of them, in ascending order, as a removal of them would take along, named
   *  before anything is removed (API-edges-dock-nodes-or-edges, *Ends*). Throws a `SlotError`. */
  edgeRemovalOf(slots: Uint32Array): Uint32Array;
  /** Removes the edges in `slots` and every edge that ends on one of them, and returns the slots
   *  of all of them as `edgeRemovalOf` names them. Throws a `SlotError`, the
   *  graph as it was. */
  removeEdges(slots: Uint32Array): Uint32Array;
  /** Moves the nodes in `slots`, their edges with them. Throws a `SlotError` for a slot that
   *  holds no node and a `NumberError` `nonFiniteDelta` for a delta that is not finite, mistakes
   *  of the shell's, never of graph data (API-shell-mistake-refused-as-shells). */
  translate(slots: Uint32Array, dx: number, dy: number): void;
  /** Puts the node in `slot` at the world position `(x, y)`, everything it holds with it, as
   *  `translate` moves them: a drag taken back puts the node exactly where it lay at the press
   *  (API-edits-report-companion-moves). Throws a `SlotError`, and a `NumberError`
   *  `nonFinitePoint` for a point that is not finite, before anything moves
   *  (API-shell-mistake-refused-as-shells). */
  place(slot: number, x: number, y: number): void;
  /** The slot of the container a drop of the node in `dragged` at the world point `(x, y)` lands
   *  in: of the containers whose outline holds the point, neither the node nor one it holds at
   *  any depth, the topmost; none for the canvas (API-edits-report-companion-moves). Throws a
   *  `SlotError`, and a `NumberError` `nonFinitePoint` for a point that is not finite. */
  containerAt(x: number, y: number, dragged: number): number | undefined;
  /** Puts the node in `slot` into the container in the slot `container`, or onto the canvas for
   *  none, at the world position it has, and gives it the next rank, so that it is drawn and hit
   *  above every other node of its kind (ARCH-engine-edits-nested-graph). Throws a `SlotError`,
   *  and a `ContainerError` for a container that holds no container or that is the node or one it
   *  holds, mistakes of the shell's, the graph as it was. */
  moveInto(slot: number, container?: number): void;
  /** A fresh view on the positions buffer, `x, y` per slot. Do not keep it across calls. */
  positions(): Float32Array;
  /** The content of the node in `slot`, built when asked, since the shell keeps none
   *  (REN-node-content-and-outline-hits).
   *  Throws a `SlotError` where `slot` holds no node. */
  content(slot: number): NodeContent;
  /** The inner rectangle of the node in `slot` that its content is laid out in, relative to its
   *  top-left corner, a frame's tab (REN-node-shapes-cover-uml): for inspection. Throws a
   *  `SlotError` where `slot` holds no node. */
  innerOf(slot: number): InnerRect;
  /** The parts the shell draws of the node shape of the node in `slot`, at the size the engine
   *  holds, relative to its top-left corner (API-bridge-counts-index-builds): for each view
   *  drawn anew, asked once no view of the engine's buffers is read any more in the frame. Throws
   *  a `SlotError` where `slot` holds no node. */
  shapeOf(slot: number): ShapePart[];
  /** Fresh views on the positions buffer and on the sizes buffer, `width, height` per slot, the
   *  height each node's content lays out to (REN-node-content-and-outline-hits), both read after
   *  the same call. Do not
   *  keep them across calls. */
  nodeBuffers(): { positions: Float32Array; sizes: Float32Array };
  /** The nodes and edges that meet `rect` and the mesh of the edges for `level`, where a screen
   *  pixel is `pixel` world units, within the engine's mesh budget, and the mesh's detail; at the
   *  near and the middle level where the found nodes' content lies; at the near level also the
   *  edge labels whose point lies within `labelReach` of it. Fresh views; do
   *  not keep them across calls. Throws a `NumberError` `invalidPixel` for a pixel that is not a
   *  finite number above zero (API-shell-mistake-refused-as-shells). */
  query(rect: Rect, level: Level, pixel: number, labelReach: number): Visible;
  /** The edges at the node slots `slots` and of the edge slots `also`, found by the last query or
   *  not, each once, and their mesh, stroked as `query` strokes the edges it finds in `rect` at
   *  `level` where a screen pixel is `pixel` world units, relative to the last query's origin:
   *  what a drag redraws of the nodes it moves and an edit at the far level of what it added,
   *  each frame (REN-moving-layer-follows-pinned-pixijs). Fresh views; do not keep them across
   *  calls.
   *  Throws a `SlotError` where a slot of `slots` holds no node or of `also` no edge, and a
   *  `NumberError`
   *  `invalidPixel` as `query` does. */
  meshAt(slots: Uint32Array, also: Uint32Array, rect: Rect, level: Level, pixel: number): Moving;
  /** The edges the last query found and those the last `meshAt` meshed, each once, with their
   *  ends as they lie now, which after a move and before the next query are already moved: for
   *  inspection, not for drawing (REN-moving-layer-follows-pinned-pixijs). Fresh views; do not keep
   *  them across calls. */
  drawnEdges(): DrawnEdges;
  /** Resizes the node in `slot`, whose box was `from` at the press, by a
   *  drag of `handle` by `(dx, dy)` world units, never smaller than 8 a side, than its content, or
   *  than the boxes of the nodes that lie directly in it; what it holds keeps its world position
   *  (API-edits-report-companion-moves). Throws a `SlotError`, and a `NumberError`
   *  `nonFinitePoint` for a box or a drag that is not finite, before anything changes. */
  resizeNode(slot: number, handle: ResizeHandle, from: NodeBox, dx: number, dy: number): void;
  /** The height the node in `slot` is given, by its data, a patch, or a resize, none where it is
   *  given none or the slot holds no node (API-bridge-counts-index-builds). */
  givenHeight(slot: number): number | undefined;
  /** Gives the node in `slot` the height `given`, or none, its box as it is: a resize released on
   *  the box it began at gives back what `givenHeight` read at the press
   *  (API-bridge-counts-index-builds). Throws a `SlotError`, and a `NumberError` `invalidHeight`
   *  for a height that is not a finite number above 0 and at most the world's limit, before
   *  anything changes. */
  giveHeight(slot: number, given: number | undefined): void;
  /** How often the engine built its spatial index since the graph was made, the load's build
   *  included, wrapping at 2^32: the benchmark counts the rebuilds of a gesture's edits by it
   *  (ARCH-engine-edits-nested-graph). */
  indexBuilds(): number;
  /** What a press at the world point `(x, y)` hits where a screen pixel is `pixel` world units,
   *  at `level`: at the near and the middle level a resize handle of the node in `selected`, the
   *  selected node, where it is resizable, within 6 screen pixels; else where `connectors` asks
   *  for them, at the near and middle level, a connector
   *  within 8 screen pixels, of the node drawn on top; else the node drawn on top there, else the
   *  edge drawn on top within 4 screen pixels of its path as the stroke flattens it, else nothing
   *  (REN-node-content-and-outline-hits). Throws a `NumberError`, `invalidPixel` for a pixel that
   *  is not a finite number
   *  above zero and `nonFinitePoint` for a point that is not finite
   *  (API-shell-mistake-refused-as-shells). */
  hit(
    x: number,
    y: number,
    pixel: number,
    level: Level,
    connectors: boolean,
    selected?: number,
  ): Hit;
}

/** Whether the bridge runs in test mode: under `bun test`, and in Vite's `test` mode, which the
 *  browser tests serve the example in. Code that imports this source, not the built bundle, under
 *  a tool in mode `test` turns it on; a built bundle settles the mode when it is built, and a
 *  production build replaces it by `production`, so the bundle carries none of it. */
export const TEST_MODE = import.meta.env.MODE === "test" || import.meta.env.NODE_ENV === "test";

/** The mark of each seam of test mode in a bundle that carries it: of `detaching`, a word of its
 *  error's message; of the trap, the name of the engine's export that arms it, which `wrap` looks
 *  up. scripts/check-bundle.sh reads both here, fails a shipped bundle that carries either, and
 *  fails unless it finds both in the library built in test mode and the trap's in the engine. */
const DETACHING_MARK = "comb-test-mode:detaching";
const TRAP_EXPORT = "comb_test_mode_trap";

/** Each call of `bridge` passed through `around`, with its name. */
function each(
  bridge: Bridge,
  around: <A extends unknown[], R>(call: (...args: A) => R, name: string) => (...args: A) => R,
): Bridge {
  const calls = Object.entries(bridge).map(([name, call]) => [name, around(call, name)]);
  return Object.fromEntries(calls) as Bridge;
}

/** How often each call of the bridge was made on the page, by its name, in test mode. */
const callCounts = new Map<string, number>();

/** Test mode only: how often the bridge's call `name` was made on the page, by every Comb on it,
 *  so that a test sees whether something crossed into the engine, such as a load refused before
 *  its columns are handed over (ARCH-one-workspace-per-example). Throws outside test mode. */
export function bridgeCalls(name: keyof Bridge): number {
  if (!TEST_MODE) throw new Error("comb: the bridge counts its calls in test mode only");
  return callCounts.get(name) ?? 0;
}

/** `bridge` with the engine's memory grown by a page before each of its calls, so that a view
 *  kept across a call is detached and reads empty in tests, not only when memory happens to grow
 *  (API-bridge-counts-index-builds), and each call counted by its name. The message of its
 *  error carries
 *  `DETACHING_MARK`. */
function detaching(bridge: Bridge, memory: WebAssembly.Memory): Bridge {
  return each(bridge, (call, name) => (...args) => {
    callCounts.set(name, (callCounts.get(name) ?? 0) + 1);
    try {
      memory.grow(1);
    } catch (cause) {
      throw new Error(`${DETACHING_MARK}: the engine's memory cannot grow further`, { cause });
    }
    return call(...args);
  });
}

/** The engine trapped, in a call of this Comb or of another on the page, and is lost for the
 *  page (API-trapped-engine-is-lost): Comb refuses every later call that needs it, and only loading
 *  the page anew
 *  brings it back. `cause` is the trap. */
export class EngineLostError extends Error {
  constructor(options?: ErrorOptions) {
    super("comb: the engine trapped and is lost for the page; load the page anew", options);
    this.name = "EngineLostError";
  }
}

/** The trap that lost the engine, once it is lost. The engine is instantiated once per page, so
 *  one trap loses it for every Comb on the page. */
let trapped: { cause: unknown } | undefined;
const lostListeners = new Set<(error: EngineLostError) => void>();

/** Whether `error`, thrown from a call of the engine, is a trap: WebAssembly's own, or the glue's
 *  refusal of an object a trapped call left borrowed, which only a trap no guard saw leaves. Errors
 *  the bridge returns as values are plain objects, never traps
 *  (API-bridge-counts-index-builds). */
function isTrap(error: unknown): boolean {
  return (
    error instanceof WebAssembly.RuntimeError ||
    (error instanceof Error && error.message.startsWith("recursive use of an object detected"))
  );
}

/** Throws an `EngineLostError` once the engine is lost. */
export function refuseIfLost(): void {
  if (trapped) throw new EngineLostError(trapped);
}

/** Marks the engine lost by the trap `cause`, tells the listeners once, and returns the error. */
function lose(cause: unknown): EngineLostError {
  if (!trapped) {
    trapped = { cause };
    // The glue frees a collected `Engine` through the instance, which is no longer safe to call.
    kept.push(...engines.flatMap((engine) => engine.deref() ?? []));
    const error = new EngineLostError(trapped);
    const listeners = [...lostListeners];
    lostListeners.clear();
    listeners.forEach((listener) => tell(listener, error));
  }
  return new EngineLostError(trapped);
}

/** Calls `listener` with `error`; what it throws is reported on its own, so that every listener
 *  is told and the call that trapped still throws the `EngineLostError`. */
function tell(listener: (error: EngineLostError) => void, error: EngineLostError): void {
  try {
    listener(error);
  } catch (thrown) {
    queueMicrotask(() => {
      throw thrown;
    });
  }
}

/** Every `Engine` the bridges created, held weakly until the engine is lost, and from then on
 *  strongly, so that none is freed through the trapped instance. */
const engines: WeakRef<Engine>[] = [];
const kept: Engine[] = [];

/** A new `Engine`, refused once the engine is lost, and marking it lost on a trap. */
function newEngine(): Engine {
  refuseIfLost();
  try {
    const engine = new Engine();
    engines.push(new WeakRef(engine));
    return engine;
  } catch (error) {
    throw isTrap(error) ? lose(error) : error;
  }
}

/** Calls `listener` once, with the `EngineLostError`, when the engine is lost, or at once where it
 *  is lost already; returns the function that removes it. */
export function onEngineLost(listener: (error: EngineLostError) => void): () => void {
  if (trapped) {
    tell(listener, new EngineLostError(trapped));
    return () => {};
  }
  // A registration of its own, so that one listener registered twice is told twice.
  const registration = (error: EngineLostError) => listener(error);
  lostListeners.add(registration);
  return () => lostListeners.delete(registration);
}

/** `bridge` refusing every call once the engine is lost, and marking it lost on a trap. */
function guarded(bridge: Bridge): Bridge {
  return each(bridge, (call) => (...args) => {
    refuseIfLost();
    try {
      return call(...args);
    } catch (error) {
      throw isTrap(error) ? lose(error) : error;
    }
  });
}

/** The engine's export that arms its trap, in test mode, where the engine carries it. */
let trapExport: (() => void) | undefined;

/** Test mode only: the next call of an `Engine` on the page traps (API-trapped-engine-is-lost). The
 *  engine the
 *  tests run is built with the feature `test-mode` of the bridge crate, which exports the trap;
 *  the production engine carries none of it. */
export function trapNextCall(): void {
  if (!TEST_MODE) throw new Error("comb: the engine traps on demand in test mode only");
  if (!trapExport) {
    throw new Error("comb: the engine carries no trap in test mode; run `bun run build:engine`");
  }
  trapExport();
}

function wrap(exports: InitOutput): Bridge {
  const { memory } = exports;
  if (TEST_MODE) {
    const trap = (exports as unknown as Record<string, unknown>)[TRAP_EXPORT];
    trapExport = typeof trap === "function" ? (trap as () => void) : undefined;
  }
  const bridge = engineBridge(memory);
  return guarded(TEST_MODE ? detaching(bridge, memory) : bridge);
}

/** The columns of a load's nodes, as `loadGraph` takes them before the first value refused. */
function nodeValues(nodes: NodeColumns) {
  const { ids, idBounds, x, y, width, hasHeight, height, shape, outline } = nodes;
  const { hasContainer, container, isContainer, resizable, divide, regions: r } = nodes;
  const c = nodes.content;
  return [
    ids,
    idBounds,
    x,
    y,
    width,
    hasHeight,
    height,
    shape,
    outline,
    nodes.outlineDash,
    nodes.outlineGap,
    hasContainer,
    container,
    isContainer,
    resizable,
    divide,
    r.ids,
    r.idBounds,
    r.of,
    r.size,
    r.divide,
    r.hasDash,
    r.dash,
    r.gap,
    r.named,
    r.names,
    r.nameBounds,
    nodes.hasAttached,
    nodes.attached,
    nodes.side,
    nodes.offset,
    nodes.given,
    nodes.attachedMissing,
    nodes.hasRides,
    nodes.rides,
    c.rowBounds,
    c.elementBounds,
    c.separators,
    c.kinds,
    c.weights,
    c.roles,
    c.directions,
    c.colors,
    c.segmentBounds,
    c.fractions,
    c.segmentColors,
    c.texts,
    c.textBounds,
    c.textValid,
    c.names,
    c.nameBounds,
    c.nameValid,
  ] as const;
}

/** Hands `engine` the load of `snapshot`, a parameter per column. */
function load(engine: Engine, { nodes, edges }: GraphSnapshot): number {
  const { refused } = nodes;
  const columns = nodeValues(nodes);
  const e = edges;
  const edgeColumnValues = [
    e.ids,
    e.idBounds,
    e.sources,
    e.sourceBounds,
    e.sourceOnEdge,
    e.sourceT,
    e.targets,
    e.targetBounds,
    e.targetOnEdge,
    e.targetT,
    e.labelBounds,
    e.labelIds,
    e.labelIdBounds,
    e.labelTexts,
    e.labelTextBounds,
    e.labelTextsValid,
    e.labelT,
    e.labelOffset,
    e.hasBackground,
    e.background,
    e.color,
    e.hasDash,
    e.dash,
    e.gap,
    e.arrow,
    e.lightning,
    e.sourceSide,
    e.targetSide,
  ] as const;
  return engine.loadGraph(
    ...columns,
    refused?.index,
    refused?.field,
    refused?.row,
    refused?.column,
    ...edgeColumnValues,
    e.refused?.index,
    e.refused?.field,
    e.refused?.label,
  );
}

/** The results of a query of `engine` for `rect` at `level`, as `Bridge.query` returns them, read
 *  through fresh views on `memory`. */
function queried(
  engine: Engine,
  memory: WebAssembly.Memory,
  rect: Rect,
  level: Level,
  pixel: number,
  labelReach: number,
): Visible {
  const views = viewsOn(memory);
  const { u32, f32, u8 } = views;
  const detail = DETAILS[engine.query(rect, LEVELS[level], pixel, labelReach)];
  // Read before the views: each is a call into the engine.
  const origin = { x: engine.originX(), y: engine.originY() };
  const badgePadding = { x: badgePaddingX(), y: badgePaddingY() };
  // The texts only where the query placed any, which it does at the near and middle level.
  const texts = engine.contentTextBoundsLen() > 1 ? engine.contentTexts() : "";
  return {
    positions: f32(engine.positionsPtr(), engine.positionsLen()),
    sizes: f32(engine.sizesPtr(), engine.sizesLen()),
    containers: u32(engine.visibleContainersPtr(), engine.visibleContainersLen()),
    nodes: u32(engine.visibleNodesPtr(), engine.visibleNodesLen()),
    content: {
      bounds: u32(engine.contentBoundsPtr(), engine.contentBoundsLen()),
      rects: f32(engine.contentRectsPtr(), engine.contentRectsLen()),
      kinds: u8(engine.contentKindsPtr(), engine.contentKindsLen()),
      roles: u8(engine.contentRolesPtr(), engine.contentRolesLen()),
      colors: u32(engine.contentColorsPtr(), engine.contentColorsLen()),
      texts,
      textBounds: u32(engine.contentTextBoundsPtr(), engine.contentTextBoundsLen()),
      barBounds: u32(engine.contentBarBoundsPtr(), engine.contentBarBoundsLen()),
      bars: f32(engine.contentBarsPtr(), engine.contentBarsLen()),
      barColors: u32(engine.contentBarColorsPtr(), engine.contentBarColorsLen()),
      partBounds: u32(engine.contentPartBoundsPtr(), engine.contentPartBoundsLen()),
      parts: f32(engine.contentPartsPtr(), engine.contentPartsLen()),
      partEnds: u32(engine.contentPartEndsPtr(), engine.contentPartEndsLen()),
      arrowBounds: u32(engine.contentArrowBoundsPtr(), engine.contentArrowBoundsLen()),
      arrows: f32(engine.contentArrowsPtr(), engine.contentArrowsLen()),
      dashBounds: u32(engine.dashBoundsPtr(), engine.dashBoundsLen()),
      dashes: f32(engine.dashesPtr(), engine.dashesLen()),
      badgePadding,
    },
    edges: u32(engine.visibleEdgesPtr(), engine.visibleEdgesLen()),
    edgeStarts: u32(engine.meshEdgeStartsPtr(), engine.meshEdgeStartsLen()),
    labels: u32(engine.visibleLabelsPtr(), engine.visibleLabelsLen()),
    labelPoints: f32(engine.labelPointsPtr(), engine.labelPointsLen()),
    mesh: meshOf(engine, views, MeshOf.Query),
    detail,
    origin,
  };
}

/** Fresh views on `memory`, one per read, since growing memory detaches older ones
 *  (API-bridge-counts-index-builds). */
function viewsOn(memory: WebAssembly.Memory) {
  return {
    u32: (ptr: number, len: number) => new Uint32Array(memory.buffer, ptr, len),
    f32: (ptr: number, len: number) => new Float32Array(memory.buffer, ptr, len),
    u8: (ptr: number, len: number) => new Uint8Array(memory.buffer, ptr, len),
  };
}

/** The buffers of the edge mesh `of` of `engine` through `views`: the last query's, or the
 *  moving layer's of a drag and of edits, which `meshAt` wrote
 *  (REN-moving-layer-follows-pinned-pixijs).
 */
function meshOf(engine: Engine, views: ReturnType<typeof viewsOn>, of: MeshOf): EdgeMesh {
  const { u32, f32 } = views;
  const at = (buffer: MeshBuffer) =>
    [engine.meshPtr(of, buffer), engine.meshLen(of, buffer)] as const;
  return {
    positions: f32(...at(MeshBuffer.Positions)),
    distances: f32(...at(MeshBuffer.Distances)),
    colors: u32(...at(MeshBuffer.Colors)),
    dashes: f32(...at(MeshBuffer.Dashes)),
    indices: u32(...at(MeshBuffer.Indices)),
  };
}

/** Fresh views on the positions buffer and on the sizes buffer of `engine`, by `f32`. */
function nodeBuffersOf(engine: Engine, f32: (ptr: number, len: number) => Float32Array) {
  return {
    positions: f32(engine.positionsPtr(), engine.positionsLen()),
    sizes: f32(engine.sizesPtr(), engine.sizesLen()),
  };
}

/** The calls of the bridge that divide nodes into regions and drag their lines
 *  (ARCH-regions-are-container-slots). */
function regionCalls(engine: Engine) {
  return {
    updateNode: (slot: number, id: string, patch: PlainPatch, regions: Uint32Array) =>
      engine.updateNode(slot, id, patch, regions),
    regionsOf: (slot: number) => engine.regionsOf(slot),
    containerOf: (slot: number) => engine.containerOf(slot),
    regionSize: (slot: number) => engine.regionSize(slot),
    moveLine: (slot: number, to: number) => engine.moveLine(slot, to),
    bandName: (name: string, length: number) => engine.bandName(name, length),
    bandThickness,
  };
}

/** The removals, and what each would take along, named before anything is removed
 *  (ARCH-engine-edits-nested-graph, API-edges-dock-nodes-or-edges). */
function removalCalls(
  engine: Engine,
): Pick<Bridge, "removeNodes" | "removalOf" | "edgeRemovalOf" | "removeEdges"> {
  return {
    removeNodes: (slots) => engine.removeNodes(slots),
    removalOf: (slots) => engine.removalOf(slots),
    edgeRemovalOf: (slots) => engine.edgeRemovalOf(slots),
    removeEdges: (slots) => engine.removeEdges(slots),
  };
}

/** The differences of no companion, which a slide of a border node without a press keeps. */
const NO_GAPS = new Float64Array(0);

/** The calls of border nodes (ARCH-border-nodes-and-companions), each side by its name. */
function borderCalls(engine: Engine): Pick<Bridge, "borderOf" | "slide"> {
  return {
    borderOf: (slot) => engine.borderOf(slot),
    slide: (slot, x, y, gaps = NO_GAPS) => engine.slide(slot, x, y, gaps),
  };
}

/** The calls that build a node's content, its inner rectangle, and its node shape's parts when
 *  asked (REN-node-content-and-outline-hits, REN-node-shapes-cover-uml,
 *  API-bridge-counts-index-builds). */
function contentCalls(engine: Engine): Pick<Bridge, "content" | "innerOf" | "shapeOf"> {
  return {
    content: (slot) => engine.content(slot),
    shapeOf: (slot) => engine.shapeOf(slot),
    innerOf: (slot) => engine.innerOf(slot),
  };
}

function engineBridge(memory: WebAssembly.Memory): Bridge {
  const engine = newEngine();
  const { u32, f32 } = viewsOn(memory);
  return {
    loadGraph: (snapshot) => load(engine, snapshot),
    addNode: (node, container, attached, rides) => engine.addNode(node, container, attached, rides),
    ...borderCalls(engine),
    heightOf: (node) => engine.heightOf(node),
    ...regionCalls(engine),
    ...contentCalls(engine),
    setFont: (role, { codes, advances, fallback, lineHeight }) =>
      engine.setFont(ROLES[role], codes, advances, fallback, lineHeight),
    addEdge: (edge, source, target, loops) => engine.addEdge(edge, source, target, loops),
    updateEdge: (slot, id, patch) => engine.updateEdge(slot, id, patch),
    textLimit,
    labelLimit,
    rowLimit,
    segmentLimit,
    columnLimit,
    idLimit,
    idBudget,
    checkIdBudget,
    contentBudget,
    checkContentBudget,
    checkGraphSize,
    ...removalCalls(engine),
    edgesAt: (slots) => engine.edgesAt(slots),
    setLabelSize: (slot, label, x, y) => engine.setLabelSize(slot, label, x, y),
    labelPoint: (slot, label) => engine.labelPoint(slot, label),
    moveLabel: (slot, label, x, y) => engine.moveLabel(slot, label, x, y),
    translate: (slots, dx, dy) => engine.translate(slots, dx, dy),
    place: (slot, x, y) => engine.place(slot, x, y),
    containerAt: (x, y, dragged) => engine.containerAt(x, y, dragged),
    moveInto: (slot, container) => engine.moveInto(slot, container),
    positions: () => f32(engine.positionsPtr(), engine.positionsLen()),
    nodeBuffers: () => nodeBuffersOf(engine, f32),
    resizeNode: (slot, handle, from, dx, dy) => engine.resizeNode(slot, handle, from, dx, dy),
    givenHeight: (slot) => engine.givenHeight(slot),
    giveHeight: (slot, given) => engine.giveHeight(slot, given),
    indexBuilds: () => engine.indexBuilds(),
    hit: (x, y, pixel, level, connectors, selected) =>
      engine.hit(x, y, pixel, LEVELS[level], connectors, selected),
    drawnEdges() {
      engine.drawnEdges();
      return {
        slots: u32(engine.drawnEdgesPtr(), engine.drawnEdgesLen()),
        ends: f32(engine.edgeEndsPtr(), engine.edgeEndsLen()),
      };
    },
    query: (rect, level, pixel, labelReach) =>
      queried(engine, memory, rect, level, pixel, labelReach),
    meshAt: (slots, also, rect, level, pixel) =>
      moving(engine, memory, slots, also, rect, level, pixel),
  };
}

/** The edges at the node slots `slots` and of the edge slots `also`, and their mesh, as `meshAt`
 *  of `engine` writes them, read through fresh views on `memory`
 *  (REN-moving-layer-follows-pinned-pixijs). */
function moving(
  engine: Engine,
  memory: WebAssembly.Memory,
  slots: Uint32Array,
  also: Uint32Array,
  rect: Rect,
  level: Level,
  pixel: number,
): Moving {
  const views = viewsOn(memory);
  const detail = DETAILS[engine.meshAt(slots, also, rect, LEVELS[level], pixel)];
  return {
    edges: views.u32(engine.movingEdgesPtr(), engine.movingEdgesLen()),
    mesh: meshOf(engine, views, MeshOf.Moving),
    detail,
  };
}

/** The top-left corner of the node in `slot`, read from the engine's buffer of positions,
 *  `bridge.positions()`. The render layer reads the buffer by index itself, as it draws every
 *  node of a frame, and makes no object per node. */
export function positionAt(positions: Float32Array, slot: number): { x: number; y: number } {
  return { x: positions[slot * 2]!, y: positions[slot * 2 + 1]! };
}

/** The box of the node or region in `slot` as the engine keeps it now: its top-left corner in the
 *  world and its size, read from `bridge.nodeBuffers()` into a new object. */
export function boxAt(bridge: Pick<Bridge, "nodeBuffers">, slot: number): NodeBox {
  const { positions, sizes } = bridge.nodeBuffers();
  const at = slot * 2;
  return { x: positions[at]!, y: positions[at + 1]!, width: sizes[at]!, height: sizes[at + 1]! };
}

/** Loads the engine from what the host application handed over: a `Response`, which is compiled
 *  while it streams, a compiled module, or the bytes (API-host-hands-comb-engine). Never a string,
 *  `URL`, or `Request`, which the initialiser would fetch itself; the API refuses those before it
 *  gets here,
 *  and the type here keeps them out. */
export async function createBridge(
  engine: Response | WebAssembly.Module | BufferSource,
): Promise<Bridge> {
  refuseIfLost();
  return wrap(await init({ module_or_path: engine }));
}

/** Loads the engine from its bytes, for tests outside a browser. */
export function createBridgeSync(module: BufferSource): Bridge {
  refuseIfLost();
  return wrap(initSync({ module }));
}
