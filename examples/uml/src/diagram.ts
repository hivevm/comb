// The diagram the example edits (G-12, G-20): its copy of the graph, the record of each node of a
// kind, which the family of the diagram shown describes, the kind of each relationship, the
// trigger, guard, and effect of each transition, and the guard and weight of each flow, kept from
// every change Comb tells (API-edits-report-division-moves), as a host application that
// persists keeps its own. An edge the user connected arrives without a kind; it becomes the kind a
// connection adds in the diagram shown, drawn as one, and docked as the diagram's descriptor says.
// The diagram also answers where a node lies in the world, from its copy, so that a drop lands in
// the container under it or on the border of the node under it.
import type {
  Comb,
  EdgeData,
  EdgeLabelData,
  EdgePatch,
  GraphChange,
  GraphData,
  NodeData,
  NodePatch,
  RegionData,
  Side,
} from "comb";
import {
  KINDS,
  labelIn,
  labelOf,
  multiplicityLabelsOf,
  patchOf,
  styleOf,
  type Multiplicities,
  type RelationshipKind,
} from "./relationships";
import { refusal as ruleRefusal, transitionParts, type TransitionPart } from "./rules";
import {
  flowLabelOf,
  transitionLabelOf,
  type AddedEdge,
  type DiagramData,
  type DiagramDescriptor,
  type Drop,
  type Flow,
  type NodeKind,
  type NodeRecord,
  type Place,
  type Refused,
  type Transition,
} from "./shared";

/** An edit Comb refused, and what it threw: a `GraphDataError` for data past its limits, such as
 *  a text longer than one may be, or an `EngineLostError` once its engine is lost. */
export interface Refusal {
  error: unknown;
}

/** A box in the world: its top left corner and its size. */
interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** How thick the band a region's name stands in is, as Comb draws it
 *  (ARCH-regions-are-container-slots): copied from `BAND` in `crates/engine/src/graph/regions.rs`,
 *  since Comb's interface tells a host application neither the band nor a region's box (backlog
 *  `region-box-is-not-told`; accepted by the human on 2026-11-19). */
const BAND = 24;

/** Why a connection between two nodes is refused where one of them has no kind, as the node of a
 *  point's name. */
const NO_KIND =
  "Only the example's elements connect; the name beside a point or a pin, and the outer rectangle of an expansion node, take no edge.";

/** What a drop of the palette's partition changes: the partitions of the frame `frame`. */
type Partitioned = { frame: string; regions: RegionData[] };

export class Diagram {
  graph: GraphData = { nodes: [], edges: [] };
  nodes = new Map<string, NodeRecord>();
  kinds = new Map<string, RelationshipKind>();
  transitions = new Map<string, Transition>();
  flows = new Map<string, Flow>();

  /** `descriptor` describes the diagram shown: the kind a connection of the user adds and how it
   *  docks, among the rest. */
  constructor(
    private readonly comb: Comb,
    public descriptor: DiagramDescriptor,
  ) {}

  /** Takes `data`, its graph, the records of its nodes, its kinds, its transitions, and its flows,
   *  as the diagram's own, described by `descriptor`, and hands Comb the graph. */
  load(data: DiagramData, descriptor: DiagramDescriptor): void {
    const { graph, nodes, kinds, transitions, flows } = data;
    Object.assign(this, { graph, nodes, kinds, transitions, flows });
    this.descriptor = descriptor;
    this.comb.load(graph);
  }

  /** The diagram's own data, as `load` takes it. */
  data(): DiagramData {
    const { graph, nodes, kinds, transitions, flows } = this;
    return { graph, nodes, kinds, transitions, flows };
  }

  node(id: string) {
    return this.graph.nodes.find((each) => each.id === id);
  }

  edge(id: string) {
    return this.graph.edges.find((each) => each.id === id);
  }

  /** The kind of node `id`, its record's, none for a node of none. */
  kindOf(id: string): NodeKind | undefined {
    return this.nodes.get(id)?.kind;
  }

  /** The kind a connection of the user's from node `source` to node `target` adds: the
   *  descriptor's for the kinds of those nodes, or else the diagram's. */
  connectedKind(source: string, target: string): RelationshipKind {
    const { connected, connectedOf } = this.descriptor;
    const [from, to] = [this.kindOf(source), this.kindOf(target)];
    return (from && to && connectedOf?.(from, to)) || connected;
  }

