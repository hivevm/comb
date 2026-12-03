# ARCH-border-nodes-and-companions: A border node sits on a side of the node it is attached to, at an offset along that side, and moves with it, and a companion moves with the border node it rides

- **Status:** 🟢 accepted
- **Date:** 2026-12-01
- **Deciders:** Markus Brigl
- **Applies to:** border nodes and companions in `crates/engine/src/graph.rs`, `crates/engine/src/shape.rs`, `crates/engine-wasm/`, and `packages/comb/src/store/`, their drawing in `packages/comb/src/render/`, and their drag in `packages/comb/src/interaction/`

## Context

G-17 attaches a node to the outline of another as a border node: it is drawn centred on that
outline, moves with the other node, stays on the outline while the user drags it, and takes edges
as any node does. UML 2.5.1 draws pins and activity parameter nodes on the border of an action or
an activity, expansion nodes on the border of an expansion region, and entry and exit points on
the border of a state or a state machine (G-12).

A border node is unlike a node in a container
([ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md)): the node it is attached to
need not be a container, an action with pins is none, and it sits on the outline, not inside.
Comb already names places on a node by its four sides: an edge docks at the connector of a side or
on the outline ([API-edges-dock-nodes-or-edges](API-edges-dock-nodes-or-edges.md)), and every
node shape is drawn and hit within its outline
([REN-node-shapes-cover-uml](REN-node-shapes-cover-uml.md)). The human chose a side and an offset
along it as a border node's place.

Some border nodes belong together. The UML example draws the name of an entry or exit point, of a
connection point reference, and of a pin as a further border node beside it on the same side, and
an expansion node as three border nodes side by side. These companions go with the border node
they ride, their leader, when the user drags it or the host application removes it. Delete can
learn what goes with what from the host application's `canDelete`; a drag has no such hook, so the
engine moves companions itself. How the host application names a companion, and how its moves are
reported, the public interface decides
([API-edits-report-companion-moves](API-edits-report-companion-moves.md)).

## Decision

We will place a border node by a side of the node it is attached to and an offset along that
side, derive its world position in the engine from that node's box and node shape, and move it
with that node, and with the border node it rides where it is a companion.

1. **Attachment.** A border node is a node of the graph data attached to one other node.
   - The node it is attached to is no border node.
   - A border node is no container and is not resizable.
   - It lies in the same container as the node it is attached to.
   - The user never drops it into a container.
2. **Place.** Its place is one of the four sides of the box of the node it is attached to, and an
   offset along that side.
   - The offset is in world units from the side's start, its left end or its top end.
   - Its centre lies where the line through that point at right angles to the side meets the
     node's outline.
   - Of two meeting points, its centre lies at the one nearer that side.
   - So its centre lies on the side of a rectangle, and on the curve or the edge of an ellipse or a
     diamond.
   - The engine keeps its world position from these, as it keeps the world positions of nodes in
     containers.
3. **Moves and resizes.** A move of the node it is attached to moves it in the same call.
   - A resize keeps its side and its offset.
   - The engine holds the offset within the side's length.
   - A load, an addition, and an update hold an offset within the side's length the same way.
4. **Drag.** A drag of a border node moves its place along the outline, to the point of the
   outline nearest the pointer. The place moves onto another side where that side is nearer. A
   border node never leaves the node it is attached to.
5. **Order.** A border node is drawn and hit directly after the node it is attached to.
   - This holds in the one order of nodes that
     [ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md) states.
   - A border node of a container lies above every container, as every node that is no container
     does ([REN-virtualized-nested-scene](REN-virtualized-nested-scene.md)).
6. **Edges.** An edge docks on a border node as on any node.
7. **Removal.** Removing a node removes its border nodes and every edge at them, in the same call.
8. **Companion.** A border node may ride one other border node, its leader.
   - The leader is attached to the same node as the companion.
   - The leader rides no border node.
   - The companion lies on its leader's side.
   - The engine refuses a load, an addition, or an update that breaks one of these.
9. **Leader moves.** A change of a leader's place moves each of its companions in the same call.
   - This holds for a drag and an update of the leader's side or offset.
   - A resize changes no leader's place. It holds a companion's offset within the side's length as
     clause 3 holds any, and the stored offset stays.
   - Each companion takes its leader's new side.
   - Each companion keeps the difference between its offset and its leader's offset that it had
     before the change.
   - The engine holds each companion's offset within the side's length, as clause 3 holds any.
10. **Companion drag.** A drag of a companion moves only that companion.
    - Its place moves to the point of its leader's side nearest the pointer.
    - It never leaves its leader's side. Clause 4's move onto another side does not apply to it.
    - The difference between its offset and its leader's offset changes with it.
11. **Companion removal.** Removing a leader removes its companions and every edge at them, in
    the same call.

