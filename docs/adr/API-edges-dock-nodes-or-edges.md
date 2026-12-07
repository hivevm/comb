# API-edges-dock-nodes-or-edges: An edge's end docks on a connector, on a node's outline, or on another edge, and an edge carries a list of edge labels

- **Status:** 🟢 accepted
- **Date:** 2026-11-17
- **Deciders:** Markus Brigl
- **Applies to:** the edge paths of `crates/engine/src/geometry.rs`, the point where a loop's end meets a node shape's outline in `crates/engine/src/shape.rs`, the edge records of `crates/engine/src/graph.rs`, the edge fields of `crates/engine-wasm/` and of `EdgeData` in `packages/comb/src/store/`, `CombOptions`, `addEdge`, and `updateEdge` in `packages/comb/src/api/`, the connect gesture of `packages/comb/src/interaction/`, and the connectors layer and the edge labels of `packages/comb/src/render/`

## Context

G-3 asks that dragging from a connector of one node and releasing over a compatible connector of
another, or of the same node where the host application allows loops, creates an edge, and that
released anywhere else it creates none. The glossary makes a connector the middle of one of a
node's four sides. The specification assumes that every edge joins two ends, each at a connector
of a node, on a node's outline, or at a path parameter of another edge, and that an edge may join
a node to itself ([Assumptions](../SPECIFICATION.md#assumptions)).

G-13 lets an edge dock on a node's outline, for any number of edges on one node, and accepts a
loop where the host application allows loops. A state diagram needs both: several transitions
leaving one state from different directions, and a transition from a state back to itself.
[REN-node-shapes-cover-uml](REN-node-shapes-cover-uml.md) gives the engine the point where a line
crosses a node's outline.

G-14 and G-17 let an edge join nodes at any depth, a node and its own container among them, and
dock on a border node as on any node. G-19 gives an edge several edge labels, each at its own path
parameter and label offset, lets the host application end an edge on another edge at a path
parameter of that edge, draws an edge as a lightning bolt, and ends an edge in an open arrowhead or
a hollow triangle. UML 2.5.1 needs these for the multiplicities and role names at both ends of an
association, the anchor of a comment on a relationship, the condition of an extend, the
interrupting edge of an interruptible region, and the ends of flows, transitions, includes,
extends, and generalizations (G-12).

A graph that names no side has to draw as the metric tree draws it (G-9): from the middle of the
right side of its source to the middle of the left side of its target, a cubic Bézier curve whose
control points pull horizontally out of both ends, so that an edge leaves and enters level. The
metric tree, its reference image of the edges, the benchmark, and the UML example's class and
package diagrams draw their edges by sides. A tree that flows top to bottom, or an edge back to a
node further left, needs the other sides.

The stroke ([REN-virtualized-nested-scene](REN-virtualized-nested-scene.md)) relies on three
properties of the path, not on its direction. The path is one cubic, so it lies in the hull of its
four control points, which the rectangle's chords rest on. A cubic crosses each of the four lines
of the grown rectangle at most three times, which bounds the split points at sixteen. The
arrowhead's tip is the path's end, its direction the path's tangent there. The mesh budget and
the precision far from the origin, on which Q-1 and Q-2 rest, need these properties. Q-4 asks for
the path within 0.5 px of a reference computation.

The user's connection is proposed to the host's veto
([API-edits-report-companion-moves](API-edits-report-companion-moves.md)). A loop the gesture
offers is a proposal a host's veto may never have been written for. The host application
describes what a node means, and none of its node content types a connector
([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)).

## Decision

We will let each end of an edge dock on a connector, on its node's outline, or on another edge,
and give an edge a list of edge labels.

- **Connectors:** every node has four connectors, one in the middle of each side. An end docks on
  a side's connector by default.
- **Ends:**
  - An end names a node by `source` or `target`. That node is any node at any depth, a container
    or a border node among them.
  - An end may instead name an edge by `sourceEdge` or `targetEdge`, with a path parameter
    `sourceT` or `targetT` from 0 to 1.
  - The TypeScript type of each end is a union of the two. Each end names one or the other.
  - The bridge crate refuses an end that names both, neither, or a path parameter outside the
    range.
  - The bridge crate refuses an edge that ends on any of these:
    - an edge one of whose ends lies on an edge;
    - itself;
    - an edge of its own ends.
  - Removing an edge removes every edge that ends on it, in the same call. The removal reports
    them all.
- **Graph data:**
  - `EdgeData` has `sourceSide` and `targetSide`, each one of `top`, `right`, `bottom`, `left`, or
    `outline`.
  - `api` fills in `right` and `left` where the host leaves them out, as it fills in an edge's
    colour and arrowhead. `api` fills in `top` for both of a loop, so that a loop the host adds
    without a side is drawn above its node.
  - The bridge crate refuses another value as `invalidField`, naming the field and the five
    values.
  - The engine keeps both with the edge, a byte each.
- **An end on an edge** lies at the point of that edge's path at its path parameter. Its control
  point lies on that path's normal there, on the side of the edge's other end. Its distance follows
  the rule of the path between two nodes. The end moves as that edge's path moves.
- **An end on a container toward a node it holds:**
  - This rule covers an edge between a container and a node it holds, at any depth.
  - Both ends of that edge dock on the outline.
  - The container's end lies where the line from the container's centre through the held node's
    centre, continued past it, crosses the container's outline.
  - The held node's end lies where that line crosses the held node's outline on the side of the
    container's end.
  - Each control point lies on that line between the two ends, half the distance between them
    from its own end.
  - The path therefore runs straight and stays inside the container.
  - Where the two centres coincide, the line runs to the right, along +x.
  - An end on a side docks at that side's connector, as on any node, and the path between two
    nodes holds. Where the two centres coincide, its end on the outline looks to the right.
- **The path between two nodes:**
  - With both ends on a side, the path is one cubic. It starts at the connector of the source's
    side and ends at the connector of the target's side.
  - Each control point lies on its end's outward normal. Its distance out is half the distance
    between the two ends along that normal's axis, and at least 40 world units.
  - For `right` to `left` that is the horizontal path to the bit, so every graph that names no
    side is drawn by it.
  - An end on the outline lies where the line from its node's centre towards the other node's
    centre crosses its node's outline. Its control point lies on that line, outward, at the same
    distance rule.
  - The arrowhead's tip is the target's end, on a connector or on the outline. It points along the
    path's tangent there.
- **Edge labels:**
  - `EdgeData.labels` is a list of edge labels. Each has an identifier unique within its edge, its
    text, its path parameter, its label offset, and its background colour.
  - Comb places and keeps each as G-6 says.
  - `updateEdge` sets the whole list, or clears it with `null`.
  - An edge carries at most 8 labels.
  - A label without its own background is drawn in its edge's colour as that colour stands. Comb
    tells it without one.
  - A label drag moves the one label it pressed.
- **Lightning bolt:** `EdgeData` has an optional `lightning`, off by default. Where it is on, the
  engine draws the path's middle as a zigzag of two turns across the path, 12 world units wide.
  The middle is the part between the path parameters 0.45 and 0.55. The engine draws the rest of
  the path as without it.
- **Arrowheads:**
  - `EdgeData.arrow` takes one of four values:
    - `"end"`, the filled triangle at the target, the default;
    - `"open"`, two strokes of the edge's width meeting at the target;
    - `"hollow"`, a triangle at the target drawn as its outline in the edge's colour around a
      white fill;
    - `"none"`.
  - The engine meshes each as it meshes the filled one, its tip at the target's end. The line of
    an edge with an open arrowhead runs on to the tip.
  - The bridge crate refuses another value as `invalidField`, naming the field and the four
    values.
- **Loops:**
  - `CombOptions` has `allowLoops`, off by default.
  - Where it is off, the user's connection and `addEdge` refuse an edge from a node to itself. The
    connection never counts a connector of its own source as compatible. `addEdge` refuses with
    its own kind, `selfEdge`.
  - Where it is on, `addEdge` accepts a loop. The user's connection counts the source's own
    connectors as compatible while no loop of that node exists. It never counts the connector it
    starts from, so that a press and release on one connector proposes nothing. The connection
    proposes a loop to the veto as any connection.
  - `load` accepts a loop whatever the option.
  - A loop leaves and re-enters the side its `sourceSide` names, the top where it names
    `outline`.
  - A loop starts and ends a quarter of that side's length either side of the middle, as one
    cubic. Its control points lie outward along the side's normal, as far out as the side is long
    and at least 40 world units.
  - A loop runs clockwise around the node, so that a positive label offset stands outside it. Its
    arrowhead enters the node there. Its label's path parameter 0.5 is the loop's outermost point.
  - Each end lies on the node's outline. From its point on the rectangle's side, the end moves
    inward along the side's normal until it meets the outline of the node's node shape. Its
    control point moves with it.
  - Both ends move by the same distance, so the loop keeps its form and its width. It moves inward
    as a whole, by up to a quarter of the node's height on a diamond.
  - On a rectangle and a bar the ends do not move, so their loops are the loops on the
    rectangle's side to the bit. On a rounded rectangle the ends do not move while the side is at
    least four times its corners' radius long. On a shorter side the ends meet the arc of its
    corners.
- **Compatible:**
  - The user drags a connection from a connector of a source node. A connector is compatible with
    it when it belongs to another node and no edge from the source node to that node exists in
    that direction, whatever its sides. An edge the other way does not count.
  - Where loops are allowed, a connector of the source itself is compatible as well, under the
    same rule, but for the connector the connection starts from.
  - Comb makes a connection only to a compatible connector, and only after the host's veto allows
    it ([API-edits-report-companion-moves](API-edits-report-companion-moves.md)).
  - The node the user drags from is the edge's source, the one released over its target.
  - The gesture records the sides of the two connectors. A host that wants an end on the outline
    sets it through `updateEdge`.
- **Second edges:** `addEdge` accepts a second edge between two nodes in the same direction, as
  `load` does. The rule of compatibility binds the user's gesture alone.
- **Levels:** at the far level Comb draws no connector and begins no connection. The hit test
  decides how a connector is hit, with the other hit tests
  ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)).
