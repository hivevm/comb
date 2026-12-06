// The drag of a node (G-2): it waits until the pointer has moved beyond the slop from the press,
// then moves the node in the engine by the pointer's moves, a container with everything it holds,
// each a move a kept query survives, from the first naming the slots it moves as dragged
// (REN-moving-layer-uploads-each-change, ARCH-engine-edits-nested-graph). Released over a container
// other than its own, or outside every container while it lies in one, it hands the drop to the
// host application's veto, which moves the node there or has the whole drag taken back; else it
// records once, where it moved it, where the release left it (API-edits-report-companion-moves).
// A press released on the canvas within the slop is a click: where the release point lies on an
// element of the content of the node pressed, it tells the host application which
// (REN-node-content-and-outline-hits). A border node is dragged along its node's outline instead,
// to the point of it nearest the pointer, asks no veto, and records its move only where its side or
// its offset changed (ARCH-border-nodes-and-companions, *Drag*).
import { positionAt, type BorderPlace, type Hit } from "../bridge";
import type { GraphState } from "../store";
import { toWorld } from "../store/viewport";
import { drag, takenOf } from "./drag";
import { SLOP, type Context, type Gesture } from "./gesture";

/** The node a drag moves: its slot, its identifier, the container it lay in at the press, or
 *  `null` on the canvas, and its position relative to that container then. */
interface Dragged {
  readonly slot: number;
  readonly id: string;
  readonly own: string | null;
  readonly x: number;
  readonly y: number;
}

/** The world position of the top left corner of the container `container`, or the origin for the
 *  canvas, `null`. */
function originOf({ store, bridge }: Pick<Context, "store" | "bridge">, container: string | null) {
  if (container === null) return { x: 0, y: 0 };
  return positionAt(bridge.positions(), store.getState().slots.get(container)!);
}

/** The node in `slot`, `id`, before the drag moves it: where it lies relative to its container. */
function pressedOf(context: Context, slot: number, id: string): Dragged {
  const own = context.store.getState().nodes[slot]!.container ?? null;
  const at = positionAt(context.bridge.positions(), slot);
  const origin = originOf(context, own);
  return { slot, id, own, x: at.x - origin.x, y: at.y - origin.y };
}

/** The container a drop of `dragged` at the screen point `at` lands in, by identifier, or `null`
 *  for the canvas: the topmost container under the point that is neither the node nor one it
 *  holds, as the engine finds it. A drag that ends with no point on the canvas, or at a point
 *  beyond any finite world point, has no target and stays in its own container. */
function targetOf(
  { store, bridge }: Context,
  dragged: Dragged,
  at: { x: number; y: number } | undefined,
): string | null {
  if (!at) return dragged.own;
  const world = toWorld(store.getState().viewport, at.x, at.y);
  // A finite point (API-shell-mistake-refused-as-shells), as `targetAt` guards it.
  if (!Number.isFinite(world.x) || !Number.isFinite(world.y)) return dragged.own;
  const found = bridge.containerAt(world.x, world.y, dragged.slot);
  return found === undefined ? null : store.getState().nodes[found]!.id;
}

/** Takes the drag of `dragged` back: the node, and what it holds, placed where it lay at the
 *  press, relative to its container, which the drag did not move. */
function takeBack(context: Context, dragged: Dragged): void {
  const origin = originOf(context, dragged.own);
  context.bridge.place(dragged.slot, origin.x + dragged.x, origin.y + dragged.y);
  context.store.getState().positionsMoved();
}

/** Ends the drag of `dragged` released at the screen point `at`, none outside the canvas: within
 *  its own container a move recorded as one, else the drop handed to `moveInto`, and the drag
 *  taken back where it moved nothing, unless a change told during the veto's call took the node
 *  (`taken`). An error of the veto is thrown on once the drag is taken back. */
function dropped(
  context: Context,
  dragged: Dragged,
  at: { x: number; y: number } | undefined,
  taken: (state: GraphState) => boolean,
): void {
  const { store, moveInto } = context;
  const container = targetOf(context, dragged, at);
  if (container === dragged.own) {
    store.getState().nodeMoved(dragged.id, dragged.own);
    return;
  }
  let [moved, gone] = [false, false];
  const unsubscribe = store.subscribe((state, previous) => {
    if (state.change !== previous.change && taken(state)) gone = true;
  });
  try {
    moved = moveInto({ node: dragged.id, container });
  } finally {
    unsubscribe();
    if (!moved && !gone) takeBack(context, dragged);
  }
}

/** A click on the element of the node `id` in `slot` under the release, asked anew since the host
 *  may have changed the node's content when it heard of the selection; none off the node pressed
 *  or off its elements. */
function clickOn({ store, click, hitAt }: Context, slot: number, id: string) {
  return (x: number, y: number) => {
    const under = hitAt(x, y);
    if (under.kind !== "node" || under.slot !== slot || !under.element) return;
    if (store.getState().nodes[slot]?.id === id) click({ node: id, ...under.element });
  };
}

/** Whether a border node sits at `one` and at `other` alike, side and offset. */
function samePlace(one: BorderPlace | undefined, other: BorderPlace | undefined): boolean {
  return one?.side === other?.side && one?.offset === other?.offset;
}

/** The companions of the leader pressed at `pressed`, each with its identifier and its place at
 *  the press, and the difference of its offset from the leader's by identifier, which every move
 *  of the drag keeps (ARCH-border-nodes-and-companions, *Leader moves*). */
