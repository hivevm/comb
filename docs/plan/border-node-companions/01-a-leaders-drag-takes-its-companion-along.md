# Ticket: A leader's drag takes its companion along

## What to build

The tracer bullet. A host application loads a border node with `rides` naming another border node
of the same node on the same side. When the user drags the leader along the outline, round a
corner too, the companion goes with it to the leader's side, at the difference of offsets it had,
in the same frame. The host application receives the leader's `nodeMoved` and then one for the
companion, each with its side and offset, and its store holds both places.

Only the load through the columns of the bridge and the leader's drag. Refusals, `addNode`, the
companion's own drag, updates, resizes, and removal follow in the next tickets.

## Acceptance criteria

- [ ] Given a load with an action, a pin on its top side, and a companion riding the pin at a
      greater offset, when the user drags the pin along the top side, then inspection shows the
      companion on the top side at the same difference of offsets, in the frame the pin moved.
- [ ] Given the same load, when the user drags the pin round the corner onto the right side, then
      the companion lies on the right side at the same difference, held within the side's length.
- [ ] Given that drag, when the pointer is released, then `onChange` delivers the pin's
      `nodeMoved` and after it one `nodeMoved` for the companion with its side and offset, both
      `by: "user"`, and the store holds the companion's new place.
- [ ] Given that drag, when the host application applies each change to its copy of the graph
      with `applyChange`, then its copy holds the places inspection shows for the pin and the
      companion.
- [ ] Given a load without `rides`, when a border node is dragged, then the changes and places are
      as before (the existing browser test of border nodes stays green).
- [ ] Given the engine's tests, when a leader slides, then a test asserts the companion's side and
      offset and that the slide returns the companion as moved.

## Read first

- Touches: `crates/engine/src/graph.rs`, `crates/engine/src/graph/borders.rs`,
  `crates/engine-wasm/src/graph_data/`, `crates/engine-wasm/src/lib.rs`,
  `packages/comb/src/bridge/`, `packages/comb/src/store/index.ts`,
  `packages/comb/src/api/changes.ts`, `packages/comb/src/interaction/node-drag.ts`,
  `examples/metric-tree/e2e/border-nodes.spec.ts`
- ARCH-border-nodes-and-companions (clauses 8 and 9), API-edits-report-companion-moves (*Changes*,
  `nodeMoved`; the fields of `NodeData`), API-bridge-columns-keep-no-size (the snapshot of a
  load and its columns), API-export-apply-change; the glossary's
  *Border node*, *Companion*, and *Leader*.
- Golden path: `attach`, `slide`, and `ride_one` of the engine's border nodes, and how
  `attachedTo` is read by the snapshot of a load and crosses its columns.
- Seam: the engine's tests of border nodes, and the metric tree's browser test of border nodes.

## Blocked by

- None (can start immediately)

## Mode

with the human: it touches the engine's graph, the bridge, and the public interface, protected
parts the maintainer reviews (DEV-implementer-and-fresh-reviewer).
