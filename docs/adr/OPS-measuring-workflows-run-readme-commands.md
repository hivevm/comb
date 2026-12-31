# OPS-measuring-workflows-run-readme-commands: A workflow that measures what the local gate cannot is no gate, nuc.toml names it, and a script only it runs is a command of the README

- **Status:** ⚪ superseded by OPS-no-gates-measure-or-publish
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the key `not_gates` of `nuc.toml`, the scripts no `[[check]]` of `nuc.toml` declares, the Build, Test & Run section of `README.md`, the rule `github/check-lists`, `.github/workflows/benchmark.yml`, `.github/workflows/mutation.yml`, `.github/workflows/devcontainer.yml`
- **Supersedes:** [OPS-measuring-workflows-named-not-gates](OPS-measuring-workflows-named-not-gates.md)

## Context

Comb runs three workflows that check what no push could run: the build of the Dev Container
(`devcontainer.yml`), the benchmark on a runner (`benchmark.yml`, Q-1 and Q-2), and a mutation
run of about an hour (`mutation.yml`). Each is a measurement or a check the local gate cannot make.
[NUC-host-is-an-adapter §4](NUC-host-is-an-adapter.md) has CI run the checks in one job, and the
rule `github/check-lists` holds that each job of a workflow runs the gate. The key `not_gates` of
`nuc.toml` names a workflow that is no gate, and the rule exempts its jobs.

The ADR this one replaces extended two clauses of the template's earlier ADR on the checks: the
kind of workflow that publishes, and the three kinds of script that run on instruction. Template
release v0.17.0 removed that ADR. Its successor, [NUC-checks-run-by-nuc](NUC-checks-run-by-nuc.md),
carries neither for a project:

- its clause 5 names two kinds of the template's own scripts that run on instruction, and binds no
  script of a project's;
- its clause 2 asks each check of a project's own to be a `[[check]]` table of `nuc.toml`, except
  the commands of the README's Build, Test & Run section.

`scripts/check-mutants.sh` reads what the mutation run alone produces. The Build, Test & Run
section of `README.md` already names it as a command, after the run of `cargo mutants`. Since nuc
0.14.0, `github/check-lists` fails as `unrun` a script that a workflow under `not_gates` runs by a
`run: bash scripts/….sh` step, unless a `[[check]]` names it or the list ports it.

## Decision

We will name a measuring workflow under `not_gates` and make each script only it runs a command of
the README.

1. **No gate.** A workflow that checks or measures what the local gate cannot is no gate.
   Examples are a build of the container, a measurement on a runner, and a mutation run of an
   hour. The key `not_gates` of `nuc.toml` must name it by its path.
2. **A command of the README.** A script that only workflows named as no gate run must be a
   command of the Build, Test & Run section of `README.md`. No `[[check]]` of `nuc.toml` declares
   it, as [NUC-checks-run-by-nuc §2](NUC-checks-run-by-nuc.md) allows for such a command. A
   `[[check]]` must declare its self-test. An example is a script that reads what such a workflow
   alone produces.

**Out of scope:**

- which workflows Comb runs, which DEV-toolchain-declared-to-nuc and the ADRs of each
  measurement decide;
- what a script that a `[[check]]` runs calls inside, such as the checks that read what the build
  wrote;
- how such a workflow starts the script, where `github/check-lists` fails a step it does not
  accept.

## Latitude

None.

## Alternatives considered

- **Every workflow a gate** — the benchmark and the mutation run would be required checks that no
  push can meet, and every pull request would wait an hour on one.
- **The measuring workflows run no script of `scripts/`** — their commands inline, so the rule
  `github/check-lists` has nothing to count. Then nobody can run the same steps by hand, and the
  steps drift apart.
- **`github/check-lists` turned off in `nuc.toml`** — nothing to declare, but the rule then holds
  neither the gate job nor the required checks, and NUC-checks-run-by-nuc §1 asks for every rule
  of the list on.
- **Keep the fourth kind, now beside the two kinds of NUC-checks-run-by-nuc §5** — the clause
  names the template's own scripts, and it would not answer clause 2, which still asks for a
  table.
- **A `[[check]]` for the script** — the gate would run it on every commit, where the output of
  the mutation run it reads does not exist.

## Sources / Prior art

- [NUC-checks-run-by-nuc §2](NUC-checks-run-by-nuc.md), whose exemption of the README's commands
  clause 2 uses, and [NUC-host-is-an-adapter §4](NUC-host-is-an-adapter.md).
- The release notes of NUC v0.16.0 and v0.17.0, the map from the earlier ADR on the checks, and of
  nuc-tools v0.13.0 and v0.14.0, which add `not_gates` and the reason `unrun`.

## Consequences

- Positive: the benchmark, the mutation run, and the build of the container run in CI without
  blocking a pull request. `github/check-lists` stays on and holds the gate job and the required
  checks. A contributor finds each script a measuring workflow runs among the README's commands.
- Negative / trade-offs: a workflow named as no gate can go red without stopping a merge, so its
  results need a reader. A script that no `[[check]]` declares runs only when someone asks.
- Follow-ups: none.

## Enforcement

The rule `github/check-lists` of `nuc` holds clause 1. It exempts each job of a workflow that
`not_gates` names. It fails an entry that names `checks.yml` or no file of `.github/workflows/`.

**Not mechanically decidable:** no test of this repository cites this ADR, since the rule is
`nuc`'s and its tests live in nuc-tools. That a workflow named as no gate does check what the
local gate cannot is judged by the review of the change that names it. No rule fails when a
script only such a workflow runs is missing from the README (clause 2). Review holds that too.