function companionsAt({ store, bridge }: Context, pressed: BorderPlace | undefined) {
  const companions = (pressed?.companions ?? []).map((slot) => ({
    slot,
    id: store.getState().nodes[slot]!.id,
    place: bridge.borderOf(slot),
  }));
  const gaps = new Map(companions.map(({ id, place }) => [id, place!.offset - pressed!.offset]));
  return { companions, gaps };
}

/** The differences of offsets a move of the leader in `slot` hands the engine, in the order the
 *  engine holds its companions now, which it pairs them in: each companion's from the press, by
 *  identifier, so that one the host removed mid-drag shifts no other. One the host added since
 *  joins `record` at the difference and the place it has when first seen, so that it keeps that
 *  difference and its release is told like the others' (ARCH-border-nodes-and-companions,
 *  *Leader moves*, *Companion removal*). */
function gapsNow(
  { store, bridge }: Context,
  slot: number,
  record: ReturnType<typeof companionsAt>,
) {
  const leader = bridge.borderOf(slot);
  const nodes = store.getState().nodes;
  return Float64Array.from(leader?.companions ?? [], (at) => {
    const { id } = nodes[at]!;
    const pressed = record.gaps.get(id);
    if (pressed !== undefined) return pressed;
    const place = bridge.borderOf(at)!;
    record.gaps.set(id, place.offset - leader!.offset);
    record.companions.push({ slot: at, id, place });
    return place.offset - leader!.offset;
  });
}

/** The drag of the border node `id` in `slot`, pressed at the screen point `(pressX, pressY)`: past
 *  the slop, each move slides it to the point of its node's outline nearest the pointer, its
 *  companions with it, and the release records its move once where its side or its offset is no
 *  longer what it was at the press, without a veto, and then the move of each companion whose
 *  place changed (ARCH-border-nodes-and-companions, *Drag*; API-edits-report-companion-moves). */
function borderDrag(
  context: Context,
  slot: number,
  id: string,
  pressX: number,
  pressY: number,
): Gesture {
  const { store, bridge } = context;
  const pressed = bridge.borderOf(slot);
  const record = companionsAt(context, pressed);
  let waiting = true;
  const dragging = drag(context, slot);
  const clickAt = clickOn(context, slot, id);
  const taken = takenOf(slot, id);
  return {
    grabs: true,
    move(x, y) {
      if (waiting) {
        if (Math.hypot(x - pressX, y - pressY) <= SLOP) return;
        waiting = false;
      }
      const world = toWorld(store.getState().viewport, x, y);
      // A finite point (API-shell-mistake-refused-as-shells), as `targetOf` guards it.
      if (!Number.isFinite(world.x) || !Number.isFinite(world.y)) return;
      dragging.move(() => bridge.slide(slot, world.x, world.y, gapsNow(context, slot, record)));
    },
    end(released, at) {
      dragging.end(() => {
        const held = (where: number, named: string) => store.getState().nodes[where]?.id === named;
        if (held(slot, id) && !samePlace(pressed, bridge.borderOf(slot)))
          store.getState().nodeMoved(id, null);
        for (const companion of record.companions)
          if (held(companion.slot, companion.id))
            if (!samePlace(companion.place, bridge.borderOf(companion.slot)))
              store.getState().nodeMoved(companion.id, null);
      });
      if (released && waiting && at) clickAt(at.x, at.y);
    },
    taken,
    drop() {},
  };
}

/** A drag of the node `hit` names, pressed at the screen point `(pressX, pressY)`, the node
 *  selected; none where `hit` names no node the graph holds. */
export function nodeDrag(
  context: Context,
  hit: Hit,
  pressX: number,
  pressY: number,
): Gesture | undefined {
  const { store, bridge } = context;
  const node = hit.kind === "node" ? store.getState().nodes[hit.slot] : undefined;
  if (hit.kind !== "node" || !node) return undefined;
  const { slot } = hit;
  const { id } = node;
  store.getState().select({ kind: "node", id });
  if (node.attachedTo !== undefined) return borderDrag(context, slot, id, pressX, pressY);
  let [lastX, lastY, waiting] = [pressX, pressY, true];
  let dragged: Dragged | undefined;
  const dragging = drag(context, slot);
  const clickAt = clickOn(context, slot, id);
  const taken = takenOf(slot, id);
  return {
    grabs: true,
    move(x, y) {
      if (waiting) {
        if (Math.hypot(x - pressX, y - pressY) <= SLOP) return;
        waiting = false;
      }
      const [dx, dy] = [x - lastX, y - lastY];
      [lastX, lastY] = [x, y];
      if (dx === 0 && dy === 0) return;
      const { scale } = store.getState().viewport;
      dragged ??= pressedOf(context, slot, id);
      // A finite delta (API-shell-mistake-refused-as-shells): every writer of `viewport.scale` goes
      // through `clampScale`.
      dragging.move(() => bridge.translate(new Uint32Array([slot]), dx / scale, dy / scale));
    },
    end(released, at) {
      dragging.end(() => {
        const held = store.getState().nodes[slot]?.id === id;
        if (dragged && held) dropped(context, dragged, released ? at : undefined, taken);
      });
      if (released && waiting && at) clickAt(at.x, at.y);
    },
    taken,
    drop() {},
  };
}
