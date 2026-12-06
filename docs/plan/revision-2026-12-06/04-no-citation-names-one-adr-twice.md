# Ticket: No citation names one ADR twice

## What to build

No list of citations in the tree names one ADR twice. A check fails a `Verifies:` marker that
does, also where the marker wraps onto the next comment line.

Three such lists stand in the tree:

- `examples/metric-tree/e2e/regions.spec.ts`, the `Verifies:` of the test at line 786:
  `API-edits-report-companion-moves` twice, the marker wrapped over two lines;
- `packages/comb/src/api/edge-snapshot.test.ts`, the `Verifies:` at line 19:
  `API-edges-dock-nodes-or-edges` twice, wrapped likewise;
- `packages/comb/src/store/index.ts`, the doc comment of the node the store keeps, at line 201:
  `(API-edits-report-companion-moves, API-edits-report-companion-moves)`, wrapped likewise.

Each came with an acceptance that moved citations to a successor by a map of old to new
identifiers: the first and third with 7c7e5a26 (the companions' ADRs), the second with 4ec909db
(the ADRs of uml-diagrams, before the count of this revision began). Each list held the successor
and its predecessor on two lines, and the move kept a citation that names one ADR twice once
only within a line. 7c7e5a26's message says
"a citation naming one ADR twice afterwards kept once", and three lists still name one twice.

Evidence: the three lists above, which passed the reviews and the checks of #132 and of the
acceptances of uml-diagrams. A mistake that a check would have caught becomes a check
([`AGENTS.md` §5](../../../AGENTS.md#5-quality-bar--definition-of-done)).

`scripts/check-traceability.sh` and `.agents/skills/normalize/remap.sh`, which a successor's
citations may be moved with, are the template's, and the project carries them unchanged. A finding
about them is drafted for the template under `.scratch/template-findings/` by the design revision
of 2026-12-06. The check of this ticket is therefore the project's own, in a project script, and
the hand-off names it, so that it can go once the template's traceability check refuses the case.

## Acceptance criteria

- [ ] Given the three lists above, when this ticket lands, then each names each ADR once, and
      `scripts/check-traceability.sh` passes.
- [ ] Given a `Verifies:` marker that names one ADR twice, on one line or wrapped over two
      comment lines of `//`, `///`, ` *`, or `#`, when the new check runs, then it fails, naming
      the file, the line, and the ADR.
- [ ] Given two `Verifies:` markers that each name one ADR once, when the check runs, then it
      passes. A doc comment, such as the one in `packages/comb/src/store/index.ts`, is fixed by
      hand and not checked.
- [ ] Given the check's cases, when its self-test runs, then it reads them from a table under
      `scripts/fixtures/`, as *A check's cases are a table* asks, and `scripts/check-all.sh` runs
      the check.

## Read first

- Touches: `examples/metric-tree/e2e/regions.spec.ts`,
  `packages/comb/src/api/edge-snapshot.test.ts`, `packages/comb/src/store/index.ts`, the project
  script the check goes into, its self-test, its table under `scripts/fixtures/`,
  `scripts/check-all.sh`
- NUC-decisions-cite-tests, the clauses on `Verifies:` markers; NUC-checks-are-bash.
- `docs/CONVENTIONS.md`: *A check's cases are a table*, *A check fails on what it cannot read*,
  *Cite the clause a test decides*.

## Blocked by

- None (can start immediately)

## Mode

with the human: the check and its self-test are `scripts/check-*.sh` and `scripts/test-check-*.sh`,
protected parts of DEV-implementer-and-fresh-reviewer, and the human chooses the script that hosts
the check.