**Out of scope:** how the host application describes a border node and a companion in its graph
data and how their moves are reported, which the public interface decides; where on a border node
an edge docks; a companion's place on a node shape without straight sides beyond what clause 2
gives.

## Latitude

None.

## Alternatives considered

- **A share of the whole outline, 0 to 1** — even for every node shape, but a border node moves
  around a corner when a resize changes the node's proportions.
- **A border node as a node in a container** — no new kind of attachment, but the node it is
  attached to would have to be a container, an action would be one only for its pins, and a node
  in a container lies inside, not on the outline.
- **Pins drawn as content of their node** — no node of their own, but an edge could not dock on a
  pin, and a pin could not be selected or dragged.
- **Border nodes that move only with the node they are attached to, without companions** — the
  first form of this decision, with clauses 1 to 7 alone. When the user slides a pin, a point, or
  an expansion node's middle rectangle along the outline, its name or its outer rectangles stay
  where they stood, since a drag has no hook such as `canDelete` that knows what goes with what.
- **A companion attached to its leader's outline** — a border node of a border node, no new
  relation, but a pin's name would sit on the pin instead of beside it, and the UML example's
  pictures would change.
- **The host application moves the companions** — the drag reports the leader's `nodeMoved`, and
  the host application updates each companion, as `canDelete` knows what goes with what. Comb
  changes least, but every host application repeats the geometry, and the companions trail the
  leader by a call.
- **Companions as content** — a pin's name as a label of the pin, an expansion node as one node of
  three cells. No companion is left, but an expansion node's outer rectangles take no edge of their
  own and the name could no longer be placed apart from the pin.
- **A drag of a companion moves the whole group** — natural for three equal rectangles, but a name
  in the way could never be moved aside.
- **Companions follow the outline round a corner** — the offset measured along the whole outline,
  so a row of rectangles bends round the corner; the human chose the leader's side.
- **Chains of companions** — a companion that leads others, such as a name of an outer rectangle;
  nothing in G-12 asks for one, and the engine would have to refuse cycles and order its moves.

## Sources / Prior art

- OMG, *Unified Modeling Language* 2.5.1, the notation of pins, activity parameter nodes,
  expansion nodes, and entry and exit points, the notation the human named for G-12 —
  <https://www.omg.org/spec/UML/2.5.1/> (not read for this decision).
- The human's answers of 2026-11-17 on the place of a border node, of 2026-12-01 on companions,
  and of 2026-12-02 on a resize keeping a companion's stored offset.
- How the UML example places companions: `nodesOf` and the name of a pin in
  `examples/uml/src/activity.ts`, beside their leader on its side at a difference of offsets.

## Consequences

- Positive: a border node stays on its side through moves and resizes, as pins in UML tools do.
- Positive: edges dock on pins and on entry and exit points as on any node.
- Positive: a pin's name and an expansion node's outer rectangles go with their leader in the same
  call and the same frame, for every host application.
- Negative / trade-offs: a border node takes a node slot and counts against the limit of a load.
- Negative / trade-offs: a move of a node costs time in its border nodes as well, and a move of a
  leader in its companions.
- Negative / trade-offs: on a node shape without straight sides, a place given by a side of the
  box is less direct than a share of the outline.
- Negative / trade-offs: a companion held within a short side may land on its leader, where a
  resize shortens the side below the difference of their offsets.
- Negative / trade-offs: a drag of an expansion node's outer rectangle moves it alone, apart from
  the middle one, as any companion's drag does; the human accepted this rather than a companion
  that cannot be dragged.

## Enforcement

Each test below cites this ADR with `Verifies: ARCH-border-nodes-and-companions`.

- A property test of `crates/engine/src/graph/borders.rs` attaches border nodes to nodes of every
  node shape, at random sides and offsets.
  - It moves and resizes those nodes and drags the border nodes.
  - After each step it asserts that each border node's centre lies on its node's outline, on its
    side, within the accuracy of Q-4.
  - It asserts that removing a node removes its border nodes and their edges.
- The same property test gives some border nodes companions. After each step it asserts the
  following:
  - each companion lies on its leader's side;
  - a move of its leader kept the difference of their offsets within the side's length;
  - a drag of a companion moved no other node;
  - removing a leader removes its companions and their edges.
- A test of the engine refuses a companion whose leader is attached to another node, rides a
  border node itself, or lies on another side.
- A browser test of `examples/metric-tree/` drags a pin of an action around the action's corner.
  - It asserts through inspection that the pin stays on the action's outline.
  - It then moves the action and asserts that the pin and the edge docked on it follow.
  - It asserts that a pin is drawn directly after its own action, and below a node added after
    that action.
  - The test of the order itself is
    [ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md)'s.
- A browser test of `examples/uml/` drags a pin with a name round its action's corner.
  - It asserts through inspection that the name lies beside it on the new side.
  - It then drags the name and asserts that the pin stayed.
