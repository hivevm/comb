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

- #170, #172, #173, and #174 opened at 01:10 on 2026-12-26. Each carries a merge of `main`, and
  #170 an `@dependabot rebase` too. They merged one at a time between 06:36 and 07:19.
- #178, #179, and #180 were open 62 to 63 hours (`nuc sense work-measures`). Each carries one or two
  merges of `main`.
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
