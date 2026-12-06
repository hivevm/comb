# Ticket: A leader's drag pairs each gap with its own companion

## What to build

A drag of a leader keeps each companion at the difference of offsets that companion had at the
press, also where the host application removes one of the leader's companions while the drag is
in progress.

Today `borderDrag` in `packages/comb/src/interaction/node-drag.ts` reads the leader's companions
once, at the press (`companionsAt`), and hands the engine their differences of offsets (`gaps`) on
every move, in the order the press read them. The engine's `slide_kept` pairs those differences
with the leader's companions as it holds them at that move, by position (`carry` zips them; see
*Read first*). Where the host removes a companion that is not the last, every companion after it
takes the difference of the one before it, and jumps.

Evidence: the review of the whole branch of #132 (`feat/border-node-companions`) named it, and the
pull request left it under *Could not confirm*: "A leader's drag matches the differences read at
the press by index. A companion removed by the host mid-drag would shift them." No test plays it.

The ticket's first step is the failing test. Where the test passes on the code as it stands, the
premise is false: the session keeps the test, closes the ticket with the reason, and changes no
code.

The fix stays in the shell, as the drag's state between pointer events is interaction's
(ARCH-graph-in-zustand-store): each move hands the engine the differences in the order the engine
now holds the companions, read by slot from what the press recorded. The bridge's `slide` keeps
its signature.

## Acceptance criteria

- [ ] Given a pin with three companions at different offsets on one side in the metric tree's
      example, when the user drags the pin along the side and the host application removes the
      first companion between two moves, then each remaining companion ends at the pin's offset
      plus the difference it had at the press, held within the side's length, and no page error
      is raised.
- [ ] Given the same drag without a removal, when it ends, then every companion ends where it
      ends today, and the existing tests of `examples/metric-tree/e2e/border-nodes.spec.ts` pass.
- [ ] Given the fix reverted, when the first criterion's test runs, then it fails, and the pull
      request names that breakage.
- [ ] Given the release of such a drag, when Comb tells its changes, then it tells a `nodeMoved`
      only for the pin and the companions that remain and moved, as today.

## Read first

- Touches: `packages/comb/src/interaction/node-drag.ts`,
  `examples/metric-tree/e2e/border-nodes.spec.ts`
- ARCH-border-nodes-and-companions, clauses 9 *Leader moves* and 11 *Companion removal*.
- `slide_kept` and `carry` in `crates/engine/src/graph/borders.rs`, read only, for the order the
  engine pairs the differences in.
- `docs/CONVENTIONS.md`: *Host code may change the graph*, *Break the feature once, and watch its
  test fail*.
- The golden path: the test "a companion goes with its pin along the side and round the corner,
  and both are told" in `examples/metric-tree/e2e/border-nodes.spec.ts`.

## Blocked by

- None (can start immediately)

## Mode

unattended:

- A browser test decides each criterion.
- The scope is the node drag of `packages/comb/src/interaction/node-drag.ts` and one spec file. A
  wrong result costs one revert.
- It touches no protected part of DEV-implementer-and-fresh-reviewer, and it counts against that
  ADR's cap of two like any ticket.
- A wrong result shows as a failing test of `examples/metric-tree/e2e/border-nodes.spec.ts`. The
  revert undoes it. The new test, failing before the fix and passing after, proves it right.
- The stop: where the fix needs a change of the bridge's `slide` or of the engine, or the test
  still fails after two attempts at the fix, the session leaves its state here and hands off.
