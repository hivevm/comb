# Ticket: The spans module exports only what another module imports

## What to build

`packages/comb/src/render/spans.ts` exports only what another module imports, and its comments
say nothing of the order the benchmark prints the spans in, which `bench/split.ts` holds.

Today `SPANS` and `SpanName` are exported, and no other module imports either: `render/scene.ts`
imports `Spans`, and `testing.ts` imports the type `Split`. The comment of `SPANS` says "in the
order the benchmark prints them", and `bench/split.ts` keeps its own list, `SCENE_SPANS`, in the
order the run prints, which the type checker holds to the spans of `comb/testing`.

Evidence: the fresh-context review of the whole branch of #136 (`feat/bench-frame-split`) named
both as lesser findings and left them: "`SPANS` in `render/spans.ts` is exported for nothing, and
`bench/split.ts` keeps its own list of span names; its comment names the benchmark's order, which
is `bench/split.ts`'s."

`bench/split.ts` keeps its list: the benchmark reads the page through `comb/testing`, and its list
is the order of its own report.

## Acceptance criteria

- [ ] Given `packages/comb/src/render/spans.ts`, when its exports are read, then each is imported
      by another module of `packages/comb/src/` or by a test, and its comments name no order of
      the benchmark.
- [ ] Given the frame-split test `examples/metric-tree/e2e/frame-split.spec.ts` and the tests
      under `bench/`, when they run, then they pass unchanged.
- [ ] Given `bun run --cwd packages/comb build` and the lint, when they run, then they pass.

## Read first

- Touches: `packages/comb/src/render/spans.ts`
- PERF-benchmark-splits-frame-time, *Decision*, the spans.
- `bench/split.ts`, read only.

## Blocked by

- None (can start immediately)

## Mode

unattended:

- The build, the lint, and the tests named above decide each criterion.
- The scope is one module of `packages/comb/src/render/`. A wrong result costs one revert.
- It touches no protected part of DEV-implementer-and-fresh-reviewer, and it counts against that
  ADR's cap of two like any ticket.
- A wrong result shows as a failing build or test. The revert undoes it. The passing build and
  tests prove it right.
- The stop: where another module turns out to need `SPANS` or `SpanName`, the session keeps the
  export, says so in the hand-off, and closes the ticket with the comment corrected alone.
