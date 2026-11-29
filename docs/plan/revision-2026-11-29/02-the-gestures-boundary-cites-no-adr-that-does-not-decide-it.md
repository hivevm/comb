# Ticket: The gestures' boundary cites no ADR that does not decide it

## What to build

Two rules of `packages/comb/src/interaction/` cite REN-moving-layer-uploads-each-change, and
neither it nor its predecessor REN-moving-layer-moves-content decides them:

- no gesture imports another gesture's module: the `gestures` row of rule 6 of
  `scripts/check-structure.sh`, its header comment and its failure message, the `Verifies:` lines
  of `scripts/check-structure.sh` and `scripts/test-check-structure.sh`;
- only `drag.ts` calls the store's `dragStarted`, `dragMoved`, and `dragEnded`: the test "only the
  drag module calls the store's dragStarted, dragMoved, and dragEnded" in
  `packages/comb/src/interaction/interaction.test.ts`.

Both came with ticket 17 of revision-2026-11-20 (cb5e7c4e), which cited the moving layer's ADR of
the time; the acceptances of #124 carried the citation to the successor. Clause 1 of the ADR says
that interaction writes a drag's slots into the store's `dragged`, not which module does. The
convention *Cite the clause a test decides* of `docs/CONVENTIONS.md` asks a test that decides no
clause to say so.

Evidence: the fresh review of the acceptances of #124 found the citation and left it for the
design revision (*Doubts* of the pull request of `feat/2026-11-29-c`).

The human decided on 2026-11-29 that both stay the project's own rules, and the wrong citation
goes:

- the row, its header comment, its failure message, and the test cite no ADR for these rules,
  and say that no ADR decides them, as the row of render and interaction does;
- each `Verifies:` that names REN-moving-layer-uploads-each-change only for these rules goes; one
  that a file also carries for a clause the ADR decides stays;
- the sentence on rule 6 in `docs/ARCHITECTURE.md` says that the check holds the gestures'
  boundary as its own rule, as it says of the boundary of render and interaction.

## Acceptance criteria

- [ ] Given `scripts/check-structure.sh`, `scripts/test-check-structure.sh`, and
      `packages/comb/src/interaction/interaction.test.ts`, when their citations of
      REN-moving-layer-uploads-each-change are read against the ADR's text, then each names a
      clause that says what the line asserts, and the gestures' row and the drag-signal test say
      that no ADR decides them.
- [ ] Given a gesture module that imports another, when `scripts/check-structure.sh` runs, then
      it still fails with `[structure/boundary:imports]`, and its self-test still passes.
- [ ] Given a second module that calls `dragStarted`, when the interaction tests run, then the
      test still fails.
- [ ] Given the whole tree, when `scripts/check-traceability.sh` runs, then it passes.

## Read first

- Touches: `scripts/check-structure.sh`, `scripts/test-check-structure.sh`,
  `packages/comb/src/interaction/interaction.test.ts`, `docs/ARCHITECTURE.md`
- REN-moving-layer-uploads-each-change, clause 1 *A drag's signal*.
- `docs/CONVENTIONS.md`: *Cite the clause a test decides*, *A boundary between modules is a row of
  one reader*.
- The row of render and interaction in rule 6 of `scripts/check-structure.sh`, the golden path
  for a boundary no ADR decides.

## Blocked by

- None (can start immediately)

## Mode

with the human: `scripts/check-structure.sh` and `scripts/test-check-structure.sh` are parts the
maintainer reviews (`.github/CODEOWNERS`).
