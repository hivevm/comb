# Ticket: A check holds the installer of nuc that CI runs

## What to build

A check fails where `.github/nuc/install.sh`, the one place that names the `nuc` release CI
installs, no longer pins what it fetches, as `scripts/check-container.sh` already fails where
`.devcontainer/install-shellcheck.sh` no longer pins ShellCheck's. Today no check reads the nuc
installer, and a change that drops its checksum step passes every check and the hooks.

The check fails where `.github/nuc/install.sh`:

- names no `NUC_VERSION` of the form `<n>.<n>.<n>`;
- names no `NUC_COMMIT` of 40 hexadecimal digits, or fetches the installer by anything but that
  commit;
- names no `INSTALLER_SHA256` of 64 hexadecimal digits, or runs no `sha256sum --check` before the
  line that runs the installer;
- has no `SHA256SUMS` beside it.

It fails too where `NUC_VERSION` is older than the `minimum` of `nuc.toml`. It fails where a job
of `.github/workflows/checks.yml` that runs `scripts/test-git-hooks.sh`,
`scripts/test-normalize-remap.sh`, or `scripts/test-ready-for-main.sh` does not run
`.github/nuc/install.sh` before it.

Evidence: the second review of #148, the take-up of NUC v0.12.1, named as a lesser finding that no
check holds the clauses of `.github/nuc/install.sh`, such as its `sha256sum --check`, as
`scripts/check-container.sh` holds the ShellCheck installer's. The hand-off of #148 left it under
*Doubts*. NUC-hooks-run-nuc §4 asks that CI verify the release against its checksums, and its
*Enforcement* leaves to review whether each job that runs a hook installs `nuc`.

## Acceptance criteria

- [ ] Given the tree as it stands, when the check runs, then it passes.
- [ ] Given `.github/nuc/install.sh` with its `sha256sum --check` line removed, when the check
      runs, then it fails, naming the file and the missing step.
- [ ] Given `.github/nuc/install.sh` that fetches the installer by a tag instead of
      `NUC_COMMIT`, or names a commit or a SHA-256 of the wrong length, when the check runs, then
      it fails, naming the file and the field.
- [ ] Given a `NUC_VERSION` below the `minimum` of `nuc.toml`, when the check runs, then it
      fails, naming both.
- [ ] Given the `shell` job of `.github/workflows/checks.yml` without its step that runs
      `.github/nuc/install.sh`, when the check runs, then it fails, naming the job.
- [ ] Given the check's cases, when its self-test runs, then it reads them from a table under
      `scripts/fixtures/`, and `scripts/check-all.sh` and the **Checks** workflow run the check
      after its self-test.

## Read first

- Touches: the check script the human chooses as the host, its self-test, its table under
  `scripts/fixtures/`, `scripts/check-all.sh`, `.github/workflows/checks.yml`; reads
  `.github/nuc/install.sh`, `.github/nuc/SHA256SUMS`, `nuc.toml`
- NUC-hooks-run-nuc §4; NUC-checks-are-bash; SEC-actions-pinned-by-sha;
  DEV-container-adds-bun-rust-shellcheck, *Enforcement*, the golden path of the ShellCheck
  installer's rules in `scripts/check-container.sh` (rule 6).
- `docs/CONVENTIONS.md`: *A check's cases are a table*, *A check fails on what it cannot read*.

## Blocked by

- None (can start immediately)

## Mode

with the human: the check and its self-test are `scripts/check-*.sh` and `scripts/test-check-*.sh`,
and the workflow is under `.github/`, protected parts of DEV-implementer-and-fresh-reviewer. The
human chooses the host of the check: `scripts/check-container.sh`, whose ADR does not name the nuc
installer, or a new script of its own.
