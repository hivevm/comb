# Ticket: An update of a leader keeps its companions within the world's limit

## What to build

An `updateNode` that moves a leader to another side or offset never leaves one of its companions
with a box past the world's limit. Either the engine refuses the update, as it refuses a border
node past the limit, or the companion's place cannot pass the limit where its leader's does not.
The human decides which, and which node and field a refusal names.

`update_node_in` in `crates/engine-wasm/src/graph_data/update.rs` checks the border node the patch
names against the world's limit. Since #132 the same call moves each of its companions to the
leader's new side (ARCH-border-nodes-and-companions, clause 9). A companion may be larger than its
leader, so its box may reach past the limit where the leader's does not.

Evidence: the review of the whole branch of #132 (`feat/border-node-companions`) named it, and the
pull request left it under *Could not confirm*: "`updateNode` checks only the patched border node
against the world's limit." No test plays a companion larger than its leader near the limit.

The ticket's first step reads the check in the code and writes the failing test. Where the test
passes on the code as it stands, the premise is false: the session keeps the test, closes the
ticket with the reason, and changes no code.

## Acceptance criteria

- [ ] Given a node whose right side lies on the world's limit, a pin on its top side, and a
      companion of that pin far larger than the pin, when the host application calls
      `updateNode` to move the pin to the right side, then no node's box lies past the world's
      limit afterwards, and a refusal, where the human chose one, is a `beyondWorld` naming the
      node and field the human chose, with the graph as it was.
- [ ] Given the property of divided nodes near the world's limit in
      `crates/engine-wasm/src/properties.rs`, when it runs, then it also generates leaders with
      companions and patches of their side and offset, and counts those cases with a floor, as
      *A random test counts the cases each clause rests on* asks.
- [ ] Given the fix reverted, when the first criterion's test runs, then it fails, and the pull
      request names that breakage.

## Read first

- Touches: `crates/engine-wasm/src/graph_data/update.rs`,
  `crates/engine-wasm/src/graph_data/borders.rs`, `crates/engine-wasm/src/properties.rs`,
  `crates/engine/src/graph/borders.rs`
- ARCH-border-nodes-and-companions, clauses 8 and 9; the clauses of API-bridge-counts-index-builds
  on the world's limit and `beyondWorld`.
- The golden path: the test
  `a_border_node_past_the_world_where_it_rides_is_refused_by_a_load_add_node_and_update_node` in
  `crates/engine-wasm/src/graph_data/borders.rs`.
- `docs/CONVENTIONS.md`: *A random test counts the cases each clause rests on*, *Break the feature
  once, and watch its test fail*.

## Blocked by

- None (can start immediately)

## Mode

with the human: `crates/engine-wasm/` holds the validation of graph data, a protected part of
DEV-implementer-and-fresh-reviewer, and the choice between a refusal and a held place, and what a
refusal names, is the human's. Where neither ADR decides it, the session asks whether an ADR is
due before it implements.
