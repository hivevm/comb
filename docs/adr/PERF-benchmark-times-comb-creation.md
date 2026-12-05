# PERF-benchmark-times-comb-creation: The benchmark times the creation of Comb to its first frame, judged against its baseline alone

- **Status:** 🟡 proposed
- **Date:** 2026-12-05
- **Deciders:** Markus Brigl
- **Applies to:** the load report of `examples/metric-tree/src/main.ts`, `bench/run.ts`, `bench/compare.ts` and their tests under `bench/`, the baselines under `bench/baselines/`, and the **Benchmark** part of `README.md`

## Context

Q-2 asks that loading a graph of 50,000 nodes and 50,000 edges until its first frame takes at
most 1 s on the reference machine. The benchmark measures it as `firstFrameMs`: the example
starts the clock as it hands the graph to Comb, after `createComb` has returned, and stops it at
the first frame. `bench/compare.ts` judges that number against the 1 s of Q-2 and against the
baseline of the runner kind, which it may exceed by at most 25 %.

Everything `createComb` does before the clock starts is unmeasured:

- the engine's fetch and compilation, which the host application hands over as a response
  ([API-host-hands-comb-engine](API-host-hands-comb-engine.md));
- the font metrics handed to the engine
  ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md));
- PixiJS's application and renderer, with the parts of PixiJS it fetches on demand
  ([REN-webgl2-or-canvas-fallback](REN-webgl2-or-canvas-fallback.md)).

A user waits for all of it before the first frame. On the host's Chrome (i7-13700, CPU slowed 2x),
a load from navigation start to the first frame took about 1130 ms, of which `firstFrameMs` was
about 400 ms. Two changes to that unmeasured part followed:

- bitmap fonts made without kerning saved about 125 ms;
- PixiJS's application started while the engine loads saved about 80 ms.

The benchmark saw neither: its first frame moved by noise only, 219 against 226 ms. A change
that made `createComb` a second slower would pass it just as unseen.

Q-2 reads "loading a graph". Whether that covers creating Comb is open; judging the larger span
against its 1 s would read Q-2 more strictly than it has been read.

## Decision

We will have the benchmark time each load from the call of `createComb` to the first frame of
the graph it then loads, less the host application's own building of that graph between the two,
and judge that time against the baseline of its runner kind alone, while `firstFrameMs` stays the
measure of Q-2's 1 s.

**Out of scope:**

- whether Q-2 covers the creation of Comb;
- the time before `createComb` is called: the page's own script and the host application's data,
  as the example's generated graph, which are the host application's;
- a breakdown of the creation into its parts, which a CPU profile gives where needed.

## Latitude

None.

## Alternatives considered

- **From navigation start.** It times all a user waits for, but also the download of the page's
  script and the example's own generation of its graph, about 65 ms. Neither is Comb's work, and
  both would move a baseline that is meant to see Comb's.
- **Both spans.** More to read and two baselines to keep, for a difference that is the host
  application's.
- **The new span as the measure of Q-2.** It reads Q-2 as covering the creation of Comb. That is
  a change of the specification, not of the benchmark, and the human did not choose it.
- **Recorded only, as the frame split is**
  ([PERF-benchmark-splits-frame-time](PERF-benchmark-splits-frame-time.md)). A regression would
  be printed and pass, as now.
- **Starting `firstFrameMs` at `createComb`.** One number, but it changes what every baseline's
  first frame means. Its 1 s would then judge the creation too, which is the alternative above.

## Sources / Prior art

- The CPU profiles and timings of this session on the host's Chrome and in the Dev Container,
  recorded in the pull requests of the two changes named above.
- [Navigation Timing Level 2](https://www.w3.org/TR/navigation-timing-2/) and
  [`performance.now()`](https://developer.mozilla.org/en-US/docs/Web/API/Performance/now): the
  clock both spans are read from, the same as `firstFrameMs`.

## Consequences

- Positive: a change to the engine's loading, the fonts, or PixiJS's start shows in a number that
  a baseline judges.
- Negative / trade-offs:
  - One more number in each run and each baseline.
  - The span includes the engine's fetch from the preview server. The fetch runs on the same
    machine, but it is still less stable than script time alone.
  - A baseline taken before this decision has no such number. The run reports it as not judged
    until a new baseline is taken on that runner kind.
- Follow-ups:
  - New baselines for each runner kind.
  - Whether Q-2 should cover the creation of Comb.

## Enforcement

- A test under `bench/` will cite this ADR. It holds two things:
  - a run whose creation time exceeds its baseline's by more than the margin is judged a
    regression;
  - the creation time is never compared with the 1 s of Q-2.
- An end-to-end test of the example will cite this ADR too. It holds that the load report gives a
  creation time no smaller than its first frame.
