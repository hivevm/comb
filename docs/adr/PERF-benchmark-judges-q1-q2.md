# PERF-benchmark-judges-q1-q2: The benchmark measures a named graph, from the call of `createComb` to the first frame against Q-2, and against baselines per graph and runner kind

- **Status:** 🟢 accepted
- **Date:** 2026-12-06
- **Deciders:** Markus Brigl
- **Applies to:** Q-2 in `docs/SPECIFICATION.md`, `bench/run.ts`, `bench/compare.ts`, `bench/options.ts`, `bench/load.ts` and their tests under `bench/`, the baselines under `bench/baselines/`, `.github/workflows/benchmark.yml`, the query of the metric tree's example in `examples/metric-tree/src/`, the load report of `examples/metric-tree/src/main.ts` and its test in `examples/metric-tree/e2e/example.spec.ts`, the **Benchmark** part of `README.md`, and the benchmark in `docs/ARCHITECTURE.md`

## Context

Q-1 asks for a p95 frame interval of at most 16.8 ms while a user drags, pans, zooms, and edits
a graph of 50,000 nodes and 50,000 edges. Q-2 asks that creating Comb and loading such a graph
until its first frame takes at most 1 s. It counts from the call of `createComb`, the host
application's building of the graph included. Both are judged on the reference machine or its
stand-in ([PERF-benchmark-stands-in-on-host](PERF-benchmark-stands-in-on-host.md)).

The benchmark serves the metric tree at 50,010 nodes from the example's production build
([DEV-bun-vite-wasm-pack](DEV-bun-vite-wasm-pack.md)). `bench/compare.ts` compares the median of
runs with the baseline of the runner's kind, `bench/baselines/<kind>.json`. It refuses a run of
another size, mode, GPU, attachment, or CPU slowdown.

A user waits for the whole span from the call of `createComb` to the first frame:

- the engine's fetch and compilation, which the host application hands over as a response
  ([API-host-hands-comb-engine](API-host-hands-comb-engine.md));
- the fonts' metrics handed to the engine
  ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md));
- PixiJS's application and renderer
  ([REN-webgl2-or-canvas-fallback](REN-webgl2-or-canvas-fallback.md));
- the host application's building of its graph, which calls Comb with `heightOf` for each node and
  `registerIcon` for each icon;
- the load to the first frame.

