# PERF-benchmark-splits-frame-time: The benchmark reports how each gesture's main-thread time divides among the engine, the render layers, and PixiJS's draw

- **Status:** 🟡 proposed
- **Date:** 2026-12-04
- **Deciders:** Markus Brigl
- **Applies to:** the spans of `packages/comb/src/render/scene.ts`, the draw PixiJS times in `packages/comb/src/api/index.ts`, the split `packages/comb/src/testing.ts` hands the benchmark, `bench/run.ts` and its tests under `bench/`, and the **Benchmark** part of `README.md`

## Context

Q-1 asks for a p95 frame interval of at most 16.8 ms at 50,000 nodes and edges, and the benchmark
times the interval of each gesture as a whole. It cannot tell where a slow frame goes. Moving more
of the drawing into the engine is the next lever under consideration: the outlines of the nodes as
one mesh, as the edges already are
([REN-virtualized-nested-scene](REN-virtualized-nested-scene.md)); the glyphs of their text as quads
from the layout the engine already computes
([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)); the far level as one
instance buffer instead of a particle per node. Each of these is a large change, and which one pays
depends on where the time of a frame goes now, which nobody has measured.

A frame's work on the main thread falls into three parts:

- `Scene.render`, once per animation frame (`packages/comb/src/api/frames.ts`): the engine's query
  and buffers, then the `sync` of each layer, which sets the instructions of `Graphics`, the
  strings of `BitmapText`, and the properties of particles;
- PixiJS's draw, on its own ticker within the same frame: it tessellates the `Graphics`, lays the
  `BitmapText` out, batches, uploads, and issues the WebGL2 calls, between its `prerender` and
  `postrender` runners;
- the browser's own work, and the wait for the GPU, which no script on the page can time.

Chrome rounds `performance.now()` to 100 µs on a page that is not cross-origin isolated, and to
5 µs on one that is. The example the benchmark loads is not isolated. A span of a single call into
the engine, such as `shapeOf` of one slot, lies below that resolution; a span of a layer's whole
`sync`, summed over the hundreds of frames of a gesture, does not.

The benchmark already reads counters through `comb/testing`, `indexBuilds` among them
([API-bridge-counts-index-builds](API-bridge-counts-index-builds.md)), and the GPU work through
`work`, counted for an instance only once asked.

## Decision

We will have `comb/testing` switch on, for one instance, a timing of the spans of its frames, and
have `bun run bench` record, for each gesture, the main-thread time of each span summed over the
gesture, beside its frame intervals, as a report that no baseline judges.

- **Off until asked:** an instance times nothing until `comb/testing` switches it on; until then a
  span costs one branch on a flag. Every build of `comb` carries the spans, so the benchmark
  measures the build a host application ships.
- **The spans:** `engine`, the calls into the engine `Scene.render` makes once per render, the
  query and the buffers of the nodes; `moving`, the moving layer's draw; `nodes`, the `sync` and
  the shapes of the nodes and of the containers drawn as nodes, with the calls into the engine they
  make per slot; `particles`, the `sync` of the nodes and of the containers drawn as particles;
  `edges`, the `sync` of the edge mesh; `labels`, the `sync` of the edge labels; `overlay`, the
  `sync` of the connectors, the connection, and the handles; and `pixi`, PixiJS's draw, from its
  `prerender` to its `postrender` runner. A call into the engine made per slot is not timed alone,
  since it lies below the timer's resolution.
- **The record:** each gesture of `bench-results/latest.json` carries `split`: the milliseconds of
  each span summed over the gesture, the number of renders, and the number of PixiJS draws. The
  record names `crossOriginIsolated`, the resolution the sums were taken at. The log prints each
  span's mean per frame beside the gesture's p95.
- **No judgement:** `bench/compare.ts` reads no part of `split`; the gate of a run stays its frame
  intervals and its load against its baselines.

**Out of scope:** the GPU's time and the browser's own work, which stay the rest of the frame
interval and are not attributed; a split of PixiJS's draw by layer; a gate on any span; isolating
the example to sharpen the timer.

