// A companion's move, read and told in one place (ARCH-border-nodes-and-companions, *Leader
// moves*; API-edits-report-companion-moves): the places of a leader's companions before a change
// of the leader, and a `nodeMoved` for each whose place the change moved, for `updateNode` in
// `api` and the leader's drag in `interaction` alike, both of which import it.
import type { BorderPlace, Bridge } from "../bridge";
import type { By, GraphStore } from ".";

/** A companion as read before a change of its leader: its slot, its identifier, and its place. */
export interface CompanionBefore {
  readonly slot: number;
  readonly id: string;
  readonly side: BorderPlace["side"];
  readonly offset: number;
}

/** The companion in `slot`, read now: its identifier from `store` and its place from `bridge`. */
export function companionAt(store: GraphStore, bridge: Bridge, slot: number): CompanionBefore {
  const { side, offset } = bridge.borderOf(slot)!;
  return { slot, id: store.getState().nodes[slot]!.id, side, offset };
}

/** The companions of the border node in `slot`, each as read now, in the order the engine holds
 *  them; none for a node that leads none. */
export function companionsBefore(
  store: GraphStore,
  bridge: Bridge,
  slot: number,
): CompanionBefore[] {
  return [...(bridge.borderOf(slot)?.companions ?? [])].map((at) => companionAt(store, bridge, at));
}

/** Tells, by `by`, a `nodeMoved` for each of `companions`, read before a change of its leader,
 *  whose slot still holds it and whose side or offset the change left otherwise, in their order;
 *  none for one that ends where it was read, such as one a drag took away and back. */
export function tellCompanionMoves(
  store: GraphStore,
  bridge: Bridge,
  companions: readonly CompanionBefore[],
  by?: By,
): void {
  for (const { slot, id, side, offset } of companions) {
    if (store.getState().nodes[slot]?.id !== id) continue;
    const now = bridge.borderOf(slot);
    if (now && (now.side !== side || now.offset !== offset))
      store.getState().nodeMoved(id, null, by);
  }
}
