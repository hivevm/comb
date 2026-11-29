// The UML example host application (G-12): Comb on the canvas; in the HTML sidebar the choice of
// diagram, the palette, the form of the selection, and the legend of the kinds of relationship.
// It imports Comb by its entries alone and nothing of the other example
// (ARCH-one-workspace-per-example).
import { createComb, type Comb, type GraphData, type Proposal } from "comb";
import engineUrl from "comb/engine.wasm?url";
import { inspect, screenPoint, type SceneSnapshot } from "comb/testing";
import { ACTIVITY_DIAGRAM } from "./activity-diagram";
import { NOTATION_DIAGRAM } from "./notation-diagram";
import { CLASS_DIAGRAM } from "./class-diagram";
import { PACKAGE_DIAGRAM } from "./package-diagram";
import { STATE_DIAGRAM } from "./state-diagram";
import { Diagram } from "./diagram";
import { element } from "./element";
import { fillLegend } from "./legend";
import type { RelationshipKind } from "./relationships";
import {
  PARTITION,
  type DiagramData,
  type DiagramDescriptor,
  type NodeKind,
  type PaletteEntry,
} from "./shared";
import { Sidebar } from "./sidebar";
import { USE_CASE_DIAGRAM } from "./use-case-diagram";

/** How the last load went: what the browser tests read. */
interface UmlLoadReport {
  diagram: string;
  nodes: number;
  edges: number;
}

/** What the browser tests reach of the example, under one name, so that it declares nothing on
 *  `window` the metric tree declares too. */
interface UmlHooks {
  comb: Comb;
  loadReport: Promise<UmlLoadReport>;
  /** The example's copy of the diagram's graph, a border node among its nodes as Comb took it. */
  exampleGraph: () => GraphData;
  /** The kind of each relationship of the diagram, by its edge's identifier. */
  edgeKinds: () => Record<string, RelationshipKind>;
  /** The kind of each node the example keeps a record of, by its identifier. */
  nodeKinds: () => Record<string, NodeKind | undefined>;
  /** What the canvas draws, from comb/testing. */
  inspect: () => SceneSnapshot;
  /** The canvas point at which the world point `(x, y)` is drawn, from comb/testing. */
  screenPoint: (x: number, y: number) => ReturnType<typeof screenPoint>;
}

declare global {
  interface Window {
    uml: UmlHooks;
  }
}

/** The type of the data a palette item carries in a drag. */
const PALETTE_TYPE = "application/x-uml-kind";

/** How many nodes of each kind the palette dropped and edges the user connected, for their
 *  identifiers. */
const dropped = new Map<string, number>();
let connected = 0;

/** The diagrams the sidebar chooses between, in the order it offers them, the class diagram
 *  first: each described in one place, its file. */
const DIAGRAMS = [
  CLASS_DIAGRAM,
  PACKAGE_DIAGRAM,
  STATE_DIAGRAM,
  ACTIVITY_DIAGRAM,
  USE_CASE_DIAGRAM,
  NOTATION_DIAGRAM,
] as const;

/** Names the user's connection where the rules allow the kind a connection adds between its
 *  ends; refuses it otherwise, and the sidebar says why. */
function canConnect({ source, target }: Proposal): string | false {
  const kind = diagram.connectedKind(source, target);
  const why = diagram.refusal(source, target, kind);
  sidebar.refused(why ?? null);
  if (why !== undefined) return false;
  connected += 1;
  return `${source}-${kind}-${target}-${connected}`;
}

// Loops are allowed for the state diagram's transitions from a state back to itself; the rules
// refuse every other loop in the veto (API-edges-dock-nodes-or-edges).
const comb = await createComb(element("canvas"), {
  engine: fetch(engineUrl),
  allowLoops: true,
  canConnect,
  canDelete: ({ nodes }) => diagram.deletable(nodes),
  canMoveInto: (move) => diagram.descriptor.canMoveInto?.(move, diagram.kindOf(move.node)) ?? true,
});
const diagram = new Diagram(comb, DIAGRAMS[0]);
// The icons the families of the diagrams name, each registered once.
const icons = new Map(DIAGRAMS.flatMap(({ family }) => Object.entries(family.icons ?? {})));
for (const [name, draw] of icons) comb.registerIcon(name, draw());
const sidebar = new Sidebar(diagram);
const choice = element<HTMLSelectElement>("diagram");
const count = element("count");

/** Each diagram as it was left, while another is shown; the example stores nothing beyond the
 *  page. */
