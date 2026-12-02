# The edit's p95 is unmeasured since the edit gesture's check stopped asking the engine

- **Observed:** `Scene.draws` answers whether an edge is drawn from the slots the scene holds. That
  covers the query's edges layer, the moving layer, and the store's `edgeSlots`. It makes no
  `drawnEdges()` call and no scan of the store's edges inside the frames the benchmark's edit
  gesture times for Q-1. The browser test "isDrawn of an edge in an edit frame at the far level asks
  the engine for no drawn edges" pins this by a count.
  - **Before:** in the Dev Container at the fitted view at 50,010 nodes, an edge's check in an
    edit frame took a p50 of 0.4 to 0.8 ms, at most 1.3 ms.
  - **After:** at most 0.1 ms (`performance.now()` of the page, 25 rounds, two runs).
  - **A node's check** still scans every particle: a p50 of 0.2 to 0.4 ms, at most 0.9 ms.

  What is still open is a run of `bun run bench` on the maintainer's reference machine
  (PERF-benchmark-drives-host-chrome), reporting how far the edit's p95 moved beside
  `bench/baselines/13th-gen-intel-r-core-tm-i7-13700.json`. This was criterion 3 of ticket 04 of
  revision-2026-11-03, whose criteria 1 and 2 had landed. The human set it back to the backlog on
  2026-12-02, before the normalization.
- **Where:** `bench/run.ts` (`benchEdit`, `editGesture`, `frameTimes`),
  `bench/baselines/13th-gen-intel-r-core-tm-i7-13700.json`, `packages/comb/src/render/scene.ts`
  (`draws`, `edgeDrawn`).
