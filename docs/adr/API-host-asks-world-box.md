# API-host-asks-world-box: The host application asks Comb the world box of a node or a region by its identifier

- **Status:** 🟡 proposed
- **Date:** 2026-11-29
- **Deciders:** Markus Brigl
- **Applies to:** the `Comb` interface in `packages/comb/src/api/`, and every host application that places nodes by the box of a node or a region, `examples/uml/src/diagram.ts` among them

## Context

A host application that drops a node from its palette into a container or a region (G-1, G-14,
G-16) has to know where that container or region lies, to find the one under the drop and to give
the node a position relative to its top left corner
([ARCH-regions-are-container-slots](ARCH-regions-are-container-slots.md), *Regions in a slot*).
Comb's interface tells a node's position and width through the graph data and `onChange`, and its
height through `heightOf` ([REN-node-content-and-hits](REN-node-content-and-hits.md)), but not the
box of a region. That box the engine derives from the box of what the region divides, the sizes
of the regions before it, and the name band of the region it lies in, 24 world units thick
(`BAND` in `crates/engine/src/graph/regions.rs`; *Division*, *Name band*).

The UML example therefore works the boxes out itself, in `Diagram.box` of
`examples/uml/src/diagram.ts` (`pathBox`, `regionBox`, `bandless`), and copies the band's
thickness as `BAND`. A change to how the engine lays out regions, or to the band, moves the
example's drops off their regions without any error. Ticket 15 of uml-diagrams hit this when its
palette dropped into the notation diagram's nested partitions. As with the heights
API-host-asks-content-height once answered and REN-node-content-and-hits answers now, the copied
rule is a public interface nobody declared.

The shell holds every slot's box already. A region takes a node slot, the shell's map from
identifiers to slots holds nodes and regions alike (*Identifiers*), and the engine keeps each
slot's world position and size in the buffers the shell reads as typed-array views
([API-bridge-hands-node-shape-parts](API-bridge-hands-node-shape-parts.md)). The resize gesture
of `packages/comb/src/interaction/resize.ts` read a slot's box from them; `boxAt` in
`packages/comb/src/bridge/index.ts` now does, for the gesture and this query alike. A query needs
no change of the engine or of what crosses the bridge. A region's box in those buffers includes
its own band; its regions and its nodes lie within it.

[REN-node-content-and-hits](REN-node-content-and-hits.md) is the model of a query a host
application asks: a method of `Comb`, refusing as every method does once the engine is lost. The
convention *Hand the host copies* of [`docs/CONVENTIONS.md`](../CONVENTIONS.md) asks that what a
method returns is a copy.

The human decided on 2026-11-29 for a query, a method of `Comb` that answers the box of a node or
a region by its identifier, over an exported constant of the band's thickness, and that it takes
this ADR first. The human decided its shape the same day: `comb.boxOf(id)` returns
`{ x, y, width, height }` or `undefined`, the world box of a node or a region by its identifier in
absolute world coordinates, a fresh object at each call, `undefined` for an identifier the graph
does not hold, and current right after an edit and inside a listener of `onChange`. On the
draft, the human also decided that a border node is answered and that a gesture's box is the one
it has given so far. After `destroy` it keeps answering as `heightOf` does, and a value that is no
string answers `undefined` without a throw. The box takes an inline type, not a named one, and
`boxOf` is the final name. The query
serves G-1, G-14, and G-16, and Q-3: a public interface fully typed, which a host application can
rely on instead of the engine's internals.

## Decision

We will give `Comb` a method
`boxOf(id: string): { x: number; y: number; width: number; height: number } | undefined` that
answers the world box of the node, border node, or region `id`, as the engine keeps it at the
call, as a new object, and `undefined` where the graph holds no node and no region `id`.

- **The box:** the top left corner in absolute world coordinates, never relative to a container,
  and the size in world units, the numbers
  the engine keeps for the slot, which the scene draws and a resize starts from. A region's box is
  the whole of it, its name band included. A node's box is its outline's box, whatever its
  node shape.
- **Any depth:** a node in a container, a region of a node, and a region within a region, to any
  depth, each by its identifier alone.
- **When it is current:** at the call. After an edit by the host application, the box after that
  edit. In a listener of `onChange`, which hears a change once the canvas holds it
  ([API-edits-report-division-moves](API-edits-report-division-moves.md)), the box after the
  change it hears, a resize of a divided node and a drag of a line between regions among them.
  During a gesture, the box the gesture has given so far.
- **A copy:** a new object at every call, which shares nothing with the store or the engine; a
  host application that writes into it changes nothing (*Hand the host copies*).
- **None:** an identifier the graph holds as neither a node nor a region, a removed one among
  them, answers `undefined`, throws nothing, and changes nothing. So does a value that is no
  string.
- **Lost and destroyed:** once the engine is lost it throws an `EngineLostError`, as `heightOf`
  does ([API-trapped-engine-is-lost](API-trapped-engine-is-lost.md)). After `destroy`, which
  frees no engine, it keeps answering from the graph the Comb held, as `heightOf` keeps
  answering.

