# Ticket: The world box is written once in the shell

## What to build

`Comb.boxOf` answers a box `{ x, y, width, height }` (API-host-asks-world-box). The shell writes
the type of that box twice:

- `WorldBox` in `packages/comb/src/api/boxes.ts`, which `boxesOf` returns and
  `packages/comb/src/api/boxes.test.ts` imports;
- an inline type on `boxOf` of the `Comb` interface in `packages/comb/src/api/index.ts`.

The same four-field literal also stands in `packages/comb/src/render/` for squares and drawings.
Those are boxes of other things and stay as they are. So does `NodeBox`, the type the bridge
crate generates in `crates/engine-wasm/src/lib.rs` and `packages/comb/src/bridge/index.ts`
re-exports: API-bridge-gives-height-back has every answer cross as a generated type, and
API-host-asks-world-box rejects returning `NodeBox` from `boxOf`, since a region is no node.

Evidence: the review of the whole branch of #123 named the shape written three ways and left it
for the design revision (*Doubts* of the pull request of `feat/2026-11-29-b`).

The human decided the way on 2026-11-29:

- `WorldBox` is the one named type of the box, declared in `packages/comb/src/api/boxes.ts`;
- `packages/comb/src/index.ts` exports it as a type;
- `boxOf` of the `Comb` interface returns `WorldBox | undefined`;
- the inline type on `boxOf` goes.

No ADR is due. API-host-asks-world-box writes the type of `boxOf` as the object literal, and
leaves out of scope "a named type of the box, which `comb` can export later without changing the
method". `WorldBox | undefined` is that same type under a name, so the method does not change, and
the export is the one the ADR leaves open. The review of this revision agreed. Where the
maintainer reads it otherwise, the first step is an ADR-only commit of a superseding ADR, and the
work waits for its acceptance.

This decision reverses an earlier choice of the human. The *Context* of API-host-asks-world-box
records it from the draft: "The box takes an inline type, not a named one". The maintainer
confirms the reversal knowingly.

The UML example declares a `Box` of its own in `examples/uml/src/diagram.ts` for what `box` returns
from `boxOf`. It takes `WorldBox` from `comb` in its place, so the host shows the export in use.

## Acceptance criteria

- [ ] Given `packages/comb/src/api/`, when it is searched for an object type of the four fields
      `x`, `y`, `width`, and `height`, then only the declaration of `WorldBox` in
      `packages/comb/src/api/boxes.ts` states it.
- [ ] Given `packages/comb/src/api/index.ts`, when `boxOf` of the `Comb` interface is read, then
      it returns `WorldBox | undefined`.
- [ ] Given `packages/comb/src/index.ts`, when its exports are read, then it exports the type
      `WorldBox`, and every export it had before stays.
- [ ] Given `examples/uml/src/diagram.ts`, when it is read, then it imports `type WorldBox` from
      `comb`, its own `Box` is gone, and `box` returns `WorldBox | undefined`; and when
      `bun run typecheck` runs, then it passes.
- [ ] Given `packages/comb/src/api/boxes.test.ts`, when it runs, then it passes with no assertion
      removed.

## Read first

- Touches: `packages/comb/src/api/boxes.ts`, `packages/comb/src/api/index.ts`,
  `packages/comb/src/index.ts`, `packages/comb/src/api/boxes.test.ts`,
  `examples/uml/src/diagram.ts`
- API-host-asks-world-box, its *Decision*, its *Out of scope*, and the alternative "Return the
  engine's generated type `NodeBox`"; API-export-apply-change, whose *Applies to* names the
  exports of `packages/comb/src/index.ts`.
- `docs/CONVENTIONS.md`, *Hand the host copies*.

## Blocked by

- None (can start immediately)

## Mode

with the human: `packages/comb/src/api/` and `packages/comb/src/index.ts` are parts the maintainer
reviews (`.github/CODEOWNERS`), and the reading that no ADR is due is the maintainer's to confirm.
