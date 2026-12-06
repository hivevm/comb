# Q-1 and Q-2 are unmeasured on the workflow's runners since uml-diagrams

- **Observed:** The host's Chrome (i7-13700, CPU slowed 2x) has been measured and bisected since
  uml-diagrams, and given a new baseline (pull request #141). The workflow's runners have not.
  - Their baselines under `bench/baselines/` date from 2026-10-31, before uml-diagrams. A load now
    nests, divides, and places the edges at held nodes anew. The first frame on the host rose by
    about 21 % with that work, within the margin of 25 %.
  - The spatial index may rebuild at every edit, where enough edge paths lie beyond the extent of
    the nodes' boxes (`stale` and `keep_index`). The benchmark prints how often the edit and the
    drag gestures built the index (`indexBuilds` of `comb/testing`), and no run has been read for
    it.

  Run the benchmark workflow, compare each runner kind with its baseline, and read the index
  builds it prints per gesture. Where a number misses its margin, the human decides between a fix
  and a new baseline for that runner kind. This was ticket 21 of revision-2026-11-20, set back to
  the backlog by the human on 2026-12-02. The design revision of 2026-12-06 narrowed it to the
  runners.
- **Where:** `bench/`, `bench/baselines/`, `.github/workflows/benchmark.yml`,
  `crates/engine/src/graph/index.rs`.