  /** Why the rules refuse a relationship of `kind` from `source` to `target`, a loop where the two
   *  are one; none where they allow it. */
  refusal(source: string, target: string, kind: RelationshipKind): string | undefined {
    const [from, to] = [this.kindOf(source), this.kindOf(target)];
    if (!from || !to) return NO_KIND;
    return ruleRefusal({ source: from, target: to, kind, loop: source === target });
  }

  /** The world box of node or region `id` as the copy places it: a node by its position in its
   *  container, as high as its data or its last resize says or else as `heightOf` gives its
   *  content; a region by the sizes of the regions before it, below its node's content or its
   *  region's band (ARCH-regions-are-container-slots), a region within a region as the notation
   *  diagram's nested partitions. None for a border node, an unknown identifier, or a region of a
   *  node the copy no longer holds. */
  box(id: string): Box | undefined {
    const node = this.node(id);
    if (node) {
      if (node.attachedTo !== undefined) return undefined;
      const origin = node.container === undefined ? { x: 0, y: 0 } : this.box(node.container);
      if (!origin) return undefined;
      const height = node.height ?? this.comb.heightOf(node.content, node.width, node.shape);
      return { x: origin.x + node.x, y: origin.y + node.y, width: node.width, height };
    }
    const divided = this.dividing(id);
    const box = divided && this.box(divided.node.id);
    if (!divided || !box) return undefined;
    const { content, width, shape } = divided.node;
    const top = this.comb.heightOf(content, width, shape);
    return pathBox({ ...box, y: box.y + top, height: box.height - top }, divided);
  }

  /** Region `id` where it is divided into regions of its own, as the notation diagram's partition
   *  Comb is; none for any other identifier. */
  dividedRegion(id: string): RegionData | undefined {
    const region = this.dividing(id)?.path.at(-1);
    return region?.regions?.length ? region : undefined;
  }

  /** The node region `id` divides at any depth, and the regions from that node's down to `id`;
   *  none where no node has such a region. */
  dividing(id: string): { node: NodeData; path: RegionData[] } | undefined {
    const pathTo = (regions: readonly RegionData[]): RegionData[] | undefined => {
      for (const region of regions) {
        if (region.id === id) return [region];
        const below = pathTo(region.regions ?? []);
        if (below) return [region, ...below];
      }
      return undefined;
    };
    for (const node of this.graph.nodes) {
      const path = pathTo(node.regions ?? []);
      if (path) return { node, path };
    }
    return undefined;
  }

  /** The deepest node or region the world point (`x`, `y`) lies in, of those `holds` accepts by
   *  identifier, none where it lies in none. */
  deepestAt(x: number, y: number, holds: (id: string) => boolean): string | undefined {
    const inside = (box: Box | undefined) =>
      box !== undefined &&
      x >= box.x &&
      x <= box.x + box.width &&
      y >= box.y &&
      y <= box.y + box.height;
    const candidates = this.graph.nodes.flatMap((node) => [
      node.id,
      ...depthFirst(node.regions ?? []).map((region) => region.id),
    ]);
    let deepest: { id: string; depth: number } | undefined;
    for (const id of candidates) {
      if (!holds(id) || !inside(this.box(id))) continue;
      const depth = this.depthOf(id);
      if (!deepest || depth > deepest.depth) deepest = { id, depth };
    }
    return deepest?.id;
  }

  /** How many nodes and regions node or region `id` lies in. */
  private depthOf(id: string): number {
    const node = this.node(id);
    if (node) return node.container === undefined ? 0 : 1 + this.depthOf(node.container);
    const divided = this.dividing(id);
    return divided ? divided.path.length + this.depthOf(divided.node.id) : 0;
  }

