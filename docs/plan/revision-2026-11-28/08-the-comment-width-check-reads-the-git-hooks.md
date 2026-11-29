# Ticket: The comment width check reads the comments of the git hooks

## What to build

`scripts/check-comment-width.sh` reads the `#` comments of the files git lists by their name:
every `.sh`, `.yml`, `.yaml`, and `.toml` file, every `Dockerfile`, and every `CODEOWNERS`
(99210a23). The hooks under `.githooks/` are bash scripts with no extension, so the check reads
none of their comments. They fit today, but nothing holds the next take-up or edit of a hook to
100 columns; the review of 99210a23 alone saw that the hooks were left out.

Let the check read the `#` comments of every file under `.githooks/`, as it reads a `.sh` file,
with its exceptions for a shebang and for a line that cannot break.

## Acceptance criteria

- [ ] Given a file under `.githooks/` with a comment line of 101 columns, when
      `scripts/check-comment-width.sh` runs, then it fails naming the file and the line; the case
      stands in its self-test's table.
- [ ] Given a hook's shebang, when the check runs, then it does not count it as a comment.
- [ ] Given the tree as it stands, when the check runs, then it passes, or the lines it names are
      split in the same change.
- [ ] Given the check's header comment and the overview's sentence on the comment width check,
      when they are read, then they name the hooks among the files the check reads.

## Read first

- Touches: `scripts/check-comment-width.sh`, `scripts/fixtures/check-comment-width.txt`,
  `docs/ARCHITECTURE.md`
- NUC-checks-are-bash; the convention "A check's cases are a table" in `docs/CONVENTIONS.md`; the
  **Holding the shape** part of `docs/ARCHITECTURE.md`.
- The message of 99210a23.

## Blocked by

- None (can start immediately)

## Mode

with the human: the hooks are files the template ships, and `scripts/check-*` is a part the human
reviews.