- **Drawing:**
  - A `connectors` layer stands in the world above the nodes and edge labels
    ([REN-virtualized-nested-scene](REN-virtualized-nested-scene.md)). It holds the four connectors
    of the node under the pointer.
  - While the user drags a connection, the layer holds those of the source and of the node under
    the pointer. It draws each compatible one apart from the others.
  - The overlay draws the connection being dragged as a line from the source's connector to the
    pointer, until the user releases it.
  - An end on the outline draws no connector of its own.

**Out of scope:**

- more than one connector per side, and connectors the host places or types;
- the user's connection to an edge, which only the host application makes;
- routing edges around nodes, orthogonal routes, and bend points;
- a loop on a corner, or several loops on one node;
- moving an edge's end to another connector or onto the outline by dragging it, which the host
  does through `updateEdge`;
- releasing a connection over a node's outline rather than over one of its connectors.

## Latitude

None.

## Alternatives considered

- **Two connectors, an output on the right and an input on the left** — the path stays horizontal
  and compatibility is "an output to an input", but a graph that flows top to bottom, or an edge
  that runs back, is drawn as a backward S-curve.
- **The nearest side, chosen anew as the nodes move** — no side to record and a path that always
  takes the short way, but an edge then jumps from side to side during a drag, and the host cannot
  persist where the user connected it.
