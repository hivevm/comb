// The resize of a node by one of its resize handles (G-15): a press on a handle of the selected
// node, where it is resizable, begins it, and each move of the pointer hands the engine the drag
// from the press and the node's box then, from which the engine works out the box anew, never
// smaller than 8 a side, than the node's content, or than the boxes of the nodes that lie directly
// in it, what it holds kept where it lies in the world (API-edits-report-companion-moves), and of a
// divided node the regions at the side it pulls changed (ARCH-regions-are-container-slots). The
// node and what it holds are dragged as a drag's are, so that the moving layer redraws them and the
// query is kept until the release (REN-moving-layer-follows-pinned-pixijs). The release records
// once
// where the resize left the node, unless it changed no box, when the node takes back the height
// it was given at the press (API-bridge-counts-index-builds). A patch of the node's height takes
// the gesture, as a load or a removal of the node does, and the patched height stands.
import { boxAt, type Hit, type NodeBox } from "../bridge";
import type { GraphState } from "../store";
import { drag, takenOf } from "./drag";
import type { Context, Gesture } from "./gesture";
import { regionChanges, regionPlaces } from "./regions";

/** Whether the boxes `a` and `b` are the same. */
const sameBox = (a: NodeBox, b: NodeBox) =>
  a.x === b.x && a.y === b.y && a.width === b.width && a.height === b.height;

/** Whether the last change of `state` is a patch of `updateNode` that set the height of the node
 *  `id`, which a release would otherwise give the press's height back over. */
function heightPatched(state: GraphState, id: string): boolean {
  const { change } = state;
  return change?.kind === "nodeUpdated" && change.id === id && change.fields.includes("height");
}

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
  const from = boxAt(bridge, slot);
  // The height it is given at the press, which every move of the drag gives it anew.
  const given = bridge.givenHeight(slot);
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
        const box = boxAt(bridge, slot);
        // A resize back to the box it began at may still have changed a region's size: the region
        // at the side it pulled holds the extent it took on the way
        // (ARCH-regions-are-container-slots).
        // One released on the box it began at records nothing, so the engine gives back the
        // height given at the press, which the host's copy holds or lacks as before. It throws no
        // `NumberError` (API-shell-mistake-refused-as-shells, API-bridge-counts-index-builds): the
        // box is the press's, so its `y` is too; the height read at the press is none or finite,
        // above 0, and at most that box's height; and the box's far side lies within the world,
        // where a load, a translate, and a resize each keep it.
        if (sameBox(box, from) && changed.regions.length === 0)
          return void bridge.giveHeight(slot, given);
        // A side moved at the left or the top moves every node it holds relative to it, and in a
        // divided node every node in a region whose top left corner moved.
        const shifted = box.x !== from.x || box.y !== from.y;
        const moved = [...(shifted ? heldBy(state, id) : []), ...changed.moved];
        state.nodeResized(id, moved, changed.regions);
      });
    },
    // A load, or a removal of the node, which a node that took its slot does not make good, or a
    // patch of its height (API-bridge-counts-index-builds).
    taken: (state) => takenOf(slot, id)(state) || heightPatched(state, id),
    // A load or a removal ends the drag of what it took itself; a patch of the height leaves the
    // node, so the drag's signals end here, and nothing is recorded or given back.
    drop() {
      if (heightPatched(store.getState(), id)) dragging.end(() => {});
    },
  };
}
