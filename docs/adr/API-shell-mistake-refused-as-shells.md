# API-shell-mistake-refused-as-shells: A number the shell computes is refused as the shell's mistake, never as malformed graph data

- **Status:** 🟢 accepted
- **Date:** 2026-10-25
- **Deciders:** Markus Brigl
- **Applies to:** the refusals of the exports `hit`, `moveLabel`, `query`, and `translate` of `crates/engine-wasm/`, their generated types in `packages/comb/src/bridge/`, and the callers of those exports in `packages/comb/src/interaction/` and `packages/comb/src/render/`

## Context

Some numbers an export of the bridge takes come from no graph data: the shell computes them from
the pointer and the viewport. They are the world point of a hit test and of a label's move, the
size of a screen pixel of a query and of a hit test, and the delta of a move. When one of them is
not finite, the shell made a mistake. The host application handed over nothing wrong.

`GraphDataProblem` is the type of every problem of graph data that the methods of `Comb` throw,
and `comb` exports it; a host application may switch on its kind. The bridge refuses the shell's
mistakes in types of their own, such as `SlotError` for a slot that holds no node, as the
architecture overview says. A number the shell computes is such a mistake; refused as
`GraphDataProblem` `malformed`, it would hand the host a kind it can do nothing about.

[API-bridge-counts-index-builds](API-bridge-counts-index-builds.md) asks every export that receives
graph data to return a typed error naming the node, edge, or field at fault. A point or a pixel is
not graph data, so it does not decide how either one is refused. Q-7 asks that malformed input
never crash or hang the host page.

A refusal at the bridge alone is not enough. A viewport the host may set puts every screen point
beyond any finite world point: an x of 1e306 at a scale of 0.005 is enough. Every hover and every
press would then throw from an input event as a page error, for data the host never handed over.
So the shell answers "nothing" for such a point without asking the bridge, and a label drag skips
a move to one; the refusal at the bridge stays as a defence.

## Decision

We will refuse every number the shell computes and an export cannot take — a point, a pixel, or a
delta that is not finite, and a pixel not above zero — in one generated type of the shell's
mistakes, whose kind names the number, beside `SlotError` and never as a `GraphDataProblem`. The
shell guards each such number before it calls the export, or rests on an invariant it names at the
call, so no refusal of this type is reached from an input event.

**Out of scope:** the shape of `SlotError`, which stays as it is; the refusals of graph data, which
[API-bridge-counts-index-builds](API-bridge-counts-index-builds.md) and
[ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md)
decide; what the shell answers in place of a refused call, which each caller decides as `targetAt`
and the label drag do today.

## Latitude

None.

## Alternatives considered

- **Refuse the point and the pixel as `malformed`** — no type beside `GraphDataProblem` for
  them. But `GraphDataProblem` then means "anything the bridge refused". The overview's sentence on
  the shell's mistakes is false. And a host that switches on the problem's kind meets one it can
  do nothing about.
- **Refuse the delta as `malformed` too** — one way, and one type fewer. It has the same
  objection, and it gives up `nonFiniteDelta`, a refusal of `translate` in a type of the shell's
  mistakes.
- **Refuse nothing; the core answers nothing for such a point and ignores such a move** — no type at
  all. But `moveLabel` would store a NaN offset, a defect the refusal prevents. A silent ignore
  also hides a shell mistake that a typed refusal shows in a test.
- **A type per export, as `TranslateError` is** — each export names exactly what it refuses. But
  three more generated types would carry one idea, the shell's non-finite number, which one type
  with a kind per number states once.

## Sources / Prior art

- Commits 0abc64e (the refusal of a point at the bridge), 5a58413 (the shell's guard after it
  became a page error), and 7230e6a (`TranslateError` narrowed to `nonFiniteDelta`) of this
  repository.
- [API-bridge-counts-index-builds](API-bridge-counts-index-builds.md) (*Errors*),
  [ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md) (the bridge's refusals of
  what is not finite), and the overview's *Bridge* entry.

## Consequences

- Positive: none of the numbers the shell computes is refused as a `GraphDataProblem` (Q-7, Q-3),
  and a refusal of the shell's mistake reads as one in a test. The overview's sentence holds. Two
  refusals stay `malformed`: `query`'s rectangle, which the scene builds, when it is not a
  rectangle the bridge can read, and `hit`'s result when it cannot be handed back. Neither number
  comes from the host, and no call reaches either: the scene always builds a rectangle of four
  numbers, and a hit is one generated value. A type of their own would name a mistake that does
  not happen.
- Negative / trade-offs: the bridge's data format carries one more error type, and the bridge
  crate's and the bridge's tests expect it, not `malformed`, for a point or a pixel.
  `TranslateError` is folded into the new type or kept as its alias, a choice for the
  implementation.
- Follow-ups: whether each guard in the shell has a test from the host's inputs, beside the one of
  `targetAt`.

## Enforcement

Tests of `crates/engine-wasm/src/lib.rs` hand `hit`, `moveLabel`, `query`, and `translate` a
number that is not finite, and assert the refusal in the type of the shell's mistakes, with its
kind, and that nothing moved. A browser test sets a viewport that puts every screen point beyond
any finite world point, hovers, presses, and drags, and asserts no page error. Both cite this ADR.
