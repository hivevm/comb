# DEV-harness-protects-declared-checks: One agent implements, a fresh session reviews, and the protected parts, the declared checks among them, stay with the maintainer

- **Status:** 🟢 accepted
- **Date:** 2026-12-25
- **Deciders:** Markus Brigl
- **Applies to:** every change and every agent session in this repository, `docs/adr/`, `docs/SPECIFICATION.md`, `.github/CODEOWNERS`, `nuc.toml`, and the tickets under `docs/plan/`
- **Supersedes:** [DEV-harness-protects-host-adapter](DEV-harness-protects-host-adapter.md)
- **Role:** harness

## Context

Comb has one maintainer who works with coding agents, without a fixed deadline
([Constraints](../SPECIFICATION.md#constraints)). The work spans many sessions, so the harness has
to say who implements, who reviews, and what runs without the maintainer
([`AGENTS.md` §4](../../AGENTS.md#4-working-style)). The catalogue offers three forms that grow
into each other: one agent whose every change the human reviews, implementer and reviewer apart,
and parallel tickets under a cap.

With one maintainer, review is the bottleneck. Having the maintainer read every change makes
them the limit on all progress; parallel tickets produce more pull requests than one person
reads. Implementer and reviewer apart lets a fresh session catch what the implementing session
missed, and keeps the maintainer's reading for the parts where a mistake is costly.

Those parts follow from the specification. Comb is a framework for others' applications
([Q-3](../SPECIFICATION.md#quality-goals)), so its public TypeScript interface is a promise to
every host application. The data format of the bridge decides Q-1. The validation of graph data
holds the forbidden actions Q-5 to Q-7. The CI workflows are the build pipeline the threats name
as an asset ([Threats](../SPECIFICATION.md#threats--forbidden-actions)).

Since NUC v0.15.0 the template ships no `scripts/`. `nuc gate` runs the list `nuc` carries and
each check a `[[check]]` table of `nuc.toml` declares, and `nuc.toml` turns each rule of `nuc` on.
A change to `nuc.toml` can so turn a check or a rule off. The scripts that the template keeps lie
under `.agents/`, their library under `.agents/lib/`. Comb's own checks that read `.github/` move
from `scripts/host/github/` to `.github/scripts/`
([NUC-host-is-an-adapter §2](NUC-host-is-an-adapter.md)). Among them is
`.github/scripts/check-plan-modes.sh`, which holds unattended tickets off the protected parts.
The list of protected parts in the ADR this one replaces names `scripts/host/` and
`scripts/test-git-hooks.sh`, which are gone, and neither `nuc.toml` nor `.agents/lib/`. Without
them, an unattended ticket may change what decides whether its own checks run.

## Decision

We will have one agent implement each change, a fresh session of the same model review it, and the
maintainer keep the protected parts.

1. **Agent.** The agent is Claude Opus (`claude-opus-5-5`). It implements each change in a session
   of its own. A fresh session of the same model must review the change with the `review` skill
   before its pull request opens.
2. **Starting a session without a human.** The command is
   `claude -p "<prompt>" --model claude-opus-5-5`, for the implementing and the reviewing session
   alike. It runs where the `claude` command is installed. The Dev Container does not install it.
   Inside the container, the agent runs from the VS Code extension.
3. **Protected parts.** Nobody may work a protected part unattended, however small the ticket. The
   maintainer must review each change to one, as well as the reviewing session.
   `.github/CODEOWNERS` names these paths:
   - the public TypeScript interface of Comb: `packages/comb/src/index.ts`,
     `packages/comb/src/api/`, and the whole of `packages/comb/package.json`, for its exports;
   - the data format of the bridge and the validation of graph data that holds Q-5 to Q-7:
     `crates/engine-wasm/` and `packages/comb/src/bridge/`;
   - the mesh budget that holds Q-7 for accepted graph data, and its tests:
     `crates/engine/src/stroke.rs`, `crates/engine/src/graph.rs`, and `crates/engine/src/graph/`;
   - the CI and the git hooks: `.github/` and `.githooks/`;
   - the checks the ADRs rest on, with their self-tests and what they share: `scripts/check-*.sh`,
     `scripts/sensor-*.sh`, `scripts/test-check-*.sh`, `scripts/test-sensor-*.sh`,
     `scripts/lib/`, and `.agents/lib/`;
   - what turns the checks and the rules on: `nuc.toml`.
4. **Unattended work.** A ticket may be implemented and reviewed without the maintainer when its
   *Mode* allows it and it touches no protected part. Its pull request still waits for the
   maintainer to merge.
5. **Cap.** At most two pieces of agent work are open at once. Tickets in progress and pull requests
   awaiting the maintainer count. Sessions run one after another, and no two implement at the same
   time.
6. **Decider.** Markus Brigl is the one maintainer and the only decider of ADRs. They decide the
   specification, and are the code owner of `docs/adr/` and `docs/SPECIFICATION.md`.

**Out of scope:**

- parallel tickets in worktrees, which a later ADR takes up when the cap holds back work the
  maintainer has time to review;
- a second maintainer;
- which tools the review uses beyond the `review` skill.

## Latitude

None.

## Alternatives considered

- **One agent, the maintainer reviews every change** — the simplest form, but every change waits
  on one person, and a fresh-context review catches mistakes before they reach the maintainer at
  no cost to them.
- **Parallel tickets under a cap** — more throughput than one maintainer can review today; the
  catalogue lets the harness grow into it once the review keeps up.
- **`nuc.toml` left out of the protected parts** — fewer reviews, but an unattended ticket could
  then turn off the check or the rule that would fail it.
- **All of `.agents/` protected** — the skills too, but a ticket that only sharpens a skill's prose
  would then always wait for the maintainer.
- **A stronger or different model as reviewer** — the catalogue suggests a stronger model where
  one exists; Claude Opus is the strongest available, so implementer and reviewer share it, and
  the fresh context provides the independence.
- **No model named** — vendor-neutral, but then no command starts a session without a human, which
  the harness has to name.

## Sources / Prior art

- The *Harness* entry of the `propose-adr` concept catalogue, with its sources:
  Birgitta Böckeler, *Harness engineering* —
  <https://martinfowler.com/articles/harness-engineering.html>; Addy Osmani, *Agentic autonomy
  levels* — <https://addyosmani.com/blog/agentic-autonomy-levels/>.

## Consequences

- Positive: the maintainer reads the parts where a mistake reaches host applications, and a
  fresh session reads everything else first.
- Positive: two open pieces of work fit one maintainer's review.
- Negative / trade-offs: no parallel implementation, so throughput is one session at a time.
- Negative / trade-offs: implementer and reviewer share one model and may share its blind spots;
  the maintainer's review of the protected parts is the counterweight.
- Follow-ups: growing into parallel tickets when the cap holds back reviewable work.

## Enforcement

`.github/scripts/check-plan-modes.sh` fails on an unattended ticket whose *What to build* or
*Acceptance criteria* names a path `.github/CODEOWNERS` protects (clauses 3 and 4). A `[[check]]` of
`nuc.toml` runs it. Its self-test cites this ADR with a `Verifies:` marker.

**Not mechanically decidable:** who reviews, who decides, and what runs unattended are decided
outside the tree. The git hooks under `.githooks/` and the required checks hold what the harness
relies on mechanically. So does the Code Owners review, a repository setting listed in
`CONTRIBUTING.md`.