  /** Replaces the content of node `id` with what `next`, its record, shows, and its record with
   *  `next` once Comb took the content; Comb lays it out anew, its height following. Where the
   *  family shows the record's name beside it, the node of the name takes the content in its
   *  place. A border node's other nodes beside it follow what the family's `nodesOf` gives at its
   *  place, and once Comb took the name or the content, the record holds what of `next` they show
   *  as they stand (`held`), whatever Comb refused of them. Comb's refusal where it refused a
   *  part. */
  editNode(id: string, next: NodeRecord): Refusal | undefined {
    const { family } = this.descriptor;
    const named = family.nameOf?.(next);
    const beside = this.besideOf(id, next);
    // A record whose name stands beside it is a border node's, so the family gives the name's node.
    const name = named && beside.find((node) => node.id === named.id);
    const refusal = name
      ? this.rename(name)
      : this.patchNode(id, { content: family.contentOf(next) });
    if (refusal) return refusal;
    const previous = this.nodes.get(id);
    const rest = beside.filter((node) => node.id !== named?.id);
    const replaced =
      this.node(id)?.attachedTo === undefined ? undefined : this.rebeside(previous, next, rest);
    const stands = (each: string) => this.node(each) !== undefined;
    this.nodes.set(id, family.held?.(next, stands) ?? next);
    return replaced;
  }

  /** The nodes the family gives `next` beside the border node `id`, at its side and offset on the
   *  node it rides, as long as the copy's box of that node says; none where `id` is no border
   *  node. */
  private besideOf(id: string, next: NodeRecord): NodeData[] {
    const own = this.node(id);
    if (own?.attachedTo === undefined) return [];
    const { attachedTo, side, offset } = own;
    const owner = this.box(attachedTo);
    const across = side === "top" || side === "bottom";
    const length = owner && (across ? owner.width : owner.height);
    const place = { attachedTo, side, offset, ...(length === undefined ? {} : { length }) };
    // The nodes beside a border node ride the same node, so none has a node shape of its own.
    const heightOf: Comb["heightOf"] = (content, width) => this.comb.heightOf(content, width);
    const standing = (each: string) => this.node(each);
    return this.descriptor.family
      .nodesOf(next, place, heightOf, standing)
      .filter((node) => node.id !== id);
  }

  /** Brings the nodes beside a border node but its name's, which went with `previous` or go with
   *  `next`, to `wanted`: Comb removes those no longer wanted, gives one that stands where wanted
   *  its content, and adds the others, or removes and adds them anew where they stand elsewhere.
   *  Comb's refusal where it refused one; what Comb took of the change stands, and the copy holds
   *  it, as Comb told it. */
  private rebeside(
    previous: NodeRecord | undefined,
    next: NodeRecord,
    wanted: readonly NodeData[],
  ): Refusal | undefined {
    const gone = this.goneBeside(previous, next, wanted);
    try {
      if (gone.length > 0) this.comb.removeNodes(gone);
      for (const node of wanted) {
        const refusal = this.placeBeside(node);
        if (refusal) return refusal;
      }
    } catch (error) {
      // A lost engine, or a node Comb refused: what Comb took of the change stands, and the copy
      // holds it, as Comb told it; `editNode` reads from the copy which nodes beside stand.
      console.warn("uml: the nodes beside were not changed", error);
      return { error };
    }
    return undefined;
  }

  /** The nodes that stand beside a border node, went with `previous` or go with `next`, and are
   *  neither among `wanted` nor the node of `next`'s name. */
  private goneBeside(
    previous: NodeRecord | undefined,
    next: NodeRecord,
    wanted: readonly NodeData[],
  ): string[] {
    const kept = new Set([
      ...wanted.map(({ id }) => id),
      this.descriptor.family.nameOf?.(next)?.id,
    ]);
    const went = previous ? this.companionsOfRecord(previous) : [];
    const all = new Set([...went, ...this.companionsOfRecord(next)]);
    return [...all].filter((each) => !kept.has(each) && this.node(each) !== undefined);
  }

  /** Gives the node beside a border node `node`'s content where it stands as `node` wants, Comb's
   *  refusal where it refused it; else Comb removes it, where it stands elsewhere, and adds
   *  `node`, throwing where it refuses either. */
  private placeBeside(node: NodeData): Refusal | undefined {
    const current = this.node(node.id);
    if (
      current?.width === node.width &&
      current.side === node.side &&
      current.offset === node.offset
    ) {
      const same = JSON.stringify(current.content) === JSON.stringify(node.content);
      return same ? undefined : this.patchNode(node.id, { content: node.content });
    }
    if (current) this.comb.removeNodes([node.id]);
    this.comb.addNode(node);
    return undefined;
  }