- **Connectors typed by the host application, compatible by type** — what dataflow editors such as
  Rete.js and litegraph.js offer, but G-3 names no types, and the veto lets the host refuse what
  its model does not allow without a type system in Comb.
- **A duplicate as an edge with the same source, target, and sides** — two edges from one node to
  another in the same direction would then be possible by connecting other sides, which draws one
  relation twice; the sides are where an edge is drawn, not what it means.
- **A duplicate as any edge between the two nodes, either way** — it would refuse a cycle of two
  nodes, which a dataflow or dependency graph may hold on purpose.
- **Control points at a fixed distance, or along the line between the ends** — simpler to state,
  but a fixed distance bends short edges into loops and long ones barely, and a pull along the line
  leaves no connector square to its side, and changes the path of every edge that names no side.
- **Sides only, every end at a connector, and no loop accepted but from `load`** — the rule before
  G-13. It did not stand: several transitions leaving one state from different directions all met
  in the middle of one side, and a state diagram's transition from a state back to itself could
  not be added.
- **Anchors as entities of their own, several per node, each with an identifier** — as Eclipse
  Draw2d's `ConnectionAnchor`. They are the most general, but give an edge's end an identity the
  bridge, the store, and the changes of
  [API-edits-report-companion-moves](API-edits-report-companion-moves.md) would carry, for a need
  the outline already meets.
