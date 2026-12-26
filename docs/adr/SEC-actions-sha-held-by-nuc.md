# SEC-actions-sha-held-by-nuc: Workflows reference actions by full commit SHA, which a declared check of nuc's sensor holds and Dependabot keeps current

- **Status:** 🟡 proposed
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** every `uses:` line under `.github/workflows/`, `.github/dependabot.yml`, the `[[check]]` *Action references (adapter)* in `nuc.toml`
- **Supersedes:** [SEC-actions-sha-checked-in-github](SEC-actions-sha-checked-in-github.md)

## Context

The specification names the build pipeline as an asset and dependencies and the build pipeline as
the supply-chain boundary ([Threats](../SPECIFICATION.md#threats--forbidden-actions)).
The workflows run actions beyond `actions/*` to set up Bun, Rust, and Playwright
(DEV-toolchain-declared-to-nuc), and a smoke test that builds the Dev Container
(DEV-container-lints-every-script). A tag of an action can be moved to other code by whoever
controls its repository, and the next run executes that code without a diff in this repository.

The catalogue offers two forms: a major version tag with Dependabot raising the next major, which
fits first-party actions and few maintainers, and a full commit SHA with a version comment kept
current by Dependabot, which fits third-party actions, a release pipeline, or a token with write
access. `.github/dependabot.yml` updates the `github-actions` ecosystem monthly.

Since NUC v0.15.0 the template ships no `scripts/`. The runner that started each script under
`scripts/host/github/` by its name is gone, and the release notes move a project's scripts there
out of `scripts/`, for example to `.github/scripts/`, each declared as a `[[check]]` of
`nuc.toml`. The sensor of the action references is `nuc sense action-refs`, which `nuc gate`
runs on each run and which reports only. With `--require sha`, it fails on a reference of
another form.

The script `.github/scripts/check-action-refs.sh` did nothing but run that sensor with
`--require sha` from the root. A `[[check]]` runs its command at the root of the tree too. So the
check can run the sensor itself, and the script goes with its usage and its argument parsing. The
form of the reference stays as the ADR this one replaces decided it.

## Decision

We will reference every action in `.github/workflows/` by its full commit SHA.

1. **Form.** Each reference carries the version of the action in a trailing comment.
2. **Updates.** Dependabot's `github-actions` updates keep the SHA and the comment current.
3. **Check.** A `[[check]]` of `nuc.toml` runs `nuc sense action-refs --require sha`. It fails
   on a reference that is not a full commit SHA. No script stands between the check and the
   sensor.

**Out of scope:** auditing workflows beyond their references, such as zizmor's other audits; the
schedule of Dependabot's updates.

## Latitude

None.

## Alternatives considered

- **Major version tag** — what the template ships, with fixes within a major arriving without a pull
  request; but a moved tag runs unreviewed, and the workflows run third-party actions.
- **The sensor alone** — `nuc sense action-refs` runs on every gate, but it reports and fails
  nothing.
- **A script of the adapter that runs the sensor**, as the ADR this one replaces decided — a file,
  a usage, and an argument parser of its own, around one command a `[[check]]` runs alike.
- **pinact instead of Dependabot** — pins and updates the same way, but a tool more, while
  Dependabot is already configured.

## Sources / Prior art

- The *Action references* entry of the `propose-adr` concept catalogue.
- GitHub, *Security hardening for GitHub Actions*, using third-party actions —
  <https://docs.github.com/en/actions/security-for-github-actions/security-guides/security-hardening-for-github-actions#using-third-party-actions>.
- The release notes of NUC v0.15.0, step 4 and step 7.

## Consequences

- Positive: every change to the code a workflow runs is a reviewed diff.
- Negative / trade-offs: fixes within a major arrive as Dependabot pull requests to review, not on
  their own.

## Enforcement

The `[[check]]` *Action references (adapter)* of `nuc.toml` runs
`nuc sense action-refs --require sha` in `nuc gate`. A comment above it cites this ADR with a
`Verifies:` marker. It fails on any reference that is not a full commit SHA (clause 3). It passes
a `docker://` image that carries a tag, which review holds.

**Not mechanically decidable:** that `.github/dependabot.yml` keeps its `github-actions` entry and
that each reference carries its version in a trailing comment (clauses 1 and 2). Review holds both.
