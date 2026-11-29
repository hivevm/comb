# onSelectionChange hands its listeners the store's own selection

- **Observed:** `listenersOf` in `packages/comb/src/api/changes.ts` tells the listeners of
  `onSelectionChange` `state.selection`, the object the store keeps, and the public type
  `Selection` is not read-only. A listener that writes into it, `selection.id = "x"`, changes the
  store's selection past every check, against the convention *Hand the host copies*. Ticket 02 of
  revision-2026-11-28 found it while it checked every delivery of `onChange` and every veto's
  arguments; the selection is no change of the graph, so that ticket left it.
- **Where:** `listenersOf` in `packages/comb/src/api/changes.ts`, `Selection` in
  `packages/comb/src/store/index.ts`, and `onSelectionChange` of `Comb` in
  `packages/comb/src/api/index.ts`.
