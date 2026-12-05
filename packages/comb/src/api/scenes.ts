// What the testing entry reads behind each Comb: its scene, the hit test its presses ask, the node
// of a slot, and the engine's count of index builds; not part of the public interface.
import type { Hit } from "../bridge";
import type { Scene } from "../render/scene";

export interface Inspected {
  readonly scene: Scene;
  /** What a press at a screen point of the canvas hits, as interaction answers it
   *  (REN-node-content-and-outline-hits). */
  readonly hitAt: (x: number, y: number) => Hit;
  /** The identifier of the node in `slot`, none where the slot holds no node. */
  readonly nodeId: (slot: number) => string | undefined;
  /** How often the engine built its spatial index, as the bridge reads it. */
  readonly indexBuilds: () => number;
}

export const scenes = new WeakMap<object, Inspected>();
