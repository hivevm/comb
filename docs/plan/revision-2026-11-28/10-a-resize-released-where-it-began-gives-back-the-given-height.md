# Ticket: A resize released where it began gives back the height the node was given at the press

## What to build

A resize the user releases on the box it began at changes nothing the host application is not
told. Today each move of the drag has the engine's resize (`Graph::resize` in
`crates/engine/src/graph/resize.rs`, through `resizeNode` in `crates/engine-wasm/src/lib.rs`) set
the node's given height to the height of its box. A release on the box it began at, with no
region's size changed, records no `nodeResized`: `end` in
`packages/comb/src/interaction/resize.ts` returns early. The engine then keeps the box's height as
the given height. For a node given no height, or one below what its content needed, that given
height differs from the one at the press, while the store's `heightGiven` and the host's copy kept
by `applyChange` hold the old one or none. A later `updateNode` whose content needs less leaves the
node at the kept height. A load of the host's copy would lay it out lower. The human decided on
2026-11-29 that the release gives back the given height the engine had at the press. Ticket 09 of
revision-2026-11-28 found this.

The fix needs two exports of the bridge crate (`crates/engine-wasm/src/lib.rs`):

- `givenHeight(slot)`, the height the node is given, or none, none for a slot that holds no node;
- `giveHeight(slot, given)`, which gives it back without touching the box, throws a `SlotError`
  for a slot that holds no node, and refuses a height that is not a finite number from 0 to the
  world's limit as a new `NumberError` kind `invalidHeight` (API-shell-mistake-refused-as-shells).

`packages/comb/src/bridge/index.ts` wraps both. `packages/comb/src/interaction/resize.ts` reads
`givenHeight` at the press and calls `giveHeight` on a release on the same box.
API-bridge-hands-node-shape-parts (accepted) says the bridge crate "exports these and no others",
and that "every export added later joins *Exports* in a commit of ADRs first". The test
`the_adr_names_every_export_of_the_bridge_crate_and_no_other` of `crates/engine-wasm/src/lib.rs`
fails on any export that clause does not list. The human decided on 2026-11-29 that the fix goes
through a superseding ADR: API-bridge-gives-height-back (proposed, commit 6fc34648) restates
API-bridge-hands-node-shape-parts with both exports, the kind, and the gesture's give-back
(*A node's given height*, *Exports*). The human accepts it before the implementation. The change
that accepts it flips API-bridge-hands-node-shape-parts to superseded, moves its index row, and
moves its citations to the successor (NUC-decisions-cite-tests §6), the export-list test's reading
of the ADR file among them.

A draft of the implementation lies in the main checkout at
`.scratch/wip-a-no-op-resize-gives-back-height.patch`, from the branch of ticket 09, untracked and
so not certain to remain. Only the export-list test failed in its targeted Rust test run. It
predates ticket 04 of backlog-2026-11-29, which replaced `boxOf(context, slot)` in
`packages/comb/src/interaction/resize.ts` by `boxAt(bridge, slot)`, so it no longer applies as it
stands. Criterion 1 states the behaviour in full without it.

**Rejected alternative: the engine remembers the given height itself, no new export.** `resizeNode`
would record, per slot and press box (`from`), the given height at the first move of a gesture,
and restore it where the box ends at `from`. Rejected:

- It is hidden gesture state in the engine.
- A record can go stale between gestures: through a load, an `updateNode` of the height, or a
  removal whose slot is reused. Each needs a rule that clears or checks it.
- The check a stale record allows still restores a wrong height when a later node happens to have
  the same slot, the same box, and the given height the last move left.

## Acceptance criteria

- [ ] Given nodes `v`, added without a height, and `g`, given a height of 10 below what its tall
      content needs, each resizable, with twins never resized, when each is resized at its bottom
      down by 40 and back to 0 and released, then no change is told. When `v`, `g`, and their twins
      then take content that needs less, the engine's heights of `v` and `g` equal their twins'.
      The copy kept by `applyChange` holds no height for `v` and the engine's for `g`. This is the
      test of the draft in `packages/comb/src/api/changes.test.ts`, "a resize released on the box
      it began at gives the node back the height it was given at the press, so that a later edit
      changes nothing the host is not told". It fails with the give-back removed (164 vs 64).
- [ ] Given a node resized by `resizeNode`, when `giveHeight` gives it back none or a height, then
      `givenHeight` answers that and the buffers hold the box as before; a height that is NaN,
      infinite, negative, or past the world's limit is refused as `NumberError` `invalidHeight` and
      changes nothing (a test of `crates/engine-wasm/src/lib.rs`).
- [ ] Given a freed node slot or one beyond the graph, when `givenHeight` and `giveHeight` are
      called on it, then the first answers none and the second throws a `SlotError` (the freed-slot
      test of `crates/engine-wasm/src/lib.rs`).
- [ ] Given the bridge, when `giveHeight` takes a height that is not finite or is negative, then
      it throws `{ kind: "invalidHeight" }` (the NumberError test of
      `packages/comb/src/bridge/bridge.test.ts`).
- [ ] Given API-bridge-gives-height-back accepted, when the export-list test runs on its
      *Exports*, then it passes with both exports named.

## Read first

- Touches: `crates/engine-wasm/src/lib.rs`, `packages/comb/src/bridge/index.ts`,
  `packages/comb/src/interaction/resize.ts`, `packages/comb/src/api/changes.test.ts`,
  `packages/comb/src/bridge/bridge.test.ts`, `docs/ARCHITECTURE.md` (the bridge's exports and
  `NumberError` kinds), `docs/adr/API-bridge-hands-node-shape-parts.md`,
  `docs/adr/API-bridge-gives-height-back.md`
- API-bridge-gives-height-back (*A node's given height*, *Exports*, *Enforcement*),
  API-shell-mistake-refused-as-shells
  (*Decision*), API-edits-report-division-moves (*Resizing*, *Delivery*), API-export-apply-change.

## Blocked by

- None (can start immediately)

## Mode

with the human: API-bridge-gives-height-back, the superseding ADR of
API-bridge-hands-node-shape-parts, is the human's to accept before the implementation. Its
ADR-only commit has landed on the ticket branch; the implementation waits for the human's go.