- **A field of its own for docking, beside the sides** — clearer to read, but it allows two fields
  that contradict each other. One value of the side, `outline`, says it once.
- **The outline as the default** — every edge of a graph that names no side would move, and with
  it the reference image, the geometry tests, and the benchmark's baselines.
- **Loops left to the veto alone, with no option** — simpler, but an existing host's veto would
  start to see proposals of loops it never had to refuse, and `addEdge`'s refusal, which callers
  rely on, would change for all.
- **A loop drawn as two cubics, or as an arc** — closer to a circle, but the mesh, the split
  points, and the budget are written for one cubic per edge.
- **One label per edge, and ends on nodes alone** — the edge before G-19. It did not stand: UML
  2.5.1 puts a multiplicity and a role name at each end of an association, and anchors a comment or
  an extend's condition on a relationship.
- **`label` kept beside a list `labels`** — no host application breaks, but two ways to say one
  thing, and every reader of labels handles both. Comb has no release that binds a host to it.
- **Ends on edges at any depth, chains of edges on edges** — every notation that anchors on an
  anchor, but the paths depend on one another in an order the engine would sort per query, and a
  cycle has to be refused anyway. UML 2.5.1 anchors comments and conditions on relationships
  between nodes, which one level holds.
- **A node at the middle of an edge for an anchor** — no new kind of end, but the node moves apart
  from the edge it stands for, and the user can select and drag it away.
- **The lightning bolt as a dash pattern** — no new field, but a dash pattern leaves gaps along the
  path and draws no turn across it.

## Sources / Prior art

- The maintainer's answers that chose sides as the default with the outline as an opt-in, and
  loops behind an option off by default (2026-11-06), and a list of edge labels in place of the one
  label (2026-11-17).
- `EdgePath::horizontal` and `EdgePath::between` in `crates/engine/src/geometry.rs`, and the
  stroke's argument of [REN-virtualized-nested-scene](REN-virtualized-nested-scene.md) (*The
  rectangle*, *Sixteen split points*) (read on 2026-10-24 and 2026-11-06).
- xyflow's `Position` of a handle, `left`, `top`, `right`, and `bottom` —
  <https://reactflow.dev/api-reference/types/position> (read 2026-10-24): the same four sides,
  there as places of a handle the application puts on a node.
- Eclipse Draw2d's `ChopboxAnchor` and `EllipseAnchor`, which end a connection where the line
  between the two figures' centres crosses the figure's bounds or ellipse. Recalled, not re-read
  for this record.
- The notation of a self transition in OMG's UML 2.5.1, chapter 14: a transition whose source and
  target are one state, drawn as a loop. Recalled, not re-read for this record.

## Consequences

- Positive: a graph that flows in any of four directions is drawn so that it reads.
- Positive: several edges dock on one node from any direction, and loops are drawn. A state
  diagram can be drawn, and an activity diagram's many edges on one action too.
- Positive: every graph that names no side, or names sides, draws by the sides' path. The
  reference image, the geometry tests, and the benchmark's baselines hold. A host sees no loop
  until it allows loops.
- Positive: the path is one cubic, so the rectangle, the sixteen split points, the mesh budget, and
  the precision far from the world's origin of
  [API-bridge-counts-index-builds](API-bridge-counts-index-builds.md) and
  [REN-virtualized-nested-scene](REN-virtualized-nested-scene.md) hold.
- Positive: the UML example anchors comments and conditions on relationships, and draws
  multiplicities at both ends of an association.
- Negative / trade-offs: an edge record carries two sides, a byte each in the engine.
- Negative / trade-offs: with the duplicate rule, a user cannot draw a second edge between two
  nodes in the same direction, even to another side; the host can, through `addEdge`.
