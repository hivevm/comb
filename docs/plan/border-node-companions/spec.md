# Spec: A companion moves with the border node it rides

## Problem

The UML example draws the name of an entry or exit point, of a connection point reference, and of
a pin as a further border node beside it on the same side, and an expansion node as three border
nodes side by side. When the user slides the point, the pin, or the middle rectangle along its
owner's outline, only that border node moves. Its name, or the two outer rectangles, stay where
they stood, and the user slides each on its own. Delete removes them together only because the
example's `canDelete` knows what goes with what; a drag has no such hook.

## Solution

The host application names, on a border node, the border node it rides: its leader. Comb then
moves the companion with its leader, in the same call and the same frame:

- a drag of the leader along the outline, round a corner too, takes each companion to the
  leader's side at the difference of offsets it had;
- an update of the leader's side or offset by the host application, and a resize of the node they
  are attached to, do the same;
- a drag of a companion slides it alone along its leader's side;
- removing the leader removes its companions.

Comb tells the host application each companion's new place as a `nodeMoved` of its own, so its copy
of the graph stays equal to the engine's.

## Existing behaviour

- A border node moves with the node it is attached to and slides along its outline when dragged,
  onto another side where that one is nearer. This stays for every border node that is no
  companion. The property test of the engine's border nodes, the engine's tests of attachment, the
  bridge crate's checks of `attachedTo`, and the browser test of the metric tree's border nodes
  pin it.
- A drag of a border node tells one `nodeMoved` with its side and offset. This stays for the
  leader; each companion adds one of its own after it.
- Removing a node removes its border nodes. This stays; a leader's companions are border nodes of
  the same node and go with it as well.
- Graph data without `rides` loads as before. A host application that never names a leader sees
  no change.
- The UML example keeps its own list of what goes with a border node for its `canDelete`; it names
  each companion's leader by `rides` instead, where the engine now takes the companions along.

## Goals served

- G-17: a border node and what goes with it stay on the outline while the user drags it.
- G-20: the UML example's activity and state diagrams keep a pin's, a point's, and an expansion
  node's parts together.
- Q-1: the companions move within the leader's call, at a cost per companion, not per node.
- Q-7: graph data that names a wrong leader is refused with a typed error.

## User stories

1. As a user of the UML example, I want a pin's name to go with the pin when I slide it along the
   action, so that I need not move the name after it.
2. As a user, I want an expansion node's three rectangles to slide as one when I drag the middle
   one, so that the node keeps its shape.
3. As a user, I want a companion to go round the corner with its leader, so that a name stays
   beside its pin on the new side.
4. As a user, I want to slide a name along its pin's side on its own, so that I can move it out of
   the way of an edge.
5. As a host application developer, I want to name a companion's leader in the graph data, so that
   Comb keeps them together without my code.
6. As a host application developer, I want a `nodeMoved` for each companion that moved, so that my
   store holds every border node's place as Comb does.
7. As a host application developer, I want removing a leader to remove its companions, so that no
   name is left on its own.
8. As a host application developer, I want graph data naming a wrong leader refused, so that a
   mistake surfaces at the load and not as a stray node.

## Implementation decisions

- The engine keeps, per border node, the leader it rides, or none, and per leader its companions in
  the order they were attached.
- Every change of a leader's place goes through one step that moves its companions: the drag, the
  host application's update, and a resize of the node they are attached to.
- That step returns the companions it moved, so that the bridge, the store, and the change types
  report each.
- The companion's own drag uses the slide of a border node with its side fixed to the leader's.
- `rides` enters graph data by both paths of a load and by `addNode`, and is checked where
  `attachedTo` is; no patch sets it.
- The removal of a leader takes its companions as the removal of a node takes its border nodes.
- The human decided on 2026-12-01: the companion's place is absolute data plus `rides`; a drag of
  a companion moves it alone; companions go to the leader's new side; one `nodeMoved` per
  companion; a companion rides no companion.

## Testing decisions

- The engine's property test of border nodes gains companions and asserts their clauses after
  each step; the engine's tests of attachment gain the refusals.
- The bridge crate's checks of border nodes gain `rides`, for both paths of a load and `addNode`.
- The metric tree's browser test of border nodes gains a leader and a companion: their drag, their
  update, their resize, their removal, and the changes told.
- The UML example's browser tests drag a pin with a name and an expansion node and assert their
  parts stay together.

## Out of scope

- Chains of companions, and a companion on another side than its leader's.
- A patch that sets or clears `rides`; the bridge crate refuses it as any field a patch does not
  know.
- An expansion node whose outer rectangles cannot be dragged apart: the human accepted on
  2026-12-01 that a drag of an outer rectangle moves it alone, as any companion's.
- A companion on a node shape without straight sides beyond what the place of a border node gives.
- Selecting or deleting a leader and its companions as a group, beyond what a removal takes.

## ADR impact

- ARCH-border-nodes-and-companions and API-edits-report-companion-moves, both proposed, decide this
  work, and the human has reviewed them. They supersede ARCH-border-nodes-ride-sides and
  API-edits-report-division-moves. On their acceptance, the tests that cite the predecessors cite
  them instead.
- ARCH-engine-edits-nested-graph, ARCH-regions-are-container-slots, ARCH-graph-in-zustand-store,
  REN-virtualized-nested-scene, API-bridge-columns-keep-no-size, and API-export-apply-change bind
  the parts it touches as they stand.
- The human decided on 2026-12-01 to accept both ADRs once ticket 01 has merged; the change that
  flips their status moves the tests' citations with it.
- No new ADR is needed.