  /** Names the regions of node `id` one by one as `names` says, depth first, each keeping its
   *  size and what it holds: a conditional node's clauses, or the frame's partitions, the nested
   *  ones among them, as `noun` calls them; refused, and why, where `names` names another count of
   *  regions or leaves one empty, as the human decided on 2026-11-19; Comb's refusal where it
   *  refused the names. */
  nameRegions(
    id: string,
    names: readonly string[],
    noun: "clauses" | "partitions",
  ): Refusal | undefined {
    const regions = this.node(id)?.regions ?? [];
    const count = depthFirst(regions).length;
    if (names.length !== count || names.includes(""))
      return { error: new Error(`name each of the ${count} ${noun}, one per line`) };
    let next = 0;
    const named = (list: readonly RegionData[]): RegionData[] =>
      list.map((region) => ({
        ...region,
        name: names[next++]!,
        ...(region.regions ? { regions: named(region.regions) } : {}),
      }));
    return this.patchNode(id, { regions: named(regions) });
  }

  /** Gives association `id` the multiplicities `next`, a label at each end that has one, each
   *  where its label stands; Comb's refusal where it refused the labels. */
  editMultiplicities(id: string, next: Multiplicities): Refusal | undefined {
    const labels = multiplicityLabelsOf(next, this.edge(id)?.labels);
    try {
      this.comb.updateEdge(id, { labels: labels.length === 0 ? null : labels });
    } catch (error) {
      // A label past Comb's limits: the edge keeps its labels.
      console.warn("uml: the multiplicities were not taken", error);
      return { error };
    }
    return undefined;
  }

  /** Gives the node of a name, `name`, the content it wants: Comb changes no node's width, so a
   *  name of another width replaces its node by `name`, beside its point again, and the old node
   *  comes back where Comb refuses the new one. Comb's refusal where it refused it. */
  private rename(name: NodeData): Refusal | undefined {
    const current = this.node(name.id);
    const { width, offset, content } = name;
    if (current?.attachedTo === undefined || current.width === width)
      return this.patchNode(name.id, { content });
    const kept = structuredClone(current);
    try {
      this.comb.removeNodes([name.id]);
      this.comb.addNode({ ...kept, width, content, ...(offset === undefined ? {} : { offset }) });
    } catch (error) {
      // A name past Comb's limits: the old node where it stood, if Comb removed it.
      console.warn("uml: the name was not taken", error);
      if (!this.node(name.id)) this.comb.addNode(kept);
      return { error };
    }
    return undefined;
  }

  /** The parts transition `id` may have by the kinds of its ends (`transitionParts`), every part
   *  where an end is no node of a kind. */
  partsOf(id: string): TransitionPart[] {
    const edge = this.edge(id);
    const [from, to] = [edge?.source, edge?.target].map((end) => end && this.kindOf(end));
    return from && to ? transitionParts(from, to) : ["trigger", "guard", "effect"];
  }

  /** Gives transition `id` the trigger, guard, and effect of `next`, its label showing them, and
   *  keeps `next` once Comb took the label; Comb's refusal where it refused it. */
  editTransition(id: string, next: Transition): Refusal | undefined {
    const refusal = this.relabel(id, transitionLabelOf(next));
    if (!refusal) this.transitions.set(id, next);
    return refusal;
  }

  /** Gives flow `id` the guard and weight of `next`, its label showing them, and keeps `next` once
   *  Comb took the label, as `editTransition` does a transition. */
  editFlow(id: string, next: Flow): Refusal | undefined {
    const refusal = this.relabel(id, flowLabelOf(next));
    if (!refusal) this.flows.set(id, next);
    return refusal;
  }

  /** Gives edge `id` a label of its kind that reads `text`, where its label stands, or none for
   *  `null`; Comb's refusal where it refused it. */
  private relabel(id: string, text: string | null): Refusal | undefined {
    const current = labelIn(this.edge(id));
    const kind = this.kinds.get(id)!;
    return this.updateLabel(id, text === null ? null : labelOf(kind, text, current));
  }

