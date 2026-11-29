# Ticket: A host application asks Comb where a node or a region lies

## What to build

A host application that drops a node into a region learns the region's world box from Comb, not
from a copy of the engine's layout. Today the UML example works it out itself in `Diagram.box` of
`examples/uml/src/diagram.ts` (`pathBox`, `regionBox`, `bandless`): from the sizes of the regions
before it and the content height `heightOf` gives, and, for a region within a named region, from
the thickness of that region's band, 24, which it copies as `BAND` from
`crates/engine/src/graph/regions.rs`. Comb's interface gives neither, so a change to either moves
the example's drops off their regions without any error. Ticket 15 of uml-diagrams hit this when
its palette dropped into the notation diagram's nested partitions.

The design choice is open, which the session settles with the human before it implements:

- **A query of a world box,** a method of `Comb` that answers the box of a node or a region by its
  identifier, as the engine keeps it now. The shell holds every slot's box already: a region takes
  a node slot, and `boxOf` in `packages/comb/src/interaction/resize.ts` reads a slot's box from
  `bridge.nodeBuffers()`. So the query needs no change of the engine or the bridge. It retires
  the example's whole computation, the band among it.
- **An exported constant of the band's thickness.** It removes the copy of `BAND` alone; the
  example keeps laying out regions itself.

The first covers both halves of the finding. A new method of `Comb` binds the public interface, so
the human decides whether it takes an ADR, proposed with the `propose-adr` skill.

## Acceptance criteria

- [ ] Given a node divided into named regions that hold regions of their own, as the notation
      diagram's partitions, when the host asks Comb for the world box of the node, of a region,
      and of a region within a region, then each equals the box the engine keeps for its slot.
- [ ] Given a listener of `onChange` that hears a resize of a divided node or a drag of a line
      between its regions, when it asks the box of a region, then it gets the box after the edit.
- [ ] Given an identifier the graph does not hold, when the host asks its box, then the answer
      is none and nothing changes.
- [ ] Given `examples/uml/src/diagram.ts`, when it is read, then it holds no copy of the band's
      thickness, its comment no longer names this entry, and its browser tests that drop into
      nested partitions stay green.

## Read first

- Touches: `packages/comb/src/api/index.ts`, `packages/comb/src/index.ts`,
  `packages/comb/src/interaction/resize.ts`, `packages/comb/src/store/index.ts`,
  `examples/uml/src/diagram.ts`, `examples/uml/e2e/notation-diagram.spec.ts`
- ARCH-regions-are-container-slots (*Division*, *Name band*), ARCH-graph-in-zustand-store,
  REN-node-content-and-hits (`Comb.heightOf`, the model of a query a host application asks).
- `docs/CONVENTIONS.md`: *Hand the host copies*, for what the query returns.
- The seam: the tests of `packages/comb/src/api/`, and the drops of
  `examples/uml/e2e/notation-diagram.spec.ts`.

## Blocked by

- None (can start immediately)

## Mode

with the human: the choice between a query and a constant is open, and either adds to
`packages/comb/src/api/` or `packages/comb/src/index.ts`, the public interface the maintainer
reviews.
