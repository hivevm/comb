# The benchmark's shaped graph has no baselines, and Q-1 and Q-2 are unconfirmed for it

- **Observed:** `BENCH_GRAPH=shaped` (PERF-benchmark-measures-named-graph) has no
  `<kind>.shaped.json` in `bench/baselines/`. The workflow's shaped step therefore passes on exit 3
  with a notice on every runner kind, and no shaped run is compared with anything. Q-1 and Q-2 for
  a graph of node shapes, outline docking, and loops are still the maintainer's to confirm on the
  reference machine (PERF-benchmark-drives-host-chrome). Two observations go with it:
  - The shaped graph's filled nodes carry no content: 57,156 texts against the metric tree's
    100,020, a figure taken before `4d8c49f5` re-laid the shaped graph. That may hide what its edge
    placement costs.
  - The workflow has not yet been seen to run both graphs within its 90 minutes.

  This was ticket 02 of revision-2026-11-07, set back to the backlog by the human on 2026-12-02,
  before the normalization.
- **Where:** `bench/baselines/`, `.github/workflows/benchmark.yml`, the **Benchmark** part of
  `README.md`.
