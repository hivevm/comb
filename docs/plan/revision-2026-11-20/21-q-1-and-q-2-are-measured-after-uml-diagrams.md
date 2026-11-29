# Ticket: Q-1 and Q-2 are measured after uml-diagrams

## What to build

The spec of uml-diagrams named Q-1 and Q-2 as goals that keep holding, the benchmark's numbers
within their margins. Tickets 09 and 10 added columns to a load, labels as lists, and edges that end
on edges; their hand-offs say the benchmark was not run. A load now nests, divides, and places the
edges at held nodes anew (ticket 08 of this revision). No measure of the branch's head compares it
with the baselines.

Evidence: the hand-offs of tickets 09 and 10 of uml-diagrams, and *Could not confirm* of the pull
request of uml-diagrams: "The benchmark was not run for tickets 09 and 10, which add columns to a
load."

Run the benchmark of the metric tree on the reference machine and in the workflow at the head that
holds uml-diagrams, compare with `bench/baselines/`, and record the result. Where a number falls
outside its margin, the hand-off names the commit by bisecting the topics of uml-diagrams, and the
human decides between a fix and a new baseline.

The same run tells whether the spatial index costs at an edit. The index builds its extent from
the boxes of the nodes alone, and builds it again once more than an eighth of the edges, and at
least 17, lie beyond that extent (`stale` and `keep_index` in `crates/engine/src/graph/index.rs`,
ARCH-engine-edits-nested-graph, *The spatial index*). An edge whose path passes the outermost
nodes, such as a curve that overshoots them, still lies beyond the extent right after a rebuild.
Where enough edges do, every edit builds the index again, a load's index work per edit. The test
of ticket 08 of this revision met it: 100 nodes in a row, node 0 moved far down and to the right
with 40 edges to the others, all 40 still beyond the extent after the rebuild. The record counts
the rebuilds per edit of the benchmark's gestures, and where an edit rebuilds the index each time
at a cost the numbers show, a ticket is filed for it. The only counter of rebuilds, `builds` of
`Graph` in `crates/engine/src/graph.rs`, which `index` in `crates/engine/src/graph/index.rs`
counts up, exists only under `#[cfg(test)]`, so neither the bridge nor `bench/` sees it. Counting
the rebuilds in the benchmark makes it visible to them, a change of `crates/engine/src/graph.rs`,
`crates/engine/src/graph/`, and the bridge, parts the human reviews.

## Acceptance criteria

- [ ] Given the head that holds uml-diagrams, when the benchmark runs on the reference machine
      and in the workflow, then its record names each number against its baseline and margin.
- [ ] Given a number outside its margin, when the topics are bisected, then the hand-off names the
      commit and the cause.
- [ ] Given the benchmark's gestures, when they run, then the record says how often each edit
      builds the spatial index again and what a rebuild costs, and where an edit rebuilds it each
      time at a cost to Q-1 or Q-2, a ticket under `docs/plan/` names it.

## Read first

- Touches: `bench/`, `bench/baselines/`, `crates/engine/src/graph.rs`,
  `crates/engine/src/graph/index.rs`, `crates/engine-wasm/src/lib.rs`,
  `packages/comb/src/bridge/index.ts`
- PERF-benchmark-drives-host-chrome, PERF-benchmark-measures-named-graph; Q-1 and Q-2 of
  `docs/SPECIFICATION.md`.
- `stale`, `keep_index`, and `index` in `crates/engine/src/graph/index.rs`, for the rebuilds.
- docs/plan/revision-2026-11-07/02-the-shaped-graph-has-baselines-and-q-1-and-q-2-are-confirmed.md,
  which records the shaped graph's baselines and may run with it.

## Blocked by

- None (can start immediately)

## Mode

with the human: the reference machine is the maintainer's, a new baseline is the maintainer's
decision, and the counter of rebuilds touches `crates/engine/src/graph.rs`,
`crates/engine/src/graph/`, and the bridge, parts the maintainer reviews.
