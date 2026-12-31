# Ticket: The README says what the git hooks run

## What to build

Step 1 of *Getting Started* in `README.md` says what the git hooks do as they stood before `nuc`
took them over: "the documentation checks run before a commit that stages a Markdown file and
before a merge, and the checks before a push". The hooks are the shims of `nuc` now, and the table
of *Git hooks* in `CONTRIBUTING.md` says otherwise:

- `pre-commit` refuses any commit off `main` while the rules `docs/` are red on the working tree,
  whatever the commit stages; it refuses the conclusion of a conflicted merge on a `feat/` branch,
  and elsewhere while `nuc gate --changed` is red;
- `pre-merge-commit` refuses a merge on `main` and on a `feat/` branch, and a merge into any other
  branch while the rules `docs/` are red;
- `pre-push` refuses a push to `main` and a push of uncommitted paths, and runs
  `nuc gate --changed` for the rest;
- `reference-transaction` keeps the local `main` from moving to a commit `origin/main` lacks.

The template's own README, since v0.19.0, says only that the container enables the hooks and links
*Git hooks*, which is the one place that states them.

Evidence: the hand-off of #167, the take-up of NUC v0.14.2, named the sentence as stale under
*Doubts*; it was left, and the design revision of 2026-12-31 read it against `CONTRIBUTING.md` at
`main` 99939b7a and found it still false. A newcomer reads the README first and believes it.

The step says what the hooks guard in a clause, or not at all, and links *Git hooks* of
`CONTRIBUTING.md` for the rest, so that the next change of the hooks changes one place
(*A rule changes everywhere it is stated*).

## Acceptance criteria

- [ ] Given step 1 of *Getting Started*, when the human reads it after the change, then it states
      nothing about the hooks that the table of *Git hooks* contradicts, and links that section.
- [ ] Given the tree, when the session searches it for "stages a Markdown" and for the other words
      of the old sentence, then no document but the history repeats it.
- [ ] Given the change, when `nuc gate` runs, then it passes.

## Read first

- Touches: `README.md`
- `CONTRIBUTING.md`, *Git hooks*: the table of what each hook refuses.
- NUC-hooks-and-index-run-nuc; NUC-documents-are-fixed.
- `docs/CONVENTIONS.md`: *A rule changes everywhere it is stated*.

## Blocked by

- None (can start immediately)

## Mode

with the human: no test decides the criteria; the human judges the wording of the README, the
first page a contributor reads.
