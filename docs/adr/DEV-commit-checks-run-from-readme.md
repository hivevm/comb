# DEV-commit-checks-run-from-readme: The checks on each commit of a branch run on a human's instruction, before its integration, as a command of the README

- **Status:** 🟢 accepted
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** `scripts/check-commits.sh`, the `[[check]]` tables of `nuc.toml` that declare its self-test and leave it out, its command in the Build, Test & Run section of `README.md`, and step 2 of the integration branches in `CONTRIBUTING.md`
- **Supersedes:** [DEV-commit-checks-stay-undeclared](DEV-commit-checks-stay-undeclared.md)

## Context

[`scripts/check-commits.sh`](../../scripts/check-commits.sh) runs the checks on every commit of a
branch, each in a temporary worktree of its own: a commit that leans on a later one to pass cannot
be reverted, bisected, or reviewed alone. Step 2 of the integration branches in
[`CONTRIBUTING.md`](../../CONTRIBUTING.md) runs it before a reviewed branch is rebased onto a
`feat/` branch. One run costs a run of the checks per commit.

The ADR this one replaces made the script a fourth kind beside the three kinds of script that the
template's earlier ADR on the checks ran only on a human's instruction. Template release v0.17.0
removed that ADR. Its successor, [NUC-checks-run-by-nuc](NUC-checks-run-by-nuc.md), carries no
such list for a project:

- its clause 5 names two kinds of the template's own scripts that run on instruction, and binds no
  script of a project's;
- its clause 2 asks each check of a project's own to be a `[[check]]` table of `nuc.toml`, except
  the commands of the README's Build, Test & Run section;
- its Latitude frees a project's scripts outside the paths of clause 6, such as `scripts/`.

`nuc gate` runs every declared check on every run. A `[[check]]` for the script would run the
checks once per commit of the branch on every commit, merge, and push.

## Decision

We will run the checks on each commit of a branch on a human's instruction, as a command of the
README.

1. **A command of the README.** `scripts/check-commits.sh` is a check of Comb's own. The Build,
   Test & Run section of `README.md` must name it as a command, with what it runs and when. No
   `[[check]]` of `nuc.toml` declares it, as [NUC-checks-run-by-nuc §2](NUC-checks-run-by-nuc.md)
   allows for such a command. A `[[check]]` must declare its self-test, so the gate runs the
   self-test.
2. **When.** Step 2 of the integration branches in `CONTRIBUTING.md` runs it on each reviewed
   branch before the branch is rebased onto its `feat/` branch. It never runs in `nuc gate` or
   `checks.yml`.

**Out of scope:**

- which checks `scripts/check-commits.sh` runs on each commit, which its header names and its
  self-test holds against `package.json` and `scripts/check-code.sh`;
- whether CI runs the checks on each commit of a pull request.

## Latitude

None.

## Alternatives considered

- **Keep the fourth kind, now beside the two kinds of NUC-checks-run-by-nuc §5** — the clause
  names the template's own scripts, and a project ADR that adds a kind to it adds to a list that
  binds no script of Comb's. It would not answer clause 2, which still asks for a table.
- **A `[[check]]` in `nuc.toml`** — the checks on each commit on every push, but a push of ten
  commits would run the gate ten times over, and the pre-push hook runs the whole gate already.
- **A job of `checks.yml` per pull request** — a gate nobody forgets, but the jobs would build the
  engine once per commit on every push to a pull request, and the local gate could not run it.

## Sources / Prior art

- [NUC-checks-run-by-nuc §2](NUC-checks-run-by-nuc.md), whose exemption of the README's commands
  this ADR uses, and [NUC-checks-run-by-nuc §5](NUC-checks-run-by-nuc.md).
- The release notes of NUC v0.16.0 and v0.17.0, the map from the earlier ADR on the checks: its
  clause 7 goes to clause 5, and the kind of a sensor that costs a full run is not carried.

## Consequences

- Positive: the script runs only where a human asks for it, and its self-test runs in every gate.
  The README names it beside the other commands a contributor runs by hand.
- Negative / trade-offs: a commit that fails alone reaches a `feat/` branch where nobody runs the
  script. No rule tells a command of the README from a check left out of `nuc.toml` by mistake.
- Follow-ups: none.

## Enforcement

A `[[check]]` of `nuc.toml` runs the self-test `scripts/test-check-commits.sh` in `nuc gate`.

**Not mechanically decidable:** that no `[[check]]` declares the script itself, that the README
names it, and that step 2 runs it before each integration. No rule tells a script left out on
purpose from one forgotten. Review and the human who gives the instruction judge all three.
