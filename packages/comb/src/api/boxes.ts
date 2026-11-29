// `Comb.boxOf`: the world box of a node, a border node, or a region by its identifier, as the
// engine keeps it at the call, so that a host application places a node in a region without a
// copy of how the engine lays regions out (API-host-asks-world-box).
import { boxAt, refuseIfLost, type Bridge } from "../bridge";
import type { GraphStore } from "../store";

/** A box in the world: its top-left corner and its size. */
export type WorldBox = { x: number; y: number; width: number; height: number };

/** `boxOf` on `store` and `bridge`: the box of the node or region `id` in a new object, none where
 *  the graph holds no node and no region `id` or `id` is no string; an `EngineLostError` once the
 *  engine is lost, whatever `id` is. */
export function boxesOf(store: GraphStore, bridge: Bridge): (id: string) => WorldBox | undefined {
  return (id) => {
    refuseIfLost();
    const slot = typeof id === "string" ? store.getState().slots.get(id) : undefined;
    return slot === undefined ? undefined : boxAt(bridge, slot);
  };
}
