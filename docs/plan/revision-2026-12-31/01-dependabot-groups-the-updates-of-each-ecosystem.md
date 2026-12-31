# Ticket: Dependabot groups the updates of each ecosystem

## What to build

Dependabot raises one pull request per ecosystem and month for the version updates it finds, in
place of one per dependency. Today `.github/dependabot.yml` names five ecosystems (GitHub Actions,
bun, cargo, docker, devcontainers), each monthly, with no `groups`. Each update is a pull request
of its own.

The ruleset of `main` requires a branch to be up to date with `main` before it merges
(`strict_required_status_checks_policy` is true), as *Repository settings* of `CONTRIBUTING.md`
asks. So after each merge, every other open update must merge `main` in and run the checks again,
and the updates merge one after another:

- #170, #172, #173, and #174 opened at 01:10 on 2026-12-26. From 06:10, when the first was
  taken up, to 07:19, each in turn took a merge of `main` or a rebase by Dependabot and a new
  run of the checks before it merged: about 70 minutes for four updates. #170 took an
  `@dependabot rebase` too.
- #178, #179, and #180, taken up at 22:53 on 2026-12-28, each took one or two merges of `main`
  and merged by 00:18: about 85 minutes for three updates. The 62 to 63 hours they were open
  (`nuc sense work-measures`) is the wait before they were taken up, which grouping does not
  shorten.
- #165 gathered six updates (#158, #159, #161 to #164) by hand into one branch, one commit each.

Evidence: the cost above, read from the pull requests and from `nuc sense work-measures` by the
design revision of 2026-12-31. The rule that a branch is up to date stays: it is what lets the
checks see the merge.

The session decides with the human:

- which updates a group takes: all of an ecosystem, or its minor and patch updates only, with a
  major update kept as a pull request of its own;
- whether the `ignore` of TypeScript's major update stays as it is inside a group;
- whether the security updates are grouped too.

## Acceptance criteria

- [ ] Given `.github/dependabot.yml`, when the session reads it after the change, then each of the
      five ecosystems names one group, and the group's patterns cover the updates the human chose.
- [ ] Given the change, when `nuc gate` runs, then it passes.
- [ ] Given the comment at the head of `.github/dependabot.yml`, when the session reads it after
      the change, then it says that updates come grouped per ecosystem, and why.
- [ ] Given the hand-off, when the human reads it, then it names how the first grouped run is
      noticed: the next monthly run of Dependabot raises one pull request per ecosystem with an
      update, not one per dependency.

## Read first

- Touches: `.github/dependabot.yml`
- `CONTRIBUTING.md`, *Repository settings*: the required check and the branch up to date with
  `main`.
- SEC-actions-sha-held-by-nuc: Dependabot moves the SHA and the version comment of each action.
- DEV-harness-protects-declared-checks §3: `.github/` is a protected part.

## Blocked by

- None (can start immediately)

## Mode

with the human: `.github/dependabot.yml` lies under `.github/`, a protected part of
DEV-harness-protects-declared-checks, and the human chooses what a group takes. No test of the
gate decides the criteria; the next run of Dependabot shows them.
