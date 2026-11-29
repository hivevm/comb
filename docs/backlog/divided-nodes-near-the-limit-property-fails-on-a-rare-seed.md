# The property of divided nodes near the world's limit fails on a rare seed

- **Observed:** on 2026-11-29, `scripts/check-commits.sh main HEAD` of the branch of #122 failed
  the Cargo test
  `graph_data::properties::divided_nodes_near_the_world_s_limit_leave_every_node_within_it_after_every_accepted_call`
  once, on `c91a856a`, a commit that changed a ticket file alone. Run 46 times more at the head of
  that branch, the test passed every time. The output kept was the summary alone, so neither the
  seed nor the assertion that failed is known: a box past the limit, or one of the counts of the
  kinds of call it asserts at the end. Ticket 05 of revision-2026-11-28 had fixed the property's
  tolerance after it failed in about 1 of 30 to 80 seeds (d4902d13); the rate since is not
  measured.
- **Where:** `crates/engine-wasm/src/properties.rs`, the property at the function of that name,
  which draws 2,000 cases from a fresh seed on each run, and its `source_file` for proptest's
  regression files, which the temporary worktrees of `check-commits.sh` drop with the seed.
