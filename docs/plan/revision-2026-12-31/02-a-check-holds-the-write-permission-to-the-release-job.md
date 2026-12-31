# Ticket: A check holds the write permission to the release job

## What to build

A check of `nuc gate` fails where a workflow under `.github/workflows/` gives a write permission
that OPS-tags-release-library-and-engine §6 does not allow. Today that clause holds by review
alone: its *Enforcement* says "Review holds that ... only the release job holds the write
permission of clause 6". The check fails, naming the file, the job, and the permission, where:

- the `permissions` of a workflow, at its top, grant any scope `write`, or `write-all`, or a
  workflow has no top-level `permissions` at all, which leaves the repository's default;
- a job other than the `release` job of `.github/workflows/release.yml` grants any scope `write`;
- the `release` job grants a scope other than `contents: write`;
- the `release` job checks out the repository, or runs a step other than the download of the
  build job's artifact and `gh release create`, which clause 6 forbids as "no build and no script
  of the repository".

Evidence: the first review of #192 found `contents: write` granted to the whole workflow, so the
install scripts of the dependencies could read a token that creates releases. It was a must-fix,
fixed by the split into a read-only build job and the release job. No check would have caught
it, and none catches its return.

The check is a project script with its self-test and a table of cases, declared by a `[[check]]`
of `nuc.toml` and named by the ShellCheck table, in the shape of the checks under `scripts/`. It
reads the YAML of the workflows as their files are written; where it meets a form of
`permissions` it does not read, it fails and names the line (*A check fails on what it cannot
read*). The session weighs first whether a rule of `nuc` or a tool already decides this. A new
tool is a dependency, and needs an ADR.

The *Enforcement* of OPS-tags-release-library-and-engine then names review for clause 6 while a
check holds it. The session proposes, through `propose-adr`, the successor the human chooses, or
names in the hand-off why none is due. It does not change the accepted ADR.

## Acceptance criteria

- [ ] Given the workflows as they stand, when the check runs, then it passes.
- [ ] Given `release.yml` with `contents: write` at its top, when the check runs, then it fails
      and names the file and the permission.
- [ ] Given the `build` job of `release.yml` with `contents: write`, or any job of another
      workflow with a scope set to `write`, when the check runs, then it fails and names the job.
- [ ] Given the `release` job with a checkout, a `bun` or `cargo` step, or `pull-requests: write`,
      when the check runs, then it fails and names the step or the scope.
- [ ] Given a workflow without top-level `permissions`, or with `permissions: write-all`, when the
      check runs, then it fails.
- [ ] Given a `permissions` entry in a form the check does not read, such as a flow mapping it
      does not parse, when the check runs, then it fails and names the line.
- [ ] Given each case above, when the self-test runs, then it plays the case from its table and
      sees the check pass or fail as stated.

## Read first

- Touches: `scripts/check-workflow-permissions.sh`, `scripts/test-check-workflow-permissions.sh`,
  `scripts/fixtures/check-workflow-permissions.txt`, `nuc.toml`, `docs/ARCHITECTURE.md`
- OPS-tags-release-library-and-engine, clauses 6 and *Enforcement*; SEC-no-secrets-in-repository.
- `scripts/check-mutants.sh` and its self-test: the golden path of a project check with a table.
- `.agents/lib/selftest.sh`: `table_row`, `table_case`, `check`, `summary`.
- `docs/CONVENTIONS.md`: *A check fails on what it cannot read*, *A self-test asserts what it
  builds*, *Break the feature once, and watch its test fail*.

## Blocked by

- None (can start immediately)

## Mode

with the human: `scripts/check-*.sh`, `scripts/test-check-*.sh`, and `nuc.toml` are protected
parts of DEV-harness-protects-declared-checks, and the change may call for a successor ADR.
