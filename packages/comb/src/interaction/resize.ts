// The resize of a node by one of its resize handles (G-15): a press on a handle of the selected
// node, where it is resizable, begins it, and each move of the pointer hands the engine the drag
// from the press and the node's box then, from which the engine works out the box anew, never
// smaller than 8 a side, than the node's content, or than the boxes of the nodes that lie directly
// in it, what it holds kept where it lies in the world (API-edits-report-division-moves), and of a
// divided node the regions at the side it pulls changed (ARCH-regions-are-container-slots). The
// node and what it holds are dragged as a drag's are, so that the moving layer redraws them and the
// query is kept until the release (REN-moving-layer-moves-content). The release records once
// where the resize left the node, unless it changed no box.
import type { Hit, NodeBox } from "../bridge";
import type { GraphState } from "../store";
import { drag, takenOf } from "./drag";
import type { Context, Gesture } from "./gesture";
import { regionChanges, regionPlaces } from "./regions";

/** The box of the node in `slot` as the engine keeps it now. */
function boxOf({ bridge }: Pick<Context, "bridge">, slot: number): NodeBox {
  const { positions, sizes } = bridge.nodeBuffers();
  const at = slot * 2;
  return { x: positions[at]!, y: positions[at + 1]!, width: sizes[at]!, height: sizes[at + 1]! };
}

/** Whether the boxes `a` and `b` are the same. */
const sameBox = (a: NodeBox, b: NodeBox) =>
  a.x === b.x && a.y === b.y && a.width === b.width && a.height === b.height;

/** The identifiers of the nodes that lie directly in the node `id`, no region among them. */
function heldBy(state: GraphState, id: string): string[] {
  return state.nodes.flatMap((node) => (node?.container === id && !node.region ? [node.id] : []));
}

/** A resize of the node whose handle `hit` names, pressed at the screen point `(pressX, pressY)`;
 *  none where `hit` names no handle of a node the graph holds. */
export function resize(
  context: Context,
  hit: Hit,
  pressX: number,
  pressY: number,
): Gesture | undefined {
  const { store, bridge } = context;
  const node = hit.kind === "handle" ? store.getState().nodes[hit.slot] : undefined;
  if (hit.kind !== "handle" || !node) return undefined;
  const { slot, handle } = hit;
  const { id } = node;
  const from = boxOf(context, slot);
  // The places of its regions, which a resize of a divided node changes at the side it pulls.
  const regions = regionPlaces(bridge, slot);
  const dragging = drag(context, slot);
  return {
    grabs: false,
    move(x, y) {
      const { scale } = store.getState().viewport;
      // A finite drag (API-shell-mistake-refused-as-shells): every writer of `viewport.scale`
      // goes through `clampScale`.
      const [dx, dy] = [(x - pressX) / scale, (y - pressY) / scale];
      dragging.move(() => bridge.resizeNode(slot, handle, from, dx, dy));
    },
    end() {
      dragging.end(() => {
        const state = store.getState();
        if (state.nodes[slot]?.id !== id) return;
        const changed = regionChanges(state, bridge, regions);
        const box = boxOf(context, slot);
        // A resize back to the box it began at may still have changed a region's size: the region
        // at the side it pulled holds the extent it took on the way
        // (ARCH-regions-are-container-slots).
        if (sameBox(box, from) && changed.regions.length === 0) return;
        // A side moved at the left or the top moves every node it holds relative to it, and in a
        // divided node every node in a region whose top left corner moved.
        const shifted = box.x !== from.x || box.y !== from.y;
        const moved = [...(shifted ? heldBy(state, id) : []), ...changed.moved];
        state.nodeResized(id, moved, changed.regions);
      });
    },
    // A load, or a removal of the node, which a node that took its slot does not make good.
    taken: takenOf(slot, id),
    drop() {},
  };
}
