# Q-1 and Q-2 are unmeasured since uml-diagrams

- **Observed:** Since uml-diagrams, no benchmark run has been compared with `bench/baselines/`.
  - Tickets 09 and 10 of uml-diagrams added columns to a load, labels as lists, and edges that end
    on edges, and their hand-offs say the benchmark was not run.
  - A load now nests, divides, and places the edges at held nodes anew.
  - The spatial index may rebuild at every edit, where enough edge paths lie beyond the extent of
    the nodes' boxes (`stale` and `keep_index`). Ticket 08 of revision-2026-11-20 met this with
    100 nodes and 40 edges. Its only counter, `builds`, exists under `#[cfg(test)]` alone, so
    `bench/` cannot see it.

  Run the benchmark on the maintainer's reference machine and in the workflow, and compare it
  with `bench/baselines/`. Where a number misses its margin, bisect the topics of uml-diagrams,
  and the human decides between a fix and a new baseline. Count the index's rebuilds per edit,
  which takes the counter through the bridge. This was ticket 21 of
  revision-2026-11-20, set back to the backlog by the human on 2026-12-02, before the
  normalization.
- **Where:** `bench/`, `bench/baselines/`, `crates/engine/src/graph.rs`,
  `crates/engine/src/graph/index.rs`, `crates/engine-wasm/src/lib.rs`,
  `packages/comb/src/bridge/index.ts`.