  /** Gives node `id` what `patch` sets, its content, or its regions and their names; Comb's
   *  refusal where it refused it. */
  patchNode(id: string, patch: NodePatch): Refusal | undefined {
    try {
      this.comb.updateNode(id, patch);
    } catch (error) {
      // Content or a name past Comb's limits, such as a text longer than one may be: the node
      // keeps its content and its regions, and its record what it held.
      console.warn("uml: the edit was not taken", error);
      return { error };
    }
    return undefined;
  }

  /** The kinds the sidebar's kind select offers edge `id`: the descriptor's, or those the legend
   *  lists, each where the rules allow it between the edge's ends. */
  offeredKinds(id: string): RelationshipKind[] {
    const edge = this.edge(id);
    const kinds = this.descriptor.kinds ?? KINDS;
    // The kind select shows on an edge between two nodes alone.
    return kinds.filter((kind) => this.refusal(edge!.source!, edge!.target!, kind) === undefined);
  }

  /** Changes edge `id` to `kind`, drawn as the kind is, its label as `patchOf` says, and its kind
   *  once Comb took the change; an edge that leaves the descriptor's conditioned kind loses its
   *  condition, the comments anchored on it, which Comb removes with their anchors. The sidebar
   *  offers only the kinds the rules allow between the edge's ends (`offeredKinds`), so this asks
   *  no rule. */
  rekind(id: string, kind: RelationshipKind): void {
    // The sidebar shows the form of an edge only where the edge has a kind.
    const from = this.kinds.get(id)!;
    try {
      this.comb.updateEdge(id, patchOf(from, kind, labelIn(this.edge(id))));
    } catch (error) {
      // A lost engine, or an edge Comb no longer holds: the edge keeps its kind.
      console.warn("uml: the change of kind was not taken", error);
      return;
    }
    this.kinds.set(id, kind);
    const { conditioned } = this.descriptor;
    if (from === conditioned && kind !== conditioned) this.removeAnchoredOn(id);
  }

  /** Asks Comb to remove the comments anchored on edge `id`, and with them their anchors; the
   *  copy follows the change Comb tells. */
  private removeAnchoredOn(id: string): void {
    // Only an anchor ends on an edge in the example's diagrams.
    const comments = this.graph.edges.flatMap((edge) =>
      edge.targetEdge === id && edge.source !== undefined ? [edge.source] : [],
    );
    if (comments.length === 0) return;
    try {
      this.comb.removeNodes(comments);
    } catch (error) {
      // A lost engine: the condition stays with the canvas that keeps its last frame.
      console.warn("uml: the condition was not removed", error);
    }
  }

  /** Gives edge `id` the label `label`, a list of one, or none for `null`; Comb's refusal where it
   *  refused it. */
  updateLabel(id: string, label: EdgeLabelData | null): Refusal | undefined {
    try {
      this.comb.updateEdge(id, { labels: label && [label] });
    } catch (error) {
      // A label past Comb's limits: the edge keeps its label.
      console.warn("uml: the label was not taken", error);
      return { error };
    }
    return undefined;
  }

  /** What the palette drops of `kind` as node `id` with its centre at the world point (`x`, `y`),
   *  as the family of the diagram shown describes it: the nodes Comb adds, and the records the
   *  diagram keeps of them; none for a kind the family lacks, or for a node that rides a border
   *  dropped on no node whose border it may ride; or why the example refuses it. A node lands on
   *  the canvas where its family says so, a node that rides a border on the side of the node under
   *  it nearest the point, at the point's offset along that side, and any other in the deepest
   *  container or region under the point. A kind the family drops otherwise, as a parameter set
   *  with its pins, takes that place as the family says. */
  dropped(kind: string, id: string, x: number, y: number): Drop | Refused | undefined {
    const { family } = this.descriptor;
    const own = family.kinds.find((each) => each === kind);
    if (own === undefined) return undefined;
    const heightOf: Comb["heightOf"] = (content, width, shape) =>
      this.comb.heightOf(content, width, shape);
    const place = family.outside?.includes(own)
      ? { x, y }
      : this.placeOf(family.borders[own], x, y);
    if (place && "refusal" in place) return place;
    const custom = family.dropped?.[own];
    if (custom) return custom(id, place, heightOf);
    if (!place) return undefined;
    const record = family.create(id, own);
    return { nodes: family.nodesOf(record, place, heightOf), records: [record] };
  }

