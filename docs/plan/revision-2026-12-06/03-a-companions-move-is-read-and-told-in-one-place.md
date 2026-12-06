# Ticket: A companion's move is read and told in one place

## What to build

The shell reads a leader's companions and their places before a change of the leader, and tells
a `nodeMoved` for each whose place the change moved, through one pair of functions. Both the
leader's drag and `updateNode` of a leader use that pair.

Today the shell does this twice:

- `companionsOf` and `tellCompanions` in `packages/comb/src/api/editors.ts`, for `updateNode`;
- `companionsAt` and the loop in the release of `borderDrag` in
  `packages/comb/src/interaction/node-drag.ts`, for the drag, which also checks that the slot
  still holds the companion it read (`held`).

Both compare each companion's side and offset before and after through `bridge.borderOf`. The
engine already knows which companions it moved (`carry` in `crates/engine/src/graph/borders.rs`
returns them):

- for the drag, the bridge's `slide` hands them back as `moved` of its `SidePlace`, and
  `borderDrag` discards them; the drag may use that answer without changing the bridge;
- for `updateNode`, the bridge drops them. Handing them back would change the bridge's exports,
  which API-bridge-counts-index-builds lists word for word, so it needs a superseding ADR.

The session chooses, with the human, between one comparison written once for both, and the
drag's `moved` beside one comparison for `updateNode`. `moved` names the companions one move
changed, so a drag collecting it also names a companion that ended back at its place at the
press. Comb tells no `nodeMoved` for such a companion today, and must not after this ticket.

Evidence: the review of the whole branch of #132 (`feat/border-node-companions`) named the
comparison, and the pull request left it under *Could not confirm*: "The engine's `moved` is
dropped by the bridge, and TS compares places before and after instead." The smell is logic
written a second time.

The shared pair lives where both `packages/comb/src/api/` and `packages/comb/src/interaction/` may
import it, by the rows of rule 6 of `scripts/check-structure.sh`. The session names the module
it picks, and why, in the hand-off.

## Acceptance criteria

- [ ] Given the shell's sources, when they are read, then a companion's place before and after a
      change of its leader is compared in one function at most, and
      `packages/comb/src/api/editors.ts` and `packages/comb/src/interaction/node-drag.ts` do not
      each write that comparison.
- [ ] Given a leader's drag that takes a companion away and back to its place at the press,
      when the drag is released, then Comb tells no `nodeMoved` for that companion.
- [ ] Given a slot that no longer holds the companion read before the change, when the moves are
      told, then nothing is told for it, for an update and a drag alike.
- [ ] Given the tests of `examples/metric-tree/e2e/border-nodes.spec.ts` and
      `packages/comb/src/api/changes.test.ts`, when they run, then they pass unchanged.
- [ ] Given `scripts/check-structure.sh`, when it runs, then it passes.

## Read first

- Touches: `packages/comb/src/api/editors.ts`, `packages/comb/src/interaction/node-drag.ts`, and
  the module the shared functions go to
- API-edits-report-companion-moves, the clauses on `nodeMoved` of a companion;
  ARCH-border-nodes-and-companions, clause 9 *Leader moves*.
- Rule 6 of `scripts/check-structure.sh` and `docs/CONVENTIONS.md`: *A boundary between modules is
  a row of one reader*.

## Blocked by

- docs/plan/revision-2026-12-06/01-a-leaders-drag-pairs-each-gap-with-its-own-companion.md

## Mode

with the human: `packages/comb/src/api/` is a protected part of DEV-implementer-and-fresh-reviewer.