**Out of scope:** the part of a region below its name band, and the band's thickness. A host
application with the box of each region needs neither. Also out of scope: the box of an edge or
of a label; a query by point, which `worldPointAt` and the host's own boxes answer; many boxes in
one call; a box in screen coordinates; a named type of the box, which `comb` can export later
without changing the method.

## Latitude

None.

## Alternatives considered

- **An exported constant of the band's thickness** — removes the copy of `BAND` alone. The host
  application keeps laying out regions itself, by the sizes and the rule that the last region
  takes the rest, which are the engine's rules no less than the band; a change to them still moves
  its drops without an error.
- **The box in the changes of `onChange`** — `nodeResized` and `regionsMoved` would carry the
  boxes they changed. A host application then keeps every box of a region from the changes, and
  each kind of change that moves one, a division by `updateNode` or a resize at the left among
  them, has to carry them; a load tells none.
- **Throw a `GraphDataError` for an unknown identifier**, as `updateNode` and `removeNodes` do —
  those are edits that would change nothing the host named. A query asked of an identifier the host
  application's copy still holds, while the graph no longer does, has a plain answer, none.
- **Answer only regions** — the band and the regions are what the host application cannot work
  out; but it works out a node's box only from the height `heightOf` gives and the position of
  every container above it, and a host application that asks one method for both needs neither.
- **Leave out border nodes**, as the example's `box` does — a border node takes a slot with a box
  as any node does; leaving it out is a rule the host application has to learn for nothing.
- **Name the method `worldBoxOf` or `bounds`** — `boxOf` reads beside `heightOf`, and *world*
  stands in its documentation as it does in `worldPointAt`'s.
- **Return the engine's generated type `NodeBox`** — the same fields, but a region is no node, and
  the generated types are the bridge's, which `comb` does not export.
- **A position relative to the container**, as `NodeData` gives one — a host application that
  places a node in a region subtracts the region's box from a world point, as `worldPointAt`
  answers it, so the absolute box is what it needs; a relative one it would sum up the containers
  for, which is the computation this method retires.

## Sources / Prior art

- The engine and the shell in this tree: `BAND` and the layout of regions in
  `crates/engine/src/graph/regions.rs`, the positions and sizes buffers the engine owns
  (`positions_ptr`, `sizes_ptr` in `crates/engine-wasm/src/lib.rs`), `boxAt` in
  `packages/comb/src/bridge/index.ts`, and the copy `examples/uml/src/diagram.ts` had before
  this decision.
- API-host-asks-content-height, which rejected `Comb.nodeSize(id)` for a layout that needs every
  size before the first load; this method answers a different need, the box of what the graph
  already holds.
- xyflow's `getInternalNode(id)`, which answers a node's absolute position and measured size by its
  identifier — <https://reactflow.dev/api-reference/hooks/use-react-flow>, not read for this
  draft; recalled, unverified.

## Consequences

- Positive: a host application finds the container or region under a drop and places a node in it
  without a copy of the engine's layout, and a change to the band or to how the engine divides a
  node moves no drop off its region.
- Positive: the UML example loses `pathBox`, `regionBox`, `bandless`, and `BAND`, and its box of
  a node no longer asks `heightOf`.
- Negative / trade-offs: one more method of the public interface, which every later change of the
  layout keeps; a host application that asks at 50,000 nodes asks once
  per box, each a read of the engine's buffers.
- Negative / trade-offs: the box carries the engine's `f32` numbers, so a host application that
  sums positions in `f64` itself may differ from it in the last bits far from the origin; the
  box is the one the scene draws.
- Follow-ups: the convention *Hand the host copies* can name the test of this method as the check
  of what a method returns.

## Enforcement

The tests of `packages/comb/src/api/boxes.test.ts` cite `Verifies: API-host-asks-world-box`.

- One loads a node divided side by side into named regions, one of them divided again into named
  regions, as the notation diagram's partitions. A node lies in an inner region, and a border node
  rides the divided node. The test asks `boxOf` of the node, of a region, of a region within a
  region, of the inner node, and of the border node. It asserts that each equals the box the
  engine keeps for its slot in its buffers, and checks the regions against the band's thickness.
  Another does so far from the origin, where `f32` rounds by more than a world unit.
- One resizes the divided node and drags a line between its regions, as the user does. During
  the resize, before any change is told, it asserts the box the gesture has given so far. In a
  listener of `onChange` it asks the boxes of regions and a node, and asserts those after the edit.
- One asks an identifier the graph never held, one it removed, and values that are no string. It
  asserts `undefined`, no change told, and the store as it was.
- One writes into an answer and asserts that the next answer and the engine's box stay as they
  were.
- One loses the engine through the test seam of API-trapped-engine-is-lost, in a process of its
  own, and asserts `EngineLostError` for a held identifier and an unknown one.

A browser test of `examples/metric-tree/e2e/box-of.spec.ts`, citing the same marker, asserts that
`boxOf` answers the box the canvas draws, and that after `destroy` it answers as before it. The
lost engine's browser test, `examples/metric-tree/e2e/engine-lost.spec.ts`, counts `boxOf` among
the methods that need the engine.

The browser tests of `examples/uml/e2e/notation-diagram.spec.ts` that drop into nested partitions
stay green with the example placing its drops by `boxOf`. `examples/uml/src/diagram.ts` holds no
copy of the band's thickness.
