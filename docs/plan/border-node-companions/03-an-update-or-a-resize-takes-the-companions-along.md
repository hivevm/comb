# Ticket: An update of a leader or a resize of its node takes the companions along

## What to build

The leader's place also changes without a drag of it. When the host application updates a
leader's side or offset, or the user resizes the node the leader is attached to, each companion
takes the leader's side and keeps its difference of offsets, held within the side's length. Comb
tells each companion that moved as a `nodeMoved` after the change that moved its leader.

## Acceptance criteria

- [ ] Given a leader with a companion on the top side, when the host application calls
      `updateNode` with the leader's `side` set to the left, then the companion lies on the left
      side at the same difference, and `onChange` delivers the `nodeUpdated` and after it a
      `nodeMoved` by the host for the companion.
- [ ] Given a leader with a companion, when the host application calls `updateNode` with the
      leader's `offset`, then the companion keeps its difference, and the `nodeMoved` follows the
      `nodeUpdated`.
- [ ] Given a resizable action with a leader and a companion near the end of a side, when the user
      shrinks the action below the difference of their offsets, then the companion's offset is
      held within the side's length, and `onChange` delivers the `nodeResized` and after it a
      `nodeMoved` for each companion whose offset changed, and none for one whose offset stayed.
- [ ] Given a patch that sets `rides`, when `updateNode` is called with it, then Comb treats it as
      it treats a patch that sets `attachedTo`, which no patch sets either, the companion keeps
      its leader, and a test pins what happens.
- [ ] Given the property test of the engine's border nodes, when it moves and resizes nodes with
      companions, then after each step a move of a leader kept each companion's difference within
      the side's length.

## Read first

- Touches: `crates/engine/src/graph.rs`, `crates/engine/src/graph/borders.rs`,
  `crates/engine/src/graph/resize.rs`, `crates/engine-wasm/src/lib.rs`,
  `crates/engine-wasm/src/properties.rs`, `packages/comb/src/api/`,
  `packages/comb/src/store/index.ts`, `examples/metric-tree/e2e/border-nodes.spec.ts`
- ARCH-border-nodes-and-companions (clauses 3 and 9), API-edits-report-companion-moves (*Changes*,
  the order of a companion's `nodeMoved`; `updateNode`).
- Golden path: how a division's moves are told by the host after the `nodeUpdated`, and how a
  resize holds a border node's offset.
- Seam: the engine's property test of border nodes and the metric tree's browser test of border
  nodes.

## Blocked by

- docs/plan/border-node-companions/01-a-leaders-drag-takes-its-companion-along.md

## Mode

with the human: it touches the engine's graph, the bridge, and the public interface, protected
parts the maintainer reviews (DEV-implementer-and-fresh-reviewer).