  /** Where a node dropped at the world point (`x`, `y`) lies: one that rides a node of `owners` on
   *  the nearest side of the node of those under it, none where there is none; any other in the
   *  deepest container or region under it, by its centre there, or refused as `centreOf` says. */
  private placeOf(
    owners: readonly NodeKind[] | undefined,
    x: number,
    y: number,
  ): Place | Refused | undefined {
    if (owners) {
      const owner = this.deepestAt(x, y, (each) => {
        const kind = this.kindOf(each);
        return kind !== undefined && owners.includes(kind);
      });
      if (owner === undefined) return undefined;
      const box = this.box(owner)!;
      const sides: [Side, number, number][] = [
        ["top", y - box.y, x - box.x],
        ["bottom", box.y + box.height - y, x - box.x],
        ["left", x - box.x, y - box.y],
        ["right", box.x + box.width - x, y - box.y],
      ];
      const [side, , offset] = sides.reduce((nearest, each) =>
        each[1] < nearest[1] ? each : nearest,
      );
      const length = side === "top" || side === "bottom" ? box.width : box.height;
      return { attachedTo: owner, side, offset, length };
    }
    return this.centreOf(x, y);
  }

  /** Where a node dropped at the world point (`x`, `y`) lies that rides no border: in the deepest
   *  container or region under it, by its centre there, or on the canvas; refused, and why, where
   *  that is a region divided into regions, which holds its regions alone
   *  (ARCH-regions-are-container-slots), as the band of the notation diagram's partition Comb is,
   *  since no node lands in it, and the activity's veto keeps every node in the frame
   *  (`canMoveInto`). */
  private centreOf(x: number, y: number): Extract<Place, { x: number }> | Refused {
    const holder = this.deepestAt(x, y, (each) => {
      const node = this.node(each);
      return node === undefined || (node.isContainer === true && node.regions === undefined);
    });
    if (holder === undefined) return { x, y };
    const divided = this.dividedRegion(holder);
    if (divided) return { refusal: holdsAlone(divided) };
    const box = this.box(holder)!;
    return { x: x - box.x, y: y - box.y, container: holder };
  }

  /** What the palette's partition dropped as `id` at the world point (`x`, `y`) changes, as the
   *  descriptor of the diagram shown says and the human settled on 2026-11-19: on a frame's
   *  heading, above its partitions, the frame takes one more; on an empty partition, it is divided
   *  into two; refused, and why, on a partition that holds elements or partitions, or off every
   *  frame. */
  partitioned(id: string, x: number, y: number): Partitioned | Refused | undefined {
    const { partition } = this.descriptor;
    if (!partition) return undefined;
    const frameOf = (each: string) => this.dividing(each)?.node ?? this.node(each);
    const onto = this.deepestAt(x, y, (each) => {
      const frame = frameOf(each);
      return frame !== undefined && this.kindOf(frame.id) === partition.frame;
    });
    if (onto === undefined) return { refusal: partition.off };
    const divided = this.dividedRegion(onto);
    if (divided) return { refusal: holdsAlone(divided) };
    const name = this.dividing(onto)?.path.at(-1)?.name ?? onto;
    if (this.graph.nodes.some((node) => node.container === onto))
      return { refusal: partition.holdsElements(name) };
    // A frame or a region of one, so a box and a frame.
    const frame = frameOf(onto)!;
    const width = this.box(onto)!.width;
    return { frame: frame.id, regions: partition.regionsOf(frame, onto, id, width) };
  }

  /** Adds the nodes of what the palette dropped, `added`, and keeps its records once Comb took
   *  them. */
  add(added: Drop): void {
    try {
      for (const node of added.nodes) this.comb.addNode(node);
    } catch (error) {
      // A lost engine, or a node past the limits of a load: the drop adds nothing, and what of it
      // Comb took goes again.
      console.warn("uml: the dropped node was not added", error);
      const taken = added.nodes.filter((node) => this.node(node.id)).map((node) => node.id);
      if (taken.length > 0) this.comb.removeNodes(taken);
      return;
    }
    for (const record of added.records) this.nodes.set(record.id, record);
  }

  /** Takes `change` into the diagram. */
  mirror(change: GraphChange): void {
    (MIRROR[change.kind] as (diagram: Diagram, change: GraphChange) => void)(this, change);
  }

