# PERF-load-time-counts-comb-creation: Q-2's 1 s judges the time from the call of `createComb` to the first frame

- **Status:** 🟢 accepted
- **Date:** 2026-12-06
- **Deciders:** Markus Brigl
- **Applies to:** Q-2 in `docs/SPECIFICATION.md`, the load report of `examples/metric-tree/src/main.ts` and its test in `examples/metric-tree/e2e/example.spec.ts`, `bench/run.ts`, `bench/load.ts`, `bench/compare.ts` and their tests under `bench/`, the baselines under `bench/baselines/`, the **Benchmark** part of `README.md`, and the benchmark in `docs/ARCHITECTURE.md`
- **Supersedes:** [PERF-benchmark-times-comb-creation](PERF-benchmark-times-comb-creation.md)

## Context

Q-2 asks that loading a graph of 50,000 nodes and 50,000 edges until its first frame takes at
most 1 s on the reference machine. It has been read as the load alone: `firstFrameMs`, from the
moment the example hands the graph to Comb, after `createComb` has returned, to the first frame.

[PERF-benchmark-times-comb-creation](PERF-benchmark-times-comb-creation.md) added a second
number, `fromCreateMs`: from the call of `createComb` to the same first frame. It judged that
number against the runner kind's baseline alone, kept `firstFrameMs` as Q-2's measure, and left
open whether Q-2 covers the creation of Comb. A user waits for all of that span:

- the engine's fetch and compilation;
- the fonts' metrics;
- PixiJS's application and renderer;
- the host application's building of its graph, which calls Comb with `heightOf` for each node
  and `registerIcon` for each icon;
- the load to the first frame.

On the host's Chrome (i7-13700, CPU slowed 2x) the baseline holds 591 ms from `createComb` and
421 ms for the first frame. The span has not been measured on the reference machine.

Without a decision, a change that made the creation of Comb slower by half a second stays within
Q-2, and only a baseline would see it.

## Decision

We will read Q-2's 1 s as the time from the call of `createComb` to the first frame of the graph.

- The span is the one the benchmark records as `fromCreateMs`. It includes the host
  application's building of its graph.
- Q-2's text says so. Its limit stays at 1 s.
- `bench/run.ts` prints `fromCreateMs` against Q-2's 1 s, and `firstFrameMs` against no target.
- `firstFrameMs` stays recorded, and `bench/compare.ts` judges both against the runner kind's
  baseline, as before. It is the only number a later load, without a new `createComb`, has.

**Out of scope:**

- the time before `createComb` is called, such as the download of the page's script;
- the network: the engine is fetched from the machine that serves the page, as the benchmark
  does;
- what a host application other than the example does between `createComb` and the load;
- a breakdown of the span into its parts, which a CPU profile gives where needed.

## Latitude

None.

## Alternatives considered

- **Leaving Q-2 as it was read.** The creation of Comb stays outside any target; only a baseline
  judges it, and a baseline taken after a slow change takes that change in.
- **Comb's work only:** `createComb` to its return, plus the load to the first frame, without the
  host's building in between. It needs a second mark in the example and the sum of two spans, and
  the per-node calls of `heightOf` into Comb would fall outside Q-2.
- **From navigation start.** It also times the download of the page's script, which is not
  Comb's work.
- **Dropping `firstFrameMs`.** One number fewer, but a later load would not be measured at all.
- **Raising the limit**, for example to 1.5 s, since the span now holds the engine's start. It
  loosens the goal, and the host has about 400 ms of room at 1 s.

## Sources / Prior art

- The baseline `bench/baselines/13th-gen-intel-r-core-tm-i7-13700.json`, the median of three
  runs on 5ae2a49c, recorded in pull request #141.
- The CPU profiles of the first load on the host's Chrome, recorded in pull requests #137, #138,
  and #141.
- [Navigation Timing Level 2](https://www.w3.org/TR/navigation-timing-2/) and
  [`performance.now()`](https://developer.mozilla.org/en-US/docs/Web/API/Performance/now): the
  clock the span is read from.

## Consequences

- Positive: Q-2 judges what a user waits for once `createComb` is called. A change to the
  engine's loading, the fonts, or PixiJS's start is held against the 1 s, not only against a
  baseline.
- Negative / trade-offs:
  - Q-2 is stricter. On the host it has about 400 ms of room, against about 580 ms before; on the
    reference machine it is unmeasured.
  - The span holds the example's own building of its graph, about 65 ms on the host. A change to
    the example moves Q-2's number.
  - The span holds the engine's fetch from the preview server, which is less stable than script
    time alone.
- Follow-ups:
  - A measure of the span on the reference machine.
  - [PERF-benchmark-slows-page-cpu](PERF-benchmark-slows-page-cpu.md) slows the page's CPU as a
    stand-in for the reference machine. The span now holds the engine's fetch, which that factor
    does not slow; whether its stand-in still holds for Q-2 is the human's to reconsider.

## Enforcement

- `bench/load.test.ts` cites this ADR. The report prints the time from `createComb` against
  Q-2's 1 s, and the first frame against no target.
- `bench/compare.test.ts` cites this ADR. A run whose time from `createComb` exceeds its
  baseline's by more than the margin is judged a regression. A baseline without it reports it
  unjudged.
- `examples/metric-tree/e2e/example.spec.ts` cites this ADR. It holds that the first load
  reports a time from `createComb` larger than its first frame, and a later load none.
