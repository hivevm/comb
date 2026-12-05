// The node a drag of the benchmark takes (PERF-benchmark-measures-named-graph).
import { expect, test } from "bun:test";
import { type Candidate, nodeToDrag } from "./grab";

/** A candidate `d` from the centre; a press at its centre grabs `grabbed`, itself by default,
 *  nothing where it is null. */
const near = (id: string, d: number, grabbed: string | null = id): Candidate => ({
  id,
  at: { x: d, y: 0 },
  d,
  grabbed: grabbed ?? undefined,
});

test("a drag takes the node nearest the centre where a press at its centre grabs it", () => {
  // Verifies: PERF-benchmark-measures-named-graph
  expect(nodeToDrag([near("b", 20), near("a", 10)]).id).toBe("a");
  // A node lying on top of another is still taken.
  expect(nodeToDrag([near("a", 10), near("b", 15)])).toEqual({ id: "a", at: { x: 10, y: 0 } });
});

test("a drag passes over the nearest node where a press at its centre grabs another on top", () => {
  // Verifies: PERF-benchmark-measures-named-graph
  // The small benchmark's case: an earlier drag left 51:4.2 over the centre of 51:4.0.
  const candidates = [near("51:4.0", 25, "51:4.2"), near("51:4.2", 46), near("51:4.1", 72)];
  expect(nodeToDrag(candidates).id).toBe("51:4.2");
});

test("of nodes as near, a drag takes the first, and a press that grabs none of them throws", () => {
  // Verifies: PERF-benchmark-measures-named-graph
  expect(nodeToDrag([near("a", 10), near("b", 10)]).id).toBe("a");
  expect(() => nodeToDrag([near("a", 10, null), near("b", 12, "a")])).toThrow(
    /grabs none of the 2 nodes/,
  );
});