  /** The nodes that go with node `id` and with no other: a point's or a pin's name, an expansion
   *  node's outer rectangles. */
  private companionsOf(id: string): string[] {
    const record = this.nodes.get(id);
    return record ? this.companionsOfRecord(record) : [];
  }

  /** The nodes that go with `record` and with no other, as its family says. */
  private companionsOfRecord(record: NodeRecord): string[] {
    return this.descriptor.family.companionsOf?.(record) ?? [];
  }

  /** Drops the nodes, their records, and the edges a removal
   *  names; and asks Comb, once the change is told, to remove what went with each node removed and
   *  is left, a point's or a pin's name and an expansion node's outer rectangles. */
  removed(nodes: readonly string[], edges: readonly string[]): void {
    const [goneNodes, goneEdges] = [new Set(nodes), new Set(edges)];
    const names = nodes
      .flatMap((id) => this.companionsOf(id))
      .filter((name) => !goneNodes.has(name) && this.node(name));
    this.graph.nodes = this.graph.nodes.filter(({ id }) => !goneNodes.has(id));
    this.graph.edges = this.graph.edges.filter(({ id }) => !goneEdges.has(id));
    for (const id of nodes) this.nodes.delete(id);
    for (const id of edges) {
      this.kinds.delete(id);
      this.transitions.delete(id);
      this.flows.delete(id);
    }
    if (names.length > 0)
      // After the change that removed the point is told: Comb takes no edit from inside a listener.
      queueMicrotask(() => {
        try {
          this.comb.removeNodes(names);
        } catch (error) {
          // A lost engine: the name stays with the canvas that keeps its last frame.
          console.warn("uml: what went with a removed node was not removed", error);
        }
      });
  }

  /** Whether the user may delete `nodes`: what goes with a node, a point's or a pin's name and an
   *  expansion node's outer rectangles, goes only with it. */
  deletable(nodes: readonly string[]): boolean {
    const gone = new Set(nodes);
    const owners = [...this.nodes.keys()];
    return nodes.every((id) => {
      const owner = owners.find((each) => this.companionsOf(each).includes(id));
      return owner === undefined || gone.has(owner);
    });
  }

  /** Adds `edge`; one without a kind, as the user connects it, becomes the kind a connection
   *  between its ends adds, docked as the descriptor says. A transition or a flow has no record of
   *  its parts until the sidebar first edits them. */
  added(edge: AddedEdge): void {
    this.graph.edges.push({ ...edge });
    if (this.kinds.has(edge.id)) return;
    const { docking } = this.descriptor;
    // The user connects nodes alone (API-edges-dock-nodes-or-edges), so both ends are nodes.
    const connected = this.connectedKind(edge.source!, edge.target!);
    this.kinds.set(edge.id, connected);
    // The kind's style, adding what it draws and clearing nothing the edge brought.
    this.comb.updateEdge(edge.id, { ...styleOf(connected), ...docking?.(edge) });
  }
}

/** Why the example refuses a drop into `region`, which holds its regions alone. */
function holdsAlone({ name, regions = [] }: RegionData): string {
  const names = regions.map((each) => each.name ?? each.id);
  return `${name} holds ${names.join(" and ")} alone; drop into ${names.join(" or ")}.`;
}

/** `edge` with `patch` merged, as Comb merges it: `null` clears a dash or the labels, which a
 *  patch replaces whole. */
function patched(edge: EdgeData, patch: EdgePatch): void {
  const { dash, labels, ...rest } = patch;
  Object.assign(edge, rest);
  if (dash !== undefined) edge.dash = dash ?? undefined;
  if (labels !== undefined) edge.labels = labels ?? undefined;
}

/** `regions` and the regions within them, at every depth, each before those it holds. */
function depthFirst(regions: readonly RegionData[]): RegionData[] {
  return regions.flatMap((region) => [region, ...depthFirst(region.regions ?? [])]);
}

/** Gives `regions`, at every depth, the sizes `sizes` names by identifier, as Comb told them. */
function sized(
  regions: RegionData[] | undefined,
  sizes: readonly { readonly id: string; readonly size: number }[],
): void {
  // A walk that does not recurse, so that a tree of any depth takes its sizes.
  const pending = [...(regions ?? [])];
  for (let region = pending.pop(); region; region = pending.pop()) {
    region.size = sizes.find(({ id }) => id === region!.id)?.size ?? region.size;
    for (const inner of region.regions ?? []) pending.push(inner);
  }
}

