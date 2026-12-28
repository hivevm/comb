# DEV-commit-checks-stay-undeclared: The checks on each commit of a branch run on a human's instruction, before its integration, and no `[[check]]` declares them

- **Status:** ⚪ superseded by DEV-commit-checks-run-from-readme
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** `scripts/check-commits.sh`, the `[[check]]` tables of `nuc.toml` that declare its self-test and leave it out, and step 2 of the integration branches in `CONTRIBUTING.md`
- **Supersedes:** [DEV-commit-checks-on-instruction](DEV-commit-checks-on-instruction.md)
- **Extends:** NUC-checks-are-bash §7

## Context

[`scripts/check-commits.sh`](../../scripts/check-commits.sh) runs the checks on every commit of a
branch, each in a temporary worktree of its own: a commit that leans on a later one to pass cannot
be reverted, bisected, or reviewed alone. Step 2 of the integration branches in
[`CONTRIBUTING.md`](../../CONTRIBUTING.md) runs it before a reviewed branch is rebased onto a
`feat/` branch.

[NUC-checks-are-bash §7](NUC-checks-are-bash.md) names three kinds of script that run only on a
human's instruction: a sensor that reads what only the GitHub repository holds, a sensor whose one
run costs a full run of the checks or more, and a script that changes the repository. The script
is none of them by the words: it is a check, since it fails on a commit that fails, not a sensor;
one run costs a run of the checks per commit, more than the second kind's bound; and the worktrees
it adds it removes again on every exit, so the repository is as it was.

Since NUC v0.15.0 the template ships no runner, and with it went the `# On instruction:` line that
named the script. `nuc gate` runs the list `nuc` carries and each check a `[[check]]` table of
`nuc.toml` declares. The notes of nuc-tools v0.13.0 say that a script that runs on instruction is
one that no `[[check]]` declares.

## Decision

We will run the checks on each commit of a branch only on a human's instruction. It is a fourth
kind beside the three of NUC-checks-are-bash §7.

1. **Fourth kind.** One run of such a check costs a run of the checks for each commit of a branch.
   It runs only on a human's instruction, never in `nuc gate` or `checks.yml`. No `[[check]]` of
   `nuc.toml` declares it. A `[[check]]` declares its self-test, so the gate runs the self-test.
2. **When.** `scripts/check-commits.sh` is that check. Step 2 of the integration branches in
   `CONTRIBUTING.md` runs it on each reviewed branch before the branch is rebased onto its `feat/`
   branch.

**Out of scope:**

- which checks `scripts/check-commits.sh` runs on each commit, which its header names and its
  self-test holds against `package.json` and `scripts/check-code.sh`;
- whether CI runs the checks on each commit of a pull request.

## Latitude

None.

## Alternatives considered

- **The second kind of NUC-checks-are-bash §7, read wide** — no ADR of Comb's own, but the clause
  names a sensor, and a script that fails on what it finds is a check.
- **A `[[check]]` in `nuc.toml`** — the checks on each commit on every push, but a push of ten
  commits would run the gate ten times over, and the pre-push hook runs the whole gate already.
- **A job of `checks.yml` per pull request** — a gate nobody forgets, but the jobs would build the
  engine once per commit on every push to a pull request, and the local gate could not run it.

## Sources / Prior art

- [NUC-checks-are-bash §7](NUC-checks-are-bash.md), the clause this ADR extends.
- The release notes of NUC v0.15.0 and of nuc-tools v0.13.0, on `# On instruction:` lines.

## Consequences

- Positive: the script runs only where a human asks for it, and its self-test runs in every gate.
- Negative / trade-offs: a commit that fails alone reaches a `feat/` branch where nobody runs the
  script. No line of `nuc.toml` names the script, so only this ADR and `CONTRIBUTING.md` say why it
  is missing there.
- Follow-ups: none.

## Enforcement

A `[[check]]` of `nuc.toml` runs the self-test `scripts/test-check-commits.sh` in `nuc gate`.

**Not mechanically decidable:** that no `[[check]]` declares the script itself, and that step 2
runs it before each integration. No rule tells a script left out on purpose from one forgotten.
Review and the human who gives the instruction judge both.
