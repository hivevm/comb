# Ticket: Comb exports the function that applies a change to the host's copy of the graph

## What to build

A host application that keeps its own copy of the graph from `onChange` calls one function Comb
exports, `applyChange(graph, change)`, and its copy follows what Comb took, for every kind of
`GraphChange`. Both examples keep such a copy today and write the same code for it twice:
`patched` and the table `MIRROR` in `examples/metric-tree/src/main.ts` and
`examples/uml/src/diagram.ts`. They call the export instead, each keeping only its own records
beside the graph, such as the UML example's kinds and classifiers.

This implements the proposed ADR
[API-export-apply-change](../../adr/API-export-apply-change.md), so that the human can accept it.
The ADR was written on 2026-11-07. Its *Context* and *Decision* cite
API-edits-report-nested-changes, which API-edits-report-division-moves has since superseded. The
session first reads the ADR against the change types of `packages/comb/src/api/changes.ts` and
the superseding ADR. It revises the proposed ADR where the kinds, the fields, or the citations
moved, in an ADR-only commit before any code, and hands that revision to the human before
implementing against it.

## Acceptance criteria

- [ ] Given a copy of the graph kept by `applyChange` from `onChange` alone, its graph built by a
      load of an empty graph and the host's `addNode` and `addEdge`, when the host and the user
      make an edit of every kind of `GraphChange`, the edits the *Enforcement* of the ADR lists
      among them, then after each edit the copy equals the graph Comb holds, field by field, each
      node's width and height as the engine holds them. A `loaded` leaves the copy as it was.
- [ ] Given a change that names a node, a region, an edge, or a label the copy does not hold, when
      `applyChange` applies it, then the copy is left as it was.
- [ ] Given a change applied by `applyChange`, when the host mutates its copy afterwards, then
      nothing Comb holds and nothing the change holds changes: the copy shares no object with the
      store (*Hand the host copies*) nor with the change, which every listener is handed.
- [ ] Given the changes a Comb told, recorded, when they are replayed by `applyChange` on a fresh
      copy with no store and no engine alive, then the copy is the one kept while the Comb ran.
- [ ] Given both examples, when their copies are read, then neither defines `patched` or
      `MIRROR`'s handlers for the graph any more; each calls `applyChange` and keeps only its own
      records, and its end-to-end tests stay green.

## Read first

- Touches: `packages/comb/src/index.ts`, `packages/comb/src/api/index.ts`,
  `packages/comb/src/api/changes.ts`, `packages/comb/src/api/changes.test.ts`,
  `packages/comb/src/api/graph-change.test.ts`, `examples/metric-tree/src/main.ts`,
  `examples/uml/src/diagram.ts`, `docs/adr/API-export-apply-change.md`, `docs/CONVENTIONS.md`
  (only the entry *A host application's copy follows what Comb took*), `docs/ARCHITECTURE.md`
  (the part of `api` and the metric-tree example's copy)
- [API-export-apply-change](../../adr/API-export-apply-change.md) in full, and
  [API-edits-report-division-moves](../../adr/API-edits-report-division-moves.md) for the kinds
  and fields of `GraphChange` in force.
- `docs/CONVENTIONS.md`: *Hand the host copies* and *A host application's copy follows what Comb
  took*.
- The test that no delivery to the host shares an object with the store, landed by ticket 02 of
  revision-2026-11-28, as the seam for criterion 3.

## Blocked by

- None (can start immediately)

## Mode

with the human: the proposed ADR may need a revision before the implementation, which the human
reviews, and the change adds an export to `packages/comb/src/index.ts`, a part the human reviews.