/** The box of the last region of `path`, the regions from those `node` is divided into down to
 *  it, each in the box of the one before, `inner` the part of `node`'s box below its content. The
 *  example divides every node it divides by `divide`, and a region within a region the same
 *  way. */
function pathBox(inner: Box, { node, path }: { node: NodeData; path: RegionData[] }): Box {
  let [box, divide, regions] = [inner, node.divide!, node.regions!];
  for (const region of path) {
    const own = regionBox(box, divide, regions, region.id);
    if (region === path.at(-1)) return own;
    box = bandless(own, divide, region.name);
    [divide, regions] = [region.divide!, region.regions!];
  }
  return box;
}

/** `box`, the box of a region named `name` among regions divided `divide`, without its band: at
 *  its top where the regions lie side by side, at its left where they lie one above the other;
 *  whole where it has no name (ARCH-regions-are-container-slots). */
function bandless(box: Box, divide: string, name: string | undefined): Box {
  if (name === undefined) return box;
  return divide === "across"
    ? { ...box, y: box.y + BAND, height: box.height - BAND }
    : { ...box, x: box.x + BAND, width: box.width - BAND };
}

/** The box of region `id` among `regions`, divided by `divide` in `box`: each region as long as
 *  its size along the division, the last taking the rest (ARCH-regions-are-container-slots). */
function regionBox(box: Box, divide: string, regions: readonly RegionData[], id: string): Box {
  let start = 0;
  const across = divide === "across";
  const extent = across ? box.width : box.height;
  for (const [i, region] of regions.entries()) {
    const size = i === regions.length - 1 ? Math.max(region.size, extent - start) : region.size;
    const own = across
      ? { x: box.x + start, y: box.y, width: size, height: box.height }
      : { x: box.x, y: box.y + start, width: box.width, height: size };
    if (region.id === id) return own;
    start += size;
  }
  return box;
}

/** How the diagram takes each kind of change; the type checker fails it where a kind is left
 *  out. */
const MIRROR: {
  [K in GraphChange["kind"]]: (diagram: Diagram, change: Extract<GraphChange, { kind: K }>) => void;
} = {
  // `load` sets the diagram before it hands the graph to Comb.
  loaded: () => {},
  nodeAdded: (diagram, { node }) => void diagram.graph.nodes.push({ ...node }),
  nodeUpdated: (diagram, { id, patch }) => void Object.assign(diagram.node(id) ?? {}, patch),
  nodeMoved: (diagram, change) => {
    // A border node keeps its side and offset, any other node its position and its container.
    const node: Partial<NodeData> = diagram.node(change.id) ?? {};
    if ("side" in change) {
      Object.assign(node, { side: change.side, offset: change.offset });
      return;
    }
    Object.assign(node, { x: change.x, y: change.y });
    if (change.container === null) delete node.container;
    else Object.assign(node, { container: change.container });
  },
  nodeResized: (diagram, { id, x, y, width, height, moved, regions }) => {
    Object.assign(diagram.node(id) ?? {}, { x, y, width, height });
    for (const at of moved) Object.assign(diagram.node(at.id) ?? {}, { x: at.x, y: at.y });
    sized(diagram.node(id)?.regions, regions);
  },
  regionsMoved: (diagram, { node, regions, moved }) => {
    sized(diagram.node(node)?.regions, regions);
    for (const at of moved) Object.assign(diagram.node(at.id) ?? {}, { x: at.x, y: at.y });
  },
  nodesRemoved: (diagram, { nodes, edges }) => diagram.removed(nodes, edges),
  edgeAdded: (diagram, { edge }) => diagram.added(edge),
  edgeUpdated: (diagram, { id, patch }) => {
    const edge = diagram.edge(id);
    if (edge) patched(edge, patch);
  },
  edgesRemoved: (diagram, { edges }) => diagram.removed([], edges),
  labelMoved: (diagram, { edge: id, label: moved, t, offset }) => {
    const edge = diagram.edge(id);
    if (edge?.labels)
      edge.labels = edge.labels.map((label) =>
        label.id === moved ? { ...label, t, offset } : label,
      );
  },
};
