# Four runner kinds judge neither the time from createComb nor the shaped graph

- **Observed:** Of the benchmark workflow's runner kinds, only the AMD EPYC 9V74 has, since
  2026-12-06, a baseline with the time from `createComb` and one of the shaped graph. On the AMD
  EPYC 7763, the AMD EPYC 9V45, the Intel Xeon 6975P-C, and the Intel Xeon Platinum 8573C:
  - the metric tree's baseline, of 2026-10-31, has no `fromCreateMs`, so Q-2's span is reported
    there and not judged (PERF-load-time-counts-comb-creation);
  - the shaped graph has no baseline, so the workflow reports it and does not gate it.

  The 7763 and the 9V45 passed their old baselines since uml-diagrams. The two Xeon kinds have not
  run since. Each kind takes both baselines from the median of a workflow run on `main` that lands
  on it, under the file names the workflow prints, in a pull request that says why.
- **Where:** `bench/baselines/`, `.github/workflows/benchmark.yml`.