- Negative / trade-offs: without `allowLoops`, `addEdge` refuses a loop that `load` accepts, so a
  graph loaded with one cannot be rebuilt edge by edge through `addEdge`.
- Negative / trade-offs: the host's veto is asked only at release, so a connector drawn as
  compatible during the drag may still be refused.
- Negative / trade-offs: an end on the outline is placed by the two nodes' centres, so edges
  between the same two nodes overlap. Spreading them needs a router, which is out of scope.
- Negative / trade-offs: the gesture connects connectors. A host that wants the outline sets it
  after the connection, one more `updateEdge` per connection.
- Negative / trade-offs: one loop per node through the gesture. A second loop, on another side, is
  the host's through `addEdge`.
- Follow-ups:
  - whether a node may show connectors on some sides only;
  - reconnecting an edge by dragging its end;
  - releasing a connection over a node's outline;
  - routers;
  - several loops on one node;
  - anchors on edges for notes and association classes.

## Enforcement

Each test below cites this ADR with `Verifies: API-edges-dock-nodes-or-edges`.

- **The path:**
  - Tests in `crates/engine/src/geometry.rs` cover each of the sixteen pairs of sides. They assert
    that the path starts and ends at the two connectors and leaves and enters along each side's
    normal. They assert that `right` to `left` is the horizontal path for the cases the geometry
    tests hold, edges that run backwards among them.
  - Tests assert that an end on the outline lies on the outline, on the line between the two
    centres, for each node shape and from every direction.
  - Tests assert that a loop leaves and enters the side it names, its outermost point at the
    parameter 0.5, within `f32` far from the origin.
  - Tests assert that a loop's ends lie on the outline of each node shape on each side, its
    tangent there pointing into the node. They assert that a loop on a rectangle and on a bar is
    the loop on the rectangle's side to the bit. So is a loop on a rounded rectangle whose side is
    at least four times `ROUNDED_RADIUS`.
  - The property test of the budget, `crates/engine/src/graph/budget.rs`, draws its random edges
    with random sides, `outline` and loops among them. So the assertions of
    [REN-virtualized-nested-scene](REN-virtualized-nested-scene.md) hold for every pair. It also
    `Verifies: Q-4`.
- **Graph data:**
  - The property test of the bridge crate generates the two side fields, `outline` and a value
    outside the five among them.
  - A test asserts that an edge without them is drawn from `right` to `left`.
  - Browser tests assert that `addEdge` refuses a loop without `allowLoops` and accepts one with
    it, and that `load` accepts a loop either way.
- **The gesture:**
  - Browser tests in `examples/metric-tree/e2e/` drag from a connector and release it in five
    places. They assert one edge with the dragged sides in the first and none in the others:
    - over a connector of another node;
    - over the node's own connector;
    - over a node that an edge from the source already reaches;
    - over the empty canvas;
    - at the far level.
  - Browser tests drag from a connector back onto the source. With loops allowed, they assert one
    loop proposed to the veto. Without, they assert none.

  These tests also `Verifies: G-3`.
- **Ends on edges, labels, lightning, arrowheads:**
  - A test in `crates/engine/src/graph/edges.rs` asserts that an end on an edge lies on that
    edge's path at its path parameter, within the precision of Q-4. It asserts that the end follows
    the path as its nodes move.
  - Tests in `crates/engine/src/geometry.rs` assert that an end on a container toward a node it
    holds lies on the container's outline beyond that node. They assert that a lightning bolt's
    turns lie between the path parameters 0.45 and 0.55.
  - Tests in `crates/engine/src/stroke.rs` assert that an open and a hollow arrowhead have their
    tips at the target's end within the precision of Q-4.
  - The property test of the bridge crate generates ends on edges, chains and cycles among them,
    and lists of labels.
  - Browser tests of the UML example assert that an extend's condition stays anchored on the
    extend as its use cases move. They assert that an association draws a multiplicity at each
    end.
  - Browser tests in `examples/metric-tree/e2e/` assert that removing an edge removes the edges
    that end on it and reports them. They assert that dragging one of an edge's labels moves that
    label alone and delivers `labelMoved` naming it.
