# OPS-measuring-workflows-gate-nothing: A workflow that measures what the local gate cannot is no gate, and a script a listed one runs counts where that one runs

- **Status:** ⚪ superseded by OPS-measuring-workflows-named-not-gates
- **Date:** 2026-12-25
- **Deciders:** Markus Brigl
- **Applies to:** the `# Not a gate:` and `# On instruction:` lines of `scripts/check-all.sh`, the rule `docs/check-lists` of `scripts/check-docs.sh` and its cases in `scripts/fixtures/check-docs-record.txt`, the rule `github/check-lists` of `scripts/host/github/check-github.sh` and its cases in `scripts/host/github/fixtures/check-github.txt`, `scripts/lib/nested.sh`, `.github/workflows/benchmark.yml`, `.github/workflows/mutation.yml`, `.github/workflows/devcontainer.yml`
- **Supersedes:** [OPS-measuring-workflows-are-no-gate](OPS-measuring-workflows-are-no-gate.md)
- **Extends:** NUC-checks-are-bash §5, NUC-checks-are-bash §7

## Context

[NUC-checks-are-bash §5](NUC-checks-are-bash.md) names one kind of workflow that is no gate: one
that publishes rather than checks. Comb runs three workflows that check what no push could run:
the build of the Dev Container (`devcontainer.yml`), the benchmark on a runner
(`benchmark.yml`, Q-1 and Q-2), and a mutation run of about an hour (`mutation.yml`). Each is a
measurement or a check the local gate cannot make. Under the base clause alone, each would have to
be a required check, which a push cannot satisfy, or run no script the lists count.

Since NUC v0.13.1, one job runs the gate through `scripts/check-all.sh`
([NUC-host-is-an-adapter §4](NUC-host-is-an-adapter.md)), and two rules share the comparison of the
lists. `docs/check-lists` holds the runner to the scripts of the tree, and `github/check-lists`
holds the workflows to the runner. The ADR this one replaces names the first rule alone.

Comb also builds before it checks what the build wrote. A script that `scripts/check-all.sh` runs
calls another one by a line `bash scripts/<name>.sh`, so the inner one runs after the build. Under
the base clause the inner script stands on no run line and fails the rule `docs/check-lists` as a
script nobody runs.

[NUC-checks-are-bash §7](NUC-checks-are-bash.md) names three kinds of script that run only on a
human's instruction. A script that reads what a workflow named as no gate alone produces, such as
`scripts/check-mutants.sh` on the output of the mutation run, is none of them.

## Decision

We will treat a workflow that checks what the local gate cannot as no gate. A nested script counts
with the script that runs it.

1. **No gate.** A workflow that checks or measures what the local gate cannot is no gate, like one
   that publishes. Examples are a build of the container, a measurement on a runner, and a
   mutation run of an hour. `scripts/check-all.sh` names it on a `# Not a gate:` line.
2. **On instruction.** A script that only workflows named as no gate run may stand on an
   `# On instruction:` line of `scripts/check-all.sh` instead of a run line. Such a script is a
   fourth kind beside the three of NUC-checks-are-bash §7. An example is a script that reads what
   such a workflow alone produces. A script that the gate runs too must not stand on an
   `# On instruction:` line.
3. **Nested scripts.** A listed script may run another one by a line `bash scripts/<name>.sh` or
   `bash "$ROOT/scripts/<name>.sh"` of its own. The other script then runs where the listed one
   runs, for both rules, to any depth. A check that reads what a build wrote runs after the
   build, inside the build's script. A line that only mentions a script, such as a comment, runs
   nothing.

**Out of scope:** which workflows Comb runs, which
[DEV-bun-vite-wasm-pack](DEV-bun-vite-wasm-pack.md) and the ADRs of each measurement decide.

## Latitude

None.

## Alternatives considered

- **Every workflow a gate** — the benchmark and the mutation run would be required checks that no
  push can meet, and every pull request would wait an hour on one.
- **The measuring workflows run no script of `scripts/`** — their commands inline, so the rule
  `github/check-lists` has nothing to count. Then the local runner cannot run the same steps by
  hand, and the steps drift apart.
- **The template's two rules as they ship** — nothing to merge at a take-up, but `docs/check-lists`
  then fails on each nested script, and `github/check-lists` on `scripts/check-mutants.sh`.
- **The nested scripts on run lines of their own** — the inner check would run beside the build,
  before what it reads exists, and fail on every clean tree.

## Sources / Prior art

- [NUC-checks-are-bash §5](NUC-checks-are-bash.md) and
  [NUC-checks-are-bash §7](NUC-checks-are-bash.md), the clauses this ADR extends, which a
  project ADR extends rather than changes ([NUC-base-is-fixed §1](NUC-base-is-fixed.md)).

## Consequences

- Positive: the benchmark, the mutation run, and the build of the container run in CI without
  blocking a pull request, and the lists still name every script they run.
- Negative / trade-offs: a workflow named as no gate can go red without stopping a merge, so its
  results need a reader. A script on an `# On instruction:` line runs only when someone asks.
- Follow-ups: none.

## Enforcement

Two rules hold the clauses, and both read nested scripts by
[`scripts/lib/nested.sh`](../../scripts/lib/nested.sh):

- `github/check-lists` of
  [`scripts/host/github/check-github.sh`](../../scripts/host/github/check-github.sh) holds clauses 1
  and 2, but for the case named below, and clause 3 for the scripts of a workflow that is no gate.
- `docs/check-lists` of [`scripts/check-docs.sh`](../../scripts/check-docs.sh) holds clause 3 for
  the scripts the runner runs.

The cases stand in the fixture table of each check, under a comment that names this ADR. The
self-test
[`scripts/host/github/test-check-github.sh`](../../scripts/host/github/test-check-github.sh) cites
this ADR with a `Verifies:` marker ([NUC-decisions-cite-tests](NUC-decisions-cite-tests.md)).

**Not mechanically decidable:** that a workflow named as no gate does check what the local gate
cannot. The review of the change that names it judges that. No rule fails either when a script
the gate runs also stands on an `# On instruction:` line (clause 2). Review holds that too.