const kept = new Map<string, DiagramData>();
let shown: string | null = null;
const palette = element("palette");
const legend = element("legend");
const legendKinds = element("legend-kinds");

/** The palette's item of each kind a diagram's descriptor names for it, by the kind's name. */
function paletteItemOf({ id }: DiagramDescriptor, { kind, name }: PaletteEntry) {
  const item = document.createElement("li");
  Object.assign(item, { draggable: true, textContent: name });
  Object.assign(item.dataset, { kind, diagram: id });
  return item;
}

choice.append(...DIAGRAMS.map(({ id, name }) => new Option(name, id)));
const paletteItems = DIAGRAMS.flatMap((each) =>
  each.nodes.filter((node) => !("palette" in node)).map((node) => paletteItemOf(each, node)),
);
element("palette-kinds").append(...paletteItems);

/** Shows the size of the diagram. */
function counted(): void {
  const { nodes, edges } = diagram.graph;
  const [things, links] = diagram.descriptor.nouns;
  count.textContent = `${nodes.length} ${things}, ${edges.length} ${links}`;
}

/** Loads the diagram the sidebar has chosen, as it was left where it was shown before, and keeps
 *  the one it replaces. */
async function load(): Promise<UmlLoadReport> {
  if (shown !== null) kept.set(shown, diagram.data());
  // The choice offers the diagrams alone, so one of them is chosen.
  const descriptor = DIAGRAMS.find(({ id }) => id === choice.value)!;
  shown = descriptor.id;
  const next =
    kept.get(shown) ??
    descriptor.build((content, width, shape) => comb.heightOf(content, width, shape));
  diagram.load(next, descriptor);
  // The palette offers what the diagram shown holds, and is hidden where it offers nothing.
  for (const item of paletteItems) item.hidden = item.dataset.diagram !== shown;
  palette.hidden = paletteItems.every((item) => item.hidden);
  legend.hidden = !descriptor.legend;
  sidebar.refused(null);
  fillLegend(legendKinds, descriptor.labels);
  counted();
  comb.fitView();
  await comb.whenRendered();
  return { diagram: shown, nodes: next.graph.nodes.length, edges: next.graph.edges.length };
}

choice.addEventListener("change", () => {
  window.uml.loadReport = load();
});

/** Adds the nodes the palette drops of `kind`, centred by the height
 *  Comb gives its content and node shape on the world point under the drop at (`clientX`,
 *  `clientY`) of the page, or a point on the border nearest it (G-1,
 *  REN-node-content-and-outline-hits); or, for the partition, the partitions it leaves a frame. The
 *  records are the diagram's once Comb took their nodes, and never where Comb refuses them. Where
 *  the example refuses the drop, the sidebar says why. */
function drop(kind: string, clientX: number, clientY: number): void {
  const number = (dropped.get(kind) ?? 0) + 1;
  const id = `${kind}-${number}`;
  const { x, y } = comb.worldPointAt(clientX, clientY);
  const added =
    kind === PARTITION ? diagram.partitioned(id, x, y) : diagram.dropped(kind, id, x, y);
  sidebar.refused(added && "refusal" in added ? added.refusal : null);
  if (!added || "refusal" in added) return;
  dropped.set(kind, number);
  if ("frame" in added) diagram.patchNode(added.frame, { regions: added.regions });
  else diagram.add(added);
}

for (const item of paletteItems) {
  item.addEventListener("dragstart", (event) => {
    event.dataTransfer?.setData(PALETTE_TYPE, item.dataset.kind ?? "");
  });
}
const canvas = element("canvas");
canvas.addEventListener("dragover", (event) => {
  if (event.dataTransfer?.types.includes(PALETTE_TYPE)) event.preventDefault();
});
canvas.addEventListener("drop", (event) => {
  event.preventDefault();
  drop(event.dataTransfer?.getData(PALETTE_TYPE) ?? "", event.clientX, event.clientY);
});
comb.onChange((change) => {
  diagram.mirror(change);
  counted();
  if (change.kind === "nodeUpdated" && change.patch.regions) sidebar.regionsChanged(change.id);
});
comb.onSelectionChange((selection) => sidebar.show(selection));
window.uml = {
  comb,
  loadReport: load(),
  exampleGraph: () => structuredClone(diagram.graph),
  edgeKinds: () => Object.fromEntries(diagram.kinds),
  nodeKinds: () =>
    Object.fromEntries([...diagram.nodes.keys()].map((id) => [id, diagram.kindOf(id)])),
  inspect: () => inspect(comb),
  screenPoint: (x, y) => screenPoint(comb, x, y),
};
