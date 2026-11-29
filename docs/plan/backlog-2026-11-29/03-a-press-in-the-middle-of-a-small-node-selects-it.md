# Ticket: A press in the middle of a small node selects it instead of starting a connection

## What to build

The user selects a small node by a press in its middle, as any other node. Today a press near the
middle of a node 16 world units wide starts a connection instead, and the node is not selected.
Such nodes are a pin or an expansion node's rectangle of the UML example's activity diagram, and
an entry or exit point of its state diagram. The user selects one only by a press near a corner,
and the example's browser tests click such nodes there (`select` in
`examples/uml/e2e/activity-edit.spec.ts`, the selection helper of
`examples/uml/e2e/notation-diagram.spec.ts`). The test of the state diagram's entry and exit
points goes into `examples/uml/e2e/state-edit.spec.ts`. Ticket 12 of uml-diagrams and its review
found it.

The cause is not confirmed. REN-node-content-and-hits (*Connector*) already gives a node the middle
half of itself: within its outline a connector reaches at most a quarter of the node's extent
across its side (`connector_at` in `crates/engine/src/graph/hit.rs`, since e5b939be and 0eabef54
of 2026-11-07, before the finding). So a press in the middle of a 16-unit node lies 8 units from
its own connectors, past their reach of 4. The likely cause is the connector of another node
within 8 screen pixels: the owner whose side a border node rides, whose side's middle the press
may lie on, or a companion border node beside it, such as a pin's name, whose connectors reach the
whole 8 pixels outside its outline. `connector_at` takes of the nodes with a connector there the
one drawn on top, not the node whose outline holds the press. The session first reproduces the
press in a test of `crates/engine/src/graph/hit.rs` and names whose connector it hits.

The design choice is open, which the session settles with the human before it implements: for
instance, a connector of another node yields to the topmost node whose outline holds the press,
or only that node's connectors count inside its outline. Either revises the order of
REN-node-content-and-hits, which hits a connector before a node; the human decides whether that
takes a superseding ADR, proposed with the `propose-adr` skill.

## Acceptance criteria

- [ ] Given a node 16 by 16 riding the side of a larger node, at the middle of that side, with a
      companion border node beside it, when the user presses within the middle half of the small
      node at the near and at the middle level and releases without moving, then the small node
      is selected and no connection begins.
- [ ] Given a press within 8 screen pixels of a connector of a node and outside the outline of
      every other node, when the host lets the user connect, then a connection begins from that
      connector, as before.
- [ ] Given the UML example's pins, expansion nodes, and entry and exit points, when a browser
      test clicks the middle of each, then each is selected and the sidebar shows it; the tests
      that clicked near a corner click the middle instead.

## Read first

- Touches: `crates/engine/src/graph/hit.rs`, `packages/comb/src/interaction/gesture.ts`,
  `packages/comb/src/interaction/connect.ts`, `examples/uml/e2e/activity-edit.spec.ts`,
  `examples/uml/e2e/notation-diagram.spec.ts`, `examples/uml/e2e/state-edit.spec.ts`,
  `docs/adr/REN-node-content-and-hits.md`
- REN-node-content-and-hits (*Hit test*, *Connector*), REN-node-shapes-cover-uml (the outline),
  API-edges-dock-nodes-or-edges, ARCH-border-nodes-ride-sides.
- The seam: the tests of `connector_at` and of the order of hits in
  `crates/engine/src/graph/hit.rs`.

## Blocked by

- None (can start immediately)

## Mode

with the human: it touches `crates/engine/src/graph/`, a part the maintainer reviews, the cause is
unconfirmed, and the choice of which hit wins may revise an accepted ADR.