## Latitude

- How the spans are kept, a counter object per instance or typed arrays, needs no ADR.
- How `prerender` and `postrender` are hooked, a runner added to the renderer or a wrap of its
  render, needs no ADR, as long as it times one PixiJS draw from start to end.

## Alternatives considered

- **A Chrome trace through the DevTools protocol** — Comb stays unchanged and the GPU process shows
  in the trace; but the sampling profiler attributes time to functions statistically, the minified
  bundle needs its source maps to name a layer, and a trace of each gesture weighs megabytes.
- **Spans and a trace together** — the most to look at, and twice the code; the trace can follow
  once the spans point at a layer worth tracing.
- **A gate on the spans** — a regression would show in the layer that caused it; but the shares
  move with the browser, the GPU, and the throttle, and each would need a baseline of its kind.
- **Spans in a test-mode build only** — no flag in the host's build; but the benchmark would then
  time a build no host application runs.
- **Spans always on** — the simplest; but every frame of every host application pays for the
  timestamps.
- **PixiJS's draw split by layer, by drawing with one layer hidden at a time** (`showLayers` of
  `comb/testing`) — it would time the draw of each layer; but it times a scene other than the one
  measured, and each hidden layer costs a repetition of every gesture.
- **Timing each call into the engine** — the cleanest line between the engine and the shell; but a
  call per slot lies below the timer's resolution, and a timestamp per call would cost more than
  many of them.

## Sources / Prior art

- Chrome for Developers, "Aligning timers with cross origin isolation restrictions": from Chrome 91,
  `performance.now()` is limited to 100 µs, and to 5 µs on a cross-origin isolated page —
  <https://developer.chrome.com/blog/cross-origin-isolated-hr-timers>.
- MDN, "High precision timing": 5 µs in isolated contexts, 100 µs otherwise, and
  `crossOriginIsolated` to read which —
  <https://developer.mozilla.org/en-US/docs/Web/API/Performance_API/High_precision_timing>.
- PixiJS 8.23.0, `AbstractRenderer.d.ts`: the renderer's default runners, `prerender` and
  `postrender` among them (checked 2026-12-04).
- The frames and the scene as they stand: `packages/comb/src/api/frames.ts` and
  `Scene.render` in `packages/comb/src/render/scene.ts`.

## Consequences

- Positive: the decision which drawing to move into the engine rests on a measurement of the layer
  it would relieve, against Q-1.
- Positive: every run records the split, so a change of one layer shows in its span from the next
  run on, without a gate.
- Negative / trade-offs: the GPU's time and the browser's remain one rest; a frame bound by the GPU
  shows as a long interval with short spans, and nothing more.
- Negative / trade-offs: on the example as it is served, the sums carry the noise of a 100 µs
  timer; they are read as shares over a gesture, not as the time of one frame.
- Negative / trade-offs: the spans fix the cut of `Scene.render` into layers; moving work between
  layers moves it between spans, and a comparison across that change compares different cuts.
- Follow-ups: a cross-origin isolated example for a 5 µs timer; a trace of the span that dominates;
  the GPU's time, once a way to time it in the browsers measured exists.

## Enforcement

A browser test under `examples/metric-tree/e2e/`, citing
`Verifies: PERF-benchmark-splits-frame-time`, asserts that an instance times no span before
`comb/testing` switches it on, and that after a drag with it on, the renders and the PixiJS draws
counted are at least one each and each span's sum is finite and not negative. Tests under `bench/`,
citing it too, assert that a gesture's split is what the spans, renders, and draws summed between
two reads, that the log's line gives each span's mean per frame, and that `bench/compare.ts` judges
a run alike with and without `split`. The type checker refuses a gesture's measure in `bench/run.ts`
without `split`.

**Not mechanically decidable:** that the record names `crossOriginIsolated`; the run reads it from
the page, which only a run of the benchmark shows.
