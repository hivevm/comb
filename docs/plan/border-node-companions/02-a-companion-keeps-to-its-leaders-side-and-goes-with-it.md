# Ticket: A companion keeps to its leader's side, is refused where it rides wrongly, and goes with its leader

## What to build

The rules of a companion beyond the leader's drag:

- graph data that names a wrong leader is refused, by both paths of a load and by `addNode`;
- the user drags a companion, and it slides alone along its leader's side, never onto another;
- removing a leader, by the user or the host application, removes its companions and the edges at
  them, and Comb names them.

## Acceptance criteria

- [ ] Given graph data with a companion whose `rides` names no node, a node that is no border node,
      a border node of another node, a border node that rides one itself, or a leader on another
      side, when it is loaded through serde, through the columns, or added by `addNode`, then each
      is refused with a `GraphDataError` naming the companion and `rides`, and the graph is as it
      was.
- [ ] Given a companion on its leader's top side, when the user drags it towards the right side,
      then it stays on the top side at the point nearest the pointer, the leader does not move,
      and `onChange` delivers one `nodeMoved` for the companion alone.
- [ ] Given a leader with a companion and an edge at the companion, when the host application
      calls `removeNodes` with the leader, then the companion and the edge go, and `nodesRemoved`
      names them.
- [ ] Given the same graph, when the user deletes the leader, then `canDelete` is asked with the
      companion and the edge among what goes, and `nodesRemoved` names them.
- [ ] Given the property test of the engine's border nodes, when it gives some border nodes
      companions, then after each step each companion lies on its leader's side, a drag of a
      companion moved no other node, and removing a leader removed its companions and their edges.

## Read first

- Touches: `crates/engine/src/graph.rs`, `crates/engine/src/graph/`,
  `crates/engine-wasm/src/graph_data/`, `crates/engine-wasm/src/properties.rs`,
  `packages/comb/src/api/`, `packages/comb/src/interaction/node-drag.ts`,
  `examples/metric-tree/e2e/border-nodes.spec.ts`
- ARCH-border-nodes-and-companions (clauses 8, 10, and 11), API-edits-report-companion-moves
  (*Validation*, `removeNodes`, `canDelete`, `nodesRemoved`); the conventions *A random test counts
  the cases each clause rests on*.
- Golden path: the refusals of `attachedTo` in the bridge crate's checks of border nodes, and the
  removal of a node's border nodes.
- Seam: the bridge crate's tests of border nodes, the engine's property test of border nodes, and
  the metric tree's browser test of border nodes.

## Blocked by

- docs/plan/border-node-companions/01-a-leaders-drag-takes-its-companion-along.md

## Mode

with the human: it touches the engine's graph, the validation of graph data in the bridge crate,
and the public interface, protected parts the maintainer reviews
(DEV-implementer-and-fresh-reviewer).
