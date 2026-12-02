# Ticket: The round-trip graph holds every field of a node

## What to build

The test "a copy applyChange keeps from onChange alone equals, after every edit, the graph Comb
holds, field by field" in `packages/comb/src/api/changes.test.ts` decides that a host's copy built
from `onChange` equals the graph Comb holds (API-export-apply-change). It decides that only for the
fields its graph (`graph()` and `nodesMAndB()`) sets. Nothing makes a new field of `NodeData` enter
that graph.

Evidence: the field `rides` of the spec border-node-companions entered `NodeData` with ticket 01.
The store kept no `rides`, so a load lost it from the store, and `nodeAdded` of a companion told no
leader. A host's copy built with `applyChange` lost the leader. Tickets 01 to 03 were reviewed and
merged with that gap. Ticket 04 found it through the UML example, where a name the sidebar added
again lost `rides`, and fixed it in the commit `fix(comb): nodeAdded tells the leader a companion
rides`. Its hand-off says the round-trip test failed on `rides` for `load` and
`nodeAdded` as soon as its graph held a companion.

Add a list of the keys of `NodeData`, both of its variants, that the type checker holds complete,
as the list `keys` of `NodePatch` in the same file already is. A test asserts that the nodes of the
round-trip graph, taken together, set each of those keys. A field added to `NodeData` then fails
the test until the round-trip graph gives it a value, and the round trip decides it.

The graph sets neither `shape` nor `isContainer` today, so it gains a node with each. Where the
round trip then fails on one of them, that is a defect of its own: the session records it in its
hand-off and stops, rather than fix it here.

## Acceptance criteria

- [ ] Given the list of the keys of `NodeData`, when a key is added to `PlacedNodeData`,
      `BorderNodeData`, or the fields they share and the list lacks it, then the type check fails.
- [ ] Given the round-trip graph, when one of its nodes no longer sets a key of `NodeData` that no
      other node sets, such as `rides` on `bc`, then the new test fails, naming the key.
- [ ] Given the change, when `bun test` runs `packages/comb/src/api/changes.test.ts`, then every
      test passes.

## Read first

- Touches: `packages/comb/src/api/changes.test.ts`
- API-export-apply-change; the list `keys` of `NodePatch` and the test after it in the same file;
  `NodeData` in `packages/comb/src/store/index.ts`.
- `docs/CONVENTIONS.md`, *Break the feature once, and watch its test fail*: drop `rides` from `bc`
  and watch the new test fail.

## Blocked by

- None (can start immediately)

## Mode

with the human: `packages/comb/src/api/` is a part `.github/CODEOWNERS` keeps with the maintainer
(DEV-implementer-and-fresh-reviewer). The session hands off after two attempts that leave the type
check or the test red, or once the round trip fails on `shape` or `isContainer`.
