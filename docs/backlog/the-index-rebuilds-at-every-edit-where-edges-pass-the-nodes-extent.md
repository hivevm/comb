# The index is built again at every edit where many edges pass the extent of the nodes

- **Observed:** the index builds its extent from the boxes of the nodes alone, and its rule
  builds it again once more than an eighth of the edges, and at least 17, lie beyond that extent.
  An edge whose path passes the outermost nodes, such as a curve that overshoots them, still lies
  beyond the extent right after a rebuild. Where enough edges do, every ask of the rule builds
  the index again, at every edit, which costs a load's index work per edit. Found while writing
  the test of ticket 08 of revision-2026-11-20, a load that asks the rule at its end: 100 nodes in
  a row, and node 0 moved down and to the right, far from them, with 40 edges to the others. All
  40 edges still lay beyond the extent after the rebuild, and asking the rule again built the
  index again. The test moves node 0 up and to the left instead, where the paths stay within the
  extent. The behaviour predates that ticket.
- **Where:** `index`, `keep_index`, and `stale` in `crates/engine/src/graph/index.rs`, and the
  rule's clause of ARCH-engine-edits-nested-graph, *The spatial index*.
