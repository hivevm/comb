# Ticket: The project's fixture readers stop on a line they do not read

## What to build

Each self-test of the project's own checks that reads its cases from a table under
`scripts/fixtures/` stops, with exit 2 and the line named, on a line of the table that is no row,
no blank line, and no comment. Today three of them skip such a line without a word, so a row in
another form never runs and the self-test still passes:

- `scripts/test-check-citations.sh`, line 29, reading `scripts/fixtures/check-citations.txt`;
- `scripts/test-check-comment-width.sh`, line 60, reading
  `scripts/fixtures/check-comment-width.txt`;
- `scripts/test-check-structure.sh`, line 392, reading `scripts/fixtures/check-structure.txt`.

Each reads `[[ "$line" =~ ^(pass|fail) ]] || continue`. NUC v0.12.1 gave the template's readers
`table_row` of `scripts/lib/selftest.sh`, which all three source already, and the template's
self-tests call it as `table_row "$line" "^(pass|fail) \\| " || continue`
(`scripts/test-check-shell.sh`, line 336). `CONTRIBUTING.md`, *Cutting a release*, step 3, states
that a project's own rows in an old form stop the table's self-test; for these three they do not.

Evidence: the first review of #148, the take-up of NUC v0.12.1, named the three readers as a
lesser finding, and the hand-off of #148 left them under *Doubts*. The readers offend
*A check fails on what it cannot read* of `docs/CONVENTIONS.md`.

## Acceptance criteria

- [ ] Given each of the three tables with a line added that is no row, blank line, or comment,
      such as `passes | a case`, when its self-test runs, then it exits 2 and names the line.
- [ ] Given each of the three tables as they stand, when its self-test runs, then it runs the same
      number of cases as before and passes.
- [ ] Given `scripts/test-check-citations.sh`, `scripts/test-check-comment-width.sh`, and
      `scripts/test-check-structure.sh`, when this ticket lands, then none skips a line of its
      table by a pattern of its own; each calls `table_row`.

## Read first

- Touches: `scripts/test-check-citations.sh`, `scripts/test-check-comment-width.sh`,
  `scripts/test-check-structure.sh`
- `scripts/lib/selftest.sh`, `table_row`; `scripts/test-check-devcontainer.sh`, the cases of its
  reader (`stops`, from line 241), the golden path for a case that plays a stray line.
- NUC-checks-are-bash; `docs/CONVENTIONS.md`: *A check fails on what it cannot read*, *A check's
  cases are a table*.

## Blocked by

- None (can start immediately)

## Mode

with the human: the three files are `scripts/test-check-*.sh`, protected parts of
DEV-implementer-and-fresh-reviewer.
