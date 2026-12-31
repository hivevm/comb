# OPS-no-gates-measure-or-publish: A workflow that measures what the local gate cannot, or that publishes, is no gate, nuc.toml names it, and a script only it runs is a command of the README

- **Status:** 🟢 accepted
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the key `not_gates` of `nuc.toml`, the scripts no `[[check]]` of `nuc.toml` declares, the Build, Test & Run section of `README.md`, the rule `github/check-lists`, `.github/workflows/benchmark.yml`, `.github/workflows/mutation.yml`, `.github/workflows/devcontainer.yml`, `.github/workflows/release.yml`
- **Supersedes:** [OPS-measuring-workflows-run-readme-commands](OPS-measuring-workflows-run-readme-commands.md)

## Context

The ADR this one replaces names a workflow under `not_gates` when it checks or measures what the
local gate cannot. Its review judges that a workflow so named does. It kept three workflows apart
from the gate: the build of the Dev Container, the benchmark on a runner, and the mutation run.

OPS-tags-release-library-and-engine adds a fourth, `release.yml`. A pushed tag runs it. It builds
the library bundle and the engine and attaches them to a GitHub release. It measures nothing, and
it decides nothing about a change. The rule `github/check-lists` allows a job of a workflow that
`not_gates` does not name only if the job runs `nuc gate --ci` and nothing else. So the release
workflow either stands under `not_gates`, or no workflow can release. Under the replaced ADR, the
review of the change that names it would have to refuse it.

Clause 2 carries over unchanged. `scripts/check-mutants.sh` reads what the mutation run alone
produces, so no `[[check]]` can run it on a commit. NUC-checks-run-by-nuc §2 exempts a command of
the README's Build, Test & Run section from a `[[check]]`, and the README names it there.

## Decision

We will name a measuring or publishing workflow under `not_gates` and make each script only it
runs a command of the README.

1. **No gate.** Two kinds of workflow are no gate:
   - A measuring workflow checks or measures what the local gate cannot. Examples are a build of
     the container, a measurement on a runner, and a mutation run of an hour.
   - A publishing workflow publishes what the repository built. It decides nothing about a
     change. An example is a release from a tag.

   The key `not_gates` of `nuc.toml` must name each by its path.
2. **A command of the README.** A script that only workflows named as no gate run must be a
   command of the Build, Test & Run section of `README.md`. No `[[check]]` of `nuc.toml` declares
   it, as [NUC-checks-run-by-nuc §2](NUC-checks-run-by-nuc.md) allows for such a command. A
   `[[check]]` must declare its self-test. An example is a script that reads what such a workflow
   alone produces.

**Out of scope:**

- which workflows Comb runs, which DEV-toolchain-declared-to-nuc,
  OPS-tags-release-library-and-engine, and the ADRs of each measurement decide;
- what a script that a `[[check]]` runs calls inside, such as the checks that read what the build
  wrote;
- how such a workflow starts the script, where `github/check-lists` fails a step it does not
  accept.

## Latitude

None.

## Alternatives considered

- **Keep the replaced ADR and name the release under `not_gates` anyway** — the release would
  stand against the review rule of an ADR in force.
- **The release as a job of `checks.yml`** — `github/check-lists` allows a job there only if it
  runs `nuc gate --ci` and nothing else.
- **`github/check-lists` turned off in `nuc.toml`** — the rule then holds neither the gate job nor
  the required checks, and NUC-checks-run-by-nuc §1 asks for every rule of the list on.
- **No release workflow, a release by hand** — OPS-tags-release-library-and-engine weighs it and
  chooses the workflow.

The alternatives the replaced ADR weighed for clause 2 stand as it records them.

## Sources / Prior art

- `nuc explain github/check-lists` of nuc 0.16.2, read on 2026-12-31: a workflow under
  `not_gates` may run its own commands, each script one the gate runs; every other job runs
  `nuc gate --ci` alone.
- The replaced ADR, OPS-measuring-workflows-run-readme-commands, and its sources.

## Consequences

- Positive: Comb can release from CI while `github/check-lists` stays on.
- Negative / trade-offs: a publishing workflow under `not_gates` can go red without stopping
  anything, so a human reads the result of each release.
- Follow-ups: none.

## Enforcement

The rule `github/check-lists` of `nuc` holds clause 1. It exempts each job of a workflow that
`not_gates` names. It fails an entry that names `checks.yml` or no file of `.github/workflows/`.

**Not mechanically decidable:** no test of this repository cites this ADR, since the rule is
`nuc`'s and its tests live in nuc-tools. Review judges that a workflow named as no gate is of
one of the two kinds of clause 1. No rule fails when a script only such a workflow runs is missing
from the README (clause 2). Review holds that too.
