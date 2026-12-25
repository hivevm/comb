# SEC-actions-sha-checked-by-adapter: Workflows reference actions by full commit SHA, which a check of the GitHub adapter holds and Dependabot keeps current

- **Status:** ⚪ superseded by SEC-actions-sha-checked-in-github
- **Date:** 2026-12-25
- **Deciders:** Markus Brigl
- **Applies to:** every `uses:` line under `.github/workflows/`, `.github/dependabot.yml`, `scripts/host/github/check-action-refs.sh`, and `scripts/host/github/sensor-action-refs.sh`
- **Supersedes:** [SEC-actions-pinned-by-sha](SEC-actions-pinned-by-sha.md)

## Context

The specification names the build pipeline as an asset and dependencies and the build pipeline as
the supply-chain boundary ([Threats](../SPECIFICATION.md#threats--forbidden-actions)).
The workflows run actions beyond `actions/*` to set up Bun, Rust, and Playwright
([DEV-bun-vite-wasm-pack](DEV-bun-vite-wasm-pack.md)), and a smoke test that builds the Dev
Container ([DEV-container-shares-shellcheck-with-ci](DEV-container-shares-shellcheck-with-ci.md)). A
tag of an action can be moved to other code by whoever controls its repository, and the next run
executes that code without a diff in this repository.

The catalogue offers two forms: a major version tag with Dependabot raising the next major, which
fits first-party actions and few maintainers, and a full commit SHA with a version comment kept
current by Dependabot, which fits third-party actions, a release pipeline, or a token with write
access. `.github/dependabot.yml` updates the `github-actions` ecosystem monthly.

Since NUC v0.13.1, a script that reads `.github/` belongs to the GitHub adapter
([NUC-host-is-an-adapter §2](NUC-host-is-an-adapter.md)), and the runner starts the adapter's
scripts without an option. The sensor alone then reports and fails nothing, so the decision needs a
check of its own there. The form of the reference stays as the ADR this one replaces decided it.

## Decision

We will reference every action in `.github/workflows/` by its full commit SHA.

1. **Form.** Each reference carries the version of the action in a trailing comment.
2. **Updates.** Dependabot's `github-actions` updates keep the SHA and the comment current.
3. **Check.** `scripts/host/github/check-action-refs.sh` fails on a reference that is not a
   full commit SHA.

**Out of scope:** auditing workflows beyond their references, such as zizmor's other audits; the
schedule of Dependabot's updates.

## Latitude

None.

## Alternatives considered

- **Major version tag** — what the template ships, with fixes within a major arriving without a pull
  request; but a moved tag runs unreviewed, and the workflows run third-party actions.
- **The option on a line of `scripts/check-all.sh`**, as before NUC v0.13.1 — no script more, but
  the runner then names a script of the host, which NUC-host-is-an-adapter §3 rules out.
- **pinact instead of Dependabot** — pins and updates the same way, but a tool more, while
  Dependabot is already configured.

## Sources / Prior art

- The *Action references* entry of the `propose-adr` concept catalogue.
- GitHub, *Security hardening for GitHub Actions*, using third-party actions —
  <https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions#using-third-party-actions>.

## Consequences

- Positive: every change to the code a workflow runs is a reviewed diff.
- Negative / trade-offs: fixes within a major arrive as Dependabot pull requests to review, not on
  their own.

## Enforcement

`scripts/host/github/check-action-refs.sh` runs `sensor-action-refs.sh --require sha` and cites this
ADR with a `Verifies:` marker. `scripts/check-all.sh` finds it by its name. It fails on any
reference that is not a full commit SHA (clause 3). It passes a `docker://` image that carries a
tag, which review holds.

**Not mechanically decidable:** that `.github/dependabot.yml` keeps its `github-actions` entry and
that each reference carries its version in a trailing comment (clauses 1 and 2). Review holds both.
