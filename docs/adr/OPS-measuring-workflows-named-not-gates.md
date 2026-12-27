# OPS-measuring-workflows-named-not-gates: A workflow that measures what the local gate cannot is no gate, and nuc.toml names it

- **Status:** ⚪ superseded by OPS-measuring-workflows-run-readme-commands
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the key `not_gates` of `nuc.toml`, the scripts no `[[check]]` of `nuc.toml` declares, the rule `github/check-lists`, `.github/workflows/benchmark.yml`, `.github/workflows/mutation.yml`, `.github/workflows/devcontainer.yml`
- **Supersedes:** [OPS-measuring-workflows-gate-nothing](OPS-measuring-workflows-gate-nothing.md)
- **Extends:** NUC-checks-are-bash §5, NUC-checks-are-bash §7

## Context

[NUC-checks-are-bash §5](NUC-checks-are-bash.md) names one kind of workflow that is no gate: one
that publishes rather than checks. Comb runs three workflows that check what no push could run:
the build of the Dev Container (`devcontainer.yml`), the benchmark on a runner
(`benchmark.yml`, Q-1 and Q-2), and a mutation run of about an hour (`mutation.yml`). Each is a
measurement or a check the local gate cannot make. Under the base clause alone, each would have to
be a required check, which a push cannot satisfy, or run no script the lists count.

Since NUC v0.15.0 the template ships no `scripts/` and no runner. `nuc gate` runs the list `nuc`
carries for the release, and beside it each check that a `[[check]]` table of `nuc.toml`
declares. The `# Not a gate:` and `# On instruction:` lines went with the runner. From nuc 0.13.0
on, the key `not_gates` of `nuc.toml` names a workflow that is no gate, and the rule
`github/check-lists` reads it as it read a `# Not a gate:` line. A script that runs on instruction
is one that no `[[check]]` declares; the release notes of nuc 0.13.0 name no successor for the
line.

The ADR this one replaces also let a listed script run another one, a nested script, for the two
rules that compare the lists. Without the runner, `docs/check-lists` reports nothing, and a
`[[check]]` names one command, whatever it runs inside. A check that reads what the build wrote
runs inside the build's script, as before, and no rule counts it apart.

[NUC-checks-are-bash §7](NUC-checks-are-bash.md) names three kinds of script that run only on a
human's instruction. A script that reads what a workflow named as no gate alone produces, such as
`scripts/check-mutants.sh` on the output of the mutation run, is none of them.

## Decision

We will treat a workflow that checks what the local gate cannot as no gate, named under
`not_gates` in `nuc.toml`.

1. **No gate.** A workflow that checks or measures what the local gate cannot is no gate, like one
   that publishes. Examples are a build of the container, a measurement on a runner, and a
   mutation run of an hour. The key `not_gates` of `nuc.toml` names it by its path.
2. **On instruction.** A script that only workflows named as no gate run may stay undeclared: no
   `[[check]]` of `nuc.toml` runs it. Such a script is a fourth kind beside the three of
   NUC-checks-are-bash §7. An example is a script that reads what such a workflow alone
   produces. Its self-test must be a `[[check]]`.

**Out of scope:**

- which workflows Comb runs, which DEV-toolchain-declared-to-nuc and the ADRs of each
  measurement decide;
- what a script that a `[[check]]` runs calls inside, such as the checks that read what the build
  wrote.

## Latitude

None.

## Alternatives considered

- **Every workflow a gate** — the benchmark and the mutation run would be required checks that no
  push can meet, and every pull request would wait an hour on one.
- **The measuring workflows run no script of `scripts/`** — their commands inline, so the rule
  `github/check-lists` has nothing to count. Then nobody can run the same steps by hand, and the
  steps drift apart.
- **`github/check-lists` turned off in `nuc.toml`**, as the notes of NUC v0.15.0 offer before nuc
  0.13.0 — nothing to declare, but the rule then holds neither the gate job nor the required
  checks.
- **Keep the clause on nested scripts** — it would name a case that no rule reads any more.

## Sources / Prior art

- [NUC-checks-are-bash §5](NUC-checks-are-bash.md) and
  [NUC-checks-are-bash §7](NUC-checks-are-bash.md), the clauses this ADR extends, which a
  project ADR extends rather than changes ([NUC-base-is-fixed §1](NUC-base-is-fixed.md)).
- The release notes of NUC v0.15.0 and of nuc-tools v0.13.0, which add `not_gates`.

## Consequences

- Positive: the benchmark, the mutation run, and the build of the container run in CI without
  blocking a pull request. `github/check-lists` stays on and holds the gate job and the required
  checks.
- Negative / trade-offs: a workflow named as no gate can go red without stopping a merge, so its
  results need a reader. A script that no `[[check]]` declares runs only when someone asks.
- Follow-ups: none.

## Enforcement

The rule `github/check-lists` of `nuc` holds clause 1. It exempts each job of a workflow that
`not_gates` names. It fails an entry that names `checks.yml` or no file of `.github/workflows/`.

**Not mechanically decidable:** no test of this repository cites this ADR, since the rule is
`nuc`'s and its tests live in nuc-tools. That a workflow named as no gate does check what the
local gate cannot is judged by the review of the change that names it. No rule fails either when
a script the gate runs is meant to run on instruction (clause 2). Review holds that too.
