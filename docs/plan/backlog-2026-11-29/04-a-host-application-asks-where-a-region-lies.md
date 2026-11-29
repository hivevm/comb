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

The human decided on 2026-11-29 for a query, `Comb.boxOf(id)`, over an exported constant of the
band's thickness, and that it takes an ADR first: API-host-asks-world-box, proposed. It answers
the box of a node, a border node, or a region by its identifier, as the engine keeps it now. The
shell holds every slot's box already: a region takes a node slot, and `boxOf` in
`packages/comb/src/interaction/resize.ts` reads a slot's box from `bridge.nodeBuffers()`. So the
query needs no change of the engine or the bridge. It retires the example's whole computation,
the band among it.

## Acceptance criteria

- [ ] Given a node divided into named regions that hold regions of their own, as the notation
      diagram's partitions, when the host asks Comb for the world box of the node, of a region,
      of a region within a region, of a node in it, and of a border node, near the origin and far
      from it, then each equals the box the engine keeps for its slot.
- [ ] Given a listener of `onChange` that hears a resize of a divided node or a drag of a line
      between its regions, when it asks the box of a region, then it gets the box after the edit.
- [ ] Given an identifier the graph does not hold, one it removed among them, or a value that is
      no string, when the host asks its box, then the answer is `undefined` and nothing changes.
- [ ] Given an answer of `boxOf`, when the host writes into it, then the next answer and the drawn
      box stay as they were.
- [ ] Given an engine lost for the page, when the host asks a box, then `boxOf` throws an
      `EngineLostError`.
- [ ] Given `examples/uml/src/diagram.ts`, when it is read, then it holds no copy of the band's
      thickness, its comment no longer names this entry, and its browser tests that drop into
      nested partitions stay green.

## Read first

- Touches: `packages/comb/src/api/index.ts`, `packages/comb/src/index.ts`,
  `packages/comb/src/interaction/resize.ts`, `packages/comb/src/store/index.ts`,
  `examples/uml/src/diagram.ts`, `examples/uml/e2e/notation-diagram.spec.ts`
- API-host-asks-world-box (proposed), which decides the method.
- ARCH-regions-are-container-slots (*Division*, *Name band*), ARCH-graph-in-zustand-store,
  REN-node-content-and-hits (`Comb.heightOf`, the model of a query a host application asks).
- `docs/CONVENTIONS.md`: *Hand the host copies*, for what the query returns.
- The seam: the tests of `packages/comb/src/api/`, and the drops of
  `examples/uml/e2e/notation-diagram.spec.ts`.

## Blocked by

- None (can start immediately)

## Mode

with the human: implemented only once the human has reviewed API-host-asks-world-box, since it
adds to `packages/comb/src/api/` and `packages/comb/src/index.ts`, the public interface the
maintainer reviews.
