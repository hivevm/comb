// The node a drag of the benchmark takes (PERF-benchmark-measures-named-graph): of the drawn nodes
// nearest the canvas centre, the nearest one that a press at its centre grabs. An earlier drag may
// leave two nodes overlapping, and a press there grabs the one on top
// (REN-node-content-and-outline-hits), which may be another than the nearest.

/** A point on the page. */
export interface At {
  x: number;
  y: number;
}

/** A drawn node near the canvas centre: its identifier, its centre on the page, the distance of
 *  that centre from the canvas centre, and the node a press there grabs, none where it grabs
 *  none. */
export interface Candidate {
  id: string;
  at: At;
  d: number;
  grabbed: string | undefined;
}

/** How many of the nodes nearest the canvas centre the page asks the hit test about. */
export const CANDIDATES = 32;

/** The nearest of `candidates` that a press at its centre grabs, the first of them in their order
 *  among those as near; throws where a press grabs none of them. */
export function nodeToDrag(candidates: readonly Candidate[]): { id: string; at: At } {
  const grabbed = [...candidates].sort((a, b) => a.d - b.d).find((c) => c.grabbed === c.id);
  if (!grabbed) {
    throw new Error(`a press grabs none of the ${candidates.length} nodes nearest the centre`);
  }
  return { id: grabbed.id, at: grabbed.at };
}