`firstFrameMs` times only the last part. The example starts its clock as it hands the graph to
Comb, after `createComb` has returned. Two changes to the creation of Comb, bitmap fonts without
kerning (#137) and PixiJS started while the engine loads (#138), saved about 125 and 80 ms. They
moved `firstFrameMs` by noise only. `fromCreateMs` times the whole span.

Node shapes, edges docked on the outline, and loops add work per edge that the metric tree does
not exercise. Q-1 and Q-2 must hold for a graph that uses them, measured, not assumed. The forces:

- **Comparability:** a run of a shaped graph is slower or faster than one of the metric tree for
  reasons no runner explains. Compared with the metric tree's baseline, it would trip the margin or
  hide a regression. Each graph needs baselines of its own.
- **The metric tree stays the default:** its runs, its baselines, and the workflow's three runs of
  it keep their meaning.
- **The record:** a run already records whether it attached to a Chrome and by what factor it
  slowed the page's CPU. A choice of graph belongs in the same record and the same refusals.
- **The gestures:** drag, pan, zoom, and edits, at the fitted view and at each level, are measured
  on any graph of the same size. So the shaped graph keeps the metric tree's nodes, columns, and
  order. Its node shapes are taller than the metric tree's rows, which lie 110 apart: a circle is
  as high as wide, and a diamond with one title is 128 high. Kept in the metric tree's places, they
  overlap, a layout no host application draws, and a press of the benchmark lands on the wrong
  node.

The baselines today:

- The host's Chrome (i7-13700, attached, CPU slowed 2x) holds 591 ms from `createComb` and 421 ms
  to the first frame for the metric tree, and 600 ms from `createComb` for the shaped graph.
- The AMD EPYC 9V74 has both graphs' baselines with `fromCreateMs`, since 2026-12-06.
- The four other runner kinds have metric tree baselines of 2026-10-31 without `fromCreateMs`, and
  no shaped baseline. The backlog entry
  `docs/backlog/four-runner-kinds-judge-no-time-from-create-comb-nor-the-shaped-graph.md` holds
  them.
- The span has not been measured on a reference laptop.

## Decision

We will have the benchmark measure the graph a run names, against the baselines of its runner
kind and its graph. Q-2 judges the time from the call of `createComb` to the first frame.

- **Q-2's span:**
  - Q-2's 1 s judges the time from the call of `createComb` to the first frame of the graph. The
    span includes the host application's building of its graph.
  - The benchmark records the span as `fromCreateMs`.
  - Q-2's text says so. Its limit stays at 1 s.
  - `bench/run.ts` prints `fromCreateMs` against Q-2's 1 s, and `firstFrameMs` against no target.
  - The benchmark keeps recording `firstFrameMs`. It is the only number a later load, without a new
    `createComb`, has.
  - `bench/compare.ts` judges both numbers against the runner kind's baseline.
- **Naming the graph:** a run measures one of two graphs:
  - `metric-tree`, the default;
  - `shaped`, the metric tree at the same size. Its nodes take the node shapes in turn, and its
    edges dock on the outline. One node in a hundred has a loop, and no two nodes overlap.
- **Choosing:**
  - `BENCH_GRAPH` names the graph. `bench/options.ts` reads it as it reads the other variables, and
    refuses a value outside the two.
  - The run opens the example with `?graph=shaped` where it names `shaped`.
  - The example builds the shaped graph from the metric tree's copies: the same nodes and edges, in
    the same columns and order. It allows loops for that graph.
  - The example spaces the rows for the tallest node of the shaped graph. It centres each node on
    its row and its column.
  - A circle and a ringed circle are as wide as the metric tree's least node is high, 64. A bar
    keeps the node's width.
  - A content node keeps its content, and its node shape gives its height
    ([REN-node-shapes-cover-uml](REN-node-shapes-cover-uml.md)).
  - Without the query, the example loads the metric tree as before.
- **Recording:** a run records `graph` beside its size, mode, GPU, attachment, and CPU slowdown.
- **Comparing:**
  - The metric tree's baselines stay `bench/baselines/<kind>.json`. The shaped graph's are
    `bench/baselines/<kind>.shaped.json`.
  - `bench/compare.ts` compares a run with the baseline of its kind and its graph.
  - It refuses a run of another graph than the baseline's.
  - It refuses a median of runs of different graphs.
  - It refuses a run of a graph without a baseline on its kind, and names the file the baseline
    would be saved as.
- **The workflow:**
  - The **Benchmark** workflow runs each graph three times on its runner, weekly and on demand. It
    compares each median with its own baseline.
  - The shaped graph's comparison gates the workflow only where its baseline exists on the runner's
    kind.
  - Where none exists, the workflow reports the shaped graph's median and the file its baseline
    would be saved as. It then fails on the metric tree alone.
  - A shaped run that fails, rather than measures slow, fails the workflow on every kind.
  - The workflow compares the metric tree before the shaped graph runs, so the metric tree's
    comparison is reported either way.

**Out of scope:**

- other graphs, such as a UML diagram at scale or graphs of other sizes, and a benchmark of the UML
  example;
- the reference workload, which stays one per run;
- the time before `createComb` is called, such as the download of the page's script;
- the network: the engine is fetched from the machine that serves the page, as the benchmark does;
- what a host application other than the example does between `createComb` and the load;
- a breakdown of the span into its parts, which a CPU profile gives where needed.

## Latitude

None.

## Alternatives considered

The graph:

- **Every run measures both graphs** — nothing can be forgotten. But every run, local ones
  included, takes twice as long, and a run attached to a Chrome on the host blocks it twice as long.
- **The shaped graph from the UML example** — it shows node shapes where they are meant. But the
  benchmark would build and serve a second example, at a size no UML diagram has, with gestures
  that differ from the metric tree's.
- **One baseline file per kind holding both graphs** — fewer files. But the files are medians of
  runs as `bench/compare.ts` writes them, and recording a baseline would turn from saving a file
  into merging one.
- **No measurement, Q-1 and Q-2 assumed for shaped graphs** — the engine's crossing and the loops
  add work per edge that no run of the metric tree exercises.

The span of Q-2:

- **Leaving Q-2 as it was read: `firstFrameMs` its measure, `fromCreateMs` judged by the baseline
  alone** — the benchmark timed the span from `createComb` and judged it against the runner kind's
  baseline. Whether Q-2 covers the creation of Comb stayed open. It did not stand. A change that
  made the creation half a second slower stayed within Q-2, and a baseline taken after it takes
  that change in. The specification now reads Q-2 from the call of `createComb`.
- **No time from `createComb` at all** — the creation of Comb stays outside any target and any
  baseline. A change to it passes unseen, as #137 and #138 showed.
- **The span recorded only, as the frame split is**
  ([PERF-benchmark-splits-frame-time](PERF-benchmark-splits-frame-time.md)) — a regression would
  be printed and pass.
- **Comb's work only:** `createComb` to its return, plus the load to the first frame, without the
  host's building in between. It needs a second mark in the example and the sum of two spans. The
  per-node calls of `heightOf` into Comb would fall outside Q-2.
- **Both spans, with and without the host's building** — more to read and two baselines to keep,
  for a difference that is the host application's.
- **From navigation start** — it also times the download of the page's script, which is not Comb's
  work.
- **Starting `firstFrameMs` at `createComb`** — one number, but it changes what every baseline's
  first frame means.
- **Dropping `firstFrameMs`** — one number fewer, but a later load would not be measured at all.
- **Raising the limit**, for example to 1.5 s, since the span now holds the engine's start — it
  loosens the goal, and the host has about 400 ms of room at 1 s.

## Sources / Prior art

- `bench/run.ts`, `bench/compare.ts`, `bench/options.ts`, `bench/load.ts`, `bench/baselines/`, and
  `.github/workflows/benchmark.yml`.
- The baseline `bench/baselines/13th-gen-intel-r-core-tm-i7-13700.json`, the median of three runs
  on 5ae2a49c, recorded in pull request #141.
- The shaped graph's baselines of the host and the AMD EPYC 9V74, and the 9V74's metric tree
  baseline with `fromCreateMs`, recorded in pull request #147.
- The CPU profiles and timings of the first load on the host's Chrome and in the Dev Container,
  recorded in pull requests #137, #138, and #141.
- [Navigation Timing Level 2](https://www.w3.org/TR/navigation-timing-2/) and
  [`performance.now()`](https://developer.mozilla.org/en-US/docs/Web/API/Performance/now): the
  clock both spans are read from.

## Consequences

- Positive: Q-1 and Q-2 are measured for a graph of node shapes, docking, and loops. A regression
  there is seen as it is for the metric tree.
- Positive: the metric tree's runs and baselines stay valid as they are.
- Positive: Q-2 judges what a user waits for once `createComb` is called. A change to the engine's
  loading, the fonts, or PixiJS's start is held against the 1 s, not only against a baseline.
- Negative / trade-offs: the workflow runs twice as long. Every runner kind needs a second
  baseline, which the maintainer records as the first. Until it exists on a kind, the shaped graph
  is reported there, not judged.
- Negative / trade-offs: the metric tree's example has a query that only the benchmark uses.
- Negative / trade-offs: each run and each baseline holds one number more. A baseline taken before
  `fromCreateMs` has none, and the comparison reports the span unjudged until a new baseline is
  taken on that kind.
- Negative / trade-offs: Q-2 is strict. On the host it has about 400 ms of room. On the reference
  machine it is unmeasured.
- Negative / trade-offs: the span holds the example's own building of its graph, about 65 ms on the
  host. A change to the example moves Q-2's number.
- Negative / trade-offs: the span holds the engine's fetch from the preview server, which is less
  stable than script time alone.
- Follow-ups:
  - The shaped graph's baselines, and baselines with `fromCreateMs`, on the four runner kinds that
    lack them.
  - A measure of the span on the reference machine.
  - The page's CPU slowed by a factor stands in for the reference machine
    ([PERF-benchmark-stands-in-on-host](PERF-benchmark-stands-in-on-host.md)). The span holds the
    engine's fetch, which that factor does not slow. Whether the stand-in still holds for Q-2 is
    the human's to reconsider.

## Enforcement

Each test below cites this ADR with `Verifies: PERF-benchmark-judges-q1-q2`.

- **Q-2's span:**
  - `bench/load.test.ts` asserts that the report prints the time from `createComb` against Q-2's
    1 s, and the first frame against no target.
  - Tests in `bench/compare.test.ts` assert that a time from `createComb` beyond the margin of its
    baseline is a regression, whatever its size. They assert that a baseline without it reports it
    unjudged, and that the median keeps it only where every run has it.
  - `examples/metric-tree/e2e/example.spec.ts` asserts that the first load reports a time from
    `createComb` larger than its first frame and smaller than the page's life. It asserts that a
    later load reports none.
- **Choosing:** tests in `bench/options.test.ts` assert:
  - that `BENCH_GRAPH` defaults to `metric-tree`, takes `shaped`, and refuses anything else;
  - that `bench/options.ts` alone names the default graph and compares a graph with it;
  - that each derivation of the default graph omits it and names another graph;
  - that the header of `bench/run.ts` lists each variable with its ADR;
  - that a graph added to `bench/options.ts` alone fails the type checker, naming the example's
    `GraphName`.
- **The gestures:** `bench/grab.test.ts` asserts that a drag takes the drawn node nearest the
  canvas centre that a press at its centre grabs.
- **Comparing:** tests in `bench/compare.test.ts` assert:
  - that a run is compared with the baseline of its kind and graph;
  - that a run of another graph, a median of mixed graphs, and a graph without a baseline are
    refused, the last naming its file;
  - that the metric tree's median and refusals name no graph.
- **The graph:** a browser test of the metric tree's example, in
  `examples/metric-tree/e2e/shaped-graph.spec.ts`, runs on the production build. It asserts that
  `?graph=shaped` loads 50,010 nodes in the node shapes in turn. Their edges dock on the outline,
  one node in a hundred has a loop, and no two nodes overlap. It asserts that without the query the
  graph is the metric tree.
- **The workflow:** tests of `.github/workflows/benchmark.yml` in `bench/workflow.test.ts`, and a
  marker in the workflow itself, assert:
  - that the metric tree's comparison fails on every refusal;
  - that the shaped graph's comparison passes where its kind has no baseline, and reports its
    median;
  - that the workflow compares the metric tree before the shaped graph runs, whose steps run
    whether that comparison passes or not.
