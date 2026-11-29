# Ticket: onSelectionChange hands its listeners a copy of the selection

## What to build

A host application that writes into the selection `onSelectionChange` hands it changes nothing
Comb holds. Today `listenersOf` in `packages/comb/src/api/changes.ts` tells the listeners
`state.selection`, the object the store keeps. The store's field is typed
`readonly selection: Readonly<Selection>` in `packages/comb/src/store/index.ts`, but the
listener's parameter in `onSelectionChange` of `packages/comb/src/api/index.ts` drops the
`Readonly` and takes the plain `Selection`, which is not read-only. A listener that writes
`selection.id = "x"` changes the store's selection past every check, against the convention
*Hand the host copies*.
Ticket 02 of revision-2026-11-28 found it while it checked every delivery of `onChange` and every
veto's arguments, and left it, since the selection is no change of the graph.

`listenersOf` tells the listeners a copy of the selection, made once per delivery. Every listener
hears the same copy, as every listener of `onChange` hears the same delivery, by the human's
decision of 2026-11-28 (ticket 02 of revision-2026-11-28). The proposal is to type what a
listener hears `Readonly<Selection>`, as the deliveries of `onChange` are typed `Readonly`, so
that the type checker refuses the write as well. The test of ticket 02 of revision-2026-11-28
that walks each delivery for objects the store keeps takes the selection in as well.

## Acceptance criteria

- [ ] Given a listener of `onSelectionChange` that writes `selection.id = "x"` into what it
      hears, when the user selects a node, then the store's selection still names that node, and
      a selection the user makes after it is delivered and highlighted as before.
- [ ] Given a selection of a node and of an edge, when `onSelectionChange` delivers it, then the
      delivered object is not the object `state.selection` of the store holds (`!==`).
- [ ] Given a selection cleared, when `onSelectionChange` delivers it, then its listeners hear
      `null`, as before.
- [ ] Given the copy reverted in `listenersOf`, when the tests of the first two criteria run,
      then they fail.
- [ ] Given the listener's parameter typed `Readonly<Selection>`, when a test writes into it
      under `// @ts-expect-error`, then the type check passes; that is, the write is refused.

## Read first

- Touches: `packages/comb/src/api/changes.ts`, `packages/comb/src/api/changes.test.ts`,
  `packages/comb/src/api/index.ts`, `packages/comb/src/store/index.ts`
- API-edits-report-division-moves (*Delivery*), ARCH-graph-in-zustand-store.
- `docs/CONVENTIONS.md`: *Hand the host copies*, *Break the feature once, and watch its test
  fail*.
- The seam: the test of `packages/comb/src/api/changes.test.ts` that walks every delivery of
  `onChange` and every veto's arguments for an object the store keeps.
- `applyChange` in `packages/comb/src/api/changes.ts`, landed by ticket 07 of
  revision-2026-11-28, which copies each change it applies; the selection is not among them.

## Blocked by

- None (can start immediately)

## Mode

with the human: it touches `packages/comb/src/api/`, the public interface the maintainer reviews,
and the `Readonly` type of the listener's parameter changes what a host application compiles
against, which is the maintainer's call.
