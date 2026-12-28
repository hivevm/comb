# DEV-container-lints-every-script: The Dev Container adds Bun and a pinned ShellCheck release, which CI's one job installs too and declared checks run on every script, and takes Rust as a locked Feature

- **Status:** 🟢 accepted
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** `.devcontainer/`, `.vscode/launch.json`, `.vscode/extensions.json`, the job `checks` of `.github/workflows/checks.yml`, which sets up the toolchain, the ShellCheck `[[check]]` tables of `nuc.toml`, `scripts/check-container.sh`, `scripts/test-check-container.sh`, and `.github/workflows/devcontainer.yml`
- **Supersedes:** [DEV-container-and-ci-share-shellcheck](DEV-container-and-ci-share-shellcheck.md)

## Context

The specification asks for a Docker-based Dev Container in VS Code with Bun, Rust stable, and
wasm-pack, and lets Node.js run only what does not yet run on Bun
([Constraints](../SPECIFICATION.md#constraints)).
[DEV-toolchain-declared-to-nuc](DEV-toolchain-declared-to-nuc.md) names what runs:
Bun for installing, building, and testing, the Playwright test runner included, Rust with clippy
and rustfmt, wasm-pack as a development dependency pinned by `bun.lock`, and Chromium for the
browser tests. Nothing of it runs on Node.js. G-9 asks for the example to start from a VS Code
launch configuration and open in the browser.

[NUC-container-hides-host-daemon](NUC-container-hides-host-daemon.md) keeps the host's container
engine out of reach and locks the Features by `.devcontainer/devcontainer-lock.json`. It leaves the
base image, the Features, and the toolchain to the project. What a Dockerfile installs with its own
commands is outside that lock, so the lock holds only where the toolchain comes as Features. The
official Feature for Rust takes a version, additional targets, and components. No official Feature
installs Bun; a community Feature does, at version 0.0.1. The official `oven/bun` image carries the
Bun binary and can be pinned by digest, and so can the base image
`mcr.microsoft.com/devcontainers/base:debian`.

The container has no browser window. The example's development server runs inside it; VS Code
forwards its port and can open the forwarded address in the host's browser. The VS Code extensions
for ESLint and Prettier run on the Node.js that VS Code itself ships, not on one in the container.

The shell lint has to give the same verdict in the container and in CI, or the local gate of
[NUC-checks-run-by-nuc §3](NUC-checks-run-by-nuc.md) promises less than CI holds. Left to their
packages, the two differ: the base image's Debian archive carries ShellCheck 0.10.0, and the runner
behind `ubuntu-latest`, Ubuntu 26.04 since November 2026, carries 0.11.0. On 2026-11-08 the
self-test of `scripts/check-commits.sh` passed the shell lint in the container and failed it in CI,
where 0.11 reported SC2329, a code 0.10 does not know (f6c062da). The runner's release also moves
with its image without a change in this repository.

ShellCheck publishes static binaries for Linux on x86_64 and aarch64 with each GitHub release. The
release ships no checksum file, but GitHub records a SHA-256 digest for each asset of the release,
and a download recomputes it. The binary needs no library and no package manager.

CI ran the shell lint in a `shell` job of its own, and that job installed ShellCheck. Since NUC
v0.13.1, [NUC-host-is-an-adapter §4](NUC-host-is-an-adapter.md) has CI run every check in one job,
which calls `scripts/check-all.sh`. The job that installs ShellCheck is now the one that sets up
the whole toolchain.

Since NUC v0.15.0 the template ships no `scripts/`, and with it went `scripts/check-shell.sh`, the
shell lint that printed the version of the ShellCheck it ran. The job runs `nuc gate --ci` in
place of the runner. The release notes have a project lint its own scripts by a `[[check]]` of
`nuc.toml` that runs ShellCheck, beside the template's `[[check]]` on the scripts it keeps. Both
call the `shellcheck` they find on `PATH`.

Comb's table names each of its scripts by hand. A script added and left out of the table goes
unlinted, and only the review of its change would notice. The hand-off of the take-up of v0.15.0
named this a doubt. `scripts/check-container.sh` already reads the files this decision names. Read
beside them, the tables of `nuc.toml` make clause 4 a rule a check decides. Nothing else of the
decision this ADR replaces changes.

## Decision

We will build the Dev Container from a Dockerfile that adds Bun and one pinned ShellCheck release,
which CI's one job installs too. Rust comes as a locked Feature, and Node.js is left out.

1. **Dockerfile.** The Dockerfile names `mcr.microsoft.com/devcontainers/base:debian` by digest.
   It copies `bun` from `oven/bun:1.4.3-debian` by digest, and links `bunx` to it.
2. **ShellCheck.** `.devcontainer/install-shellcheck.sh` is the one place that names the
   ShellCheck release.
   - It names the version, 0.11.0, and the SHA-256 of the Linux archive for x86_64 and for
     aarch64.
   - It downloads the archive of the machine's architecture from the ShellCheck release on GitHub.
   - It must check the archive against its SHA-256 before it unpacks anything.
   - It must refuse an architecture it names no SHA-256 for.
   - It installs the binary into the directory its argument names.
3. **Both run it.** The Dockerfile runs the install script into `/usr/local/bin`. The job
   `checks` of `checks.yml` runs it before its step `nuc gate --ci`, into a directory ahead of the
   runner's own ShellCheck on `PATH`. That job must use no action to install ShellCheck.
4. **Lint.** `[[check]]` tables of `nuc.toml` run `shellcheck` on every tracked `*.sh` file of the
   tree, the template's and Comb's own.
5. **Verified downloads.** The Dockerfile must fetch nothing from the network by its own command.
   The Dockerfile must install no package from an archive it marks as trusted without a signature.
6. **Features.** The definition takes `rust:1` with version `stable`, target
   `wasm32-unknown-unknown`, and components `rust-analyzer`, `rust-src`, `rustfmt`, and `clippy`.
   It takes `github-cli:1` as well.
7. **After creation.** The container runs `bun install` from `bun.lock`. Then Playwright's
   installer adds Chromium and its system libraries.
8. **Extensions.** The definition names ESLint, Prettier, rust-analyzer, Even Better TOML,
   Playwright, and Bun. Git support is VS Code's own.
9. **Example.** `.vscode/launch.json` holds *Example: metric tree*. It runs `bun run example`,
   waits for the development server, and opens its forwarded address in the host's browser.

**Out of scope:**

- access to containers from inside, a decision of its own;
- how the lock file, the digests, and the ShellCheck release are refreshed;
- the CI image beyond ShellCheck, which sets up the same versions by its own means.

## Latitude

None.

## Alternatives considered

The container:

- **Node.js 24 as a Feature, as Playwright's fallback runtime** — but
  [DEV-toolchain-declared-to-nuc](DEV-toolchain-declared-to-nuc.md) runs Playwright on
  Bun without it, so it would only enlarge the container.
- **Everything installed by the Dockerfile**, Rust and wasm-pack by their install scripts — one
  file to read, but outside the lock of
  [NUC-container-hides-host-daemon](NUC-container-hides-host-daemon.md), and with an install script
  fetched from the network at build time.
- **The community Bun Feature** — fits the Features model, but at version 0.0.1 from a single
  author it is a supply-chain risk without a gain over the official image.
- **Bun's install script** — the documented way, but it fetches and runs a script at build time;
  the official image pinned by digest yields the same binary without one.
- **An image built from `oven/bun` as the base** — Bun in place, but the user, sudo, and
  conventions of the Dev Containers base images would have to be rebuilt.
- **wasm-pack installed with `cargo install`** — no npm package, but a long compile on every
  rebuild, and its version outside `bun.lock`.

ShellCheck:

- **A `shell` job of its own that installs ShellCheck**, as before NUC v0.13.1 — it ran the lint
  apart from the toolchain, but NUC-host-is-an-adapter §4 allows one job.
- **ShellCheck from the base image's Debian archive, CI's from the runner image** — no script and
  no download, but Debian and Ubuntu move their releases apart: the state that failed on
  2026-11-08.
- **CI's ShellCheck pinned to the container's, 0.10.0** — the older release, and the runner still
  ships its own beside it; it lints by codes CI's image has already moved past.
- **A ShellCheck action from the Marketplace** — a third party between the release and the job,
  pinned by SHA, but its own download of ShellCheck is not held by the pin of this repository.
- **The ShellCheck image `koalaman/shellcheck` copied with `COPY --from` by digest** — the Bun
  pattern, but CI would need the image too, or a second place that names the version.
- **`ADD --checksum` in the Dockerfile** — Docker verifies the download itself, but CI cannot run
  the Dockerfile's line, so the version would stand in two places.
- **A check that compares two pins** — two places to bump, where one script both read needs no
  comparison.

The lint's coverage:

- **Review alone, as before** — no code, but nothing reminds a reviewer of a script left out.
- **A script that lints every tracked `*.sh` in place of the hand list** — no list to keep, but it
  lints the template's scripts a second time. It also puts a script of its own between the gate
  and ShellCheck.

## Sources / Prior art

- Dev Container Feature for Rust, with its `targets` and `components` options —
  <https://github.com/devcontainers/features/tree/main/src/rust>.
- Docker Hub `oven/bun`, tag `1.4.3-debian`, digest
  `sha256:923bedb355f7746666659f71e724998159a5c8c54bd1cb1030e1975a0698415b` (checked 2026-10-17);
  Microsoft Container Registry `devcontainers/base:debian`, pinned by the digest the Dockerfile
  names.
- Community Bun Feature `ghcr.io/shyim/devcontainers-features/bun`, tag `0.0.1` (checked
  2026-10-17).
- Rust stable 1.99.1 (checked 2026-10-17).
- VS Code, `serverReadyAction` in launch configurations —
  <https://code.visualstudio.com/docs/debugtest/debugging-configuration>.
- ShellCheck release v0.11.0, published 2025-08-04, the latest on 2026-11-25 —
  <https://github.com/koalaman/shellcheck/releases/tag/v0.11.0>.
- The SHA-256 digests GitHub records for its assets, read from
  <https://api.github.com/repos/koalaman/shellcheck/releases> and recomputed from a download on
  2026-11-25:
  - `shellcheck-v0.11.0.linux.x86_64.tar.gz`:
    `b7af85e41cc99489dcc21d66c6d5f3685138f06d34651e6d34b42ec6d54fe6f6`;
  - `shellcheck-v0.11.0.linux.aarch64.tar.gz`:
    `68a8133197a50beb8803f8d42f9908d1af1c5540d4bb05fdfca8c1fa47decefc`.
- GitHub's runner images: `ubuntu-latest` is Ubuntu 26.04 from November 2026, which ships
  ShellCheck 0.11.0-2; Ubuntu 24.04 ships 0.9.0-1 —
  <https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2604-Readme.md>,
  <https://github.com/actions/runner-images/issues/14748>. The run of the `shell` job of
  2026-11-23 on `main` reports the image `ubuntu-26.04`, version 20261116.202.1.
- The ShellCheck of the base image's Debian archive: `shellcheck --version` named 0.10.0 in the Dev
  Container on 2026-11-25.

## Consequences

- Positive: every runtime and toolchain version is pinned: the images by digest, the Feature by the
  lock, ShellCheck by its install script, the JavaScript tools by `bun.lock`.
- Positive: one JavaScript runtime in the container, and the example starts with one click in
  VS Code and opens in the host's browser.
- Positive: the container and CI lint with one release, so a green local lint predicts
  CI's, and a new runner image no longer moves it.
- Positive: one file names the ShellCheck version and its digests, and a bump changes that file
  alone.
- Negative / trade-offs: three places pin versions, the Dockerfile, the lock, and the install
  script; a digest goes stale without a process that refreshes it, and a maintainer bumps the
  ShellCheck version and its two digests by hand.
- Negative / trade-offs: the container carries Bun, Rust, and Chromium, and takes minutes to build
  the first time; its build and each run of the job download about 3 MB of ShellCheck from
  GitHub.
- Negative / trade-offs: an editor extension that expects Node.js on the container's `PATH` does
  not find it; none of those listed above is known to.
- Negative / trade-offs: a host outside the container lints with whatever ShellCheck it has;
  `shellcheck --version` shows which, since no line of the lint names it any more.
- Follow-ups: how the digests and the ShellCheck release are refreshed, for instance by
  Dependabot's Docker ecosystem.

## Enforcement

- `scripts/check-container.sh` runs in `nuc gate`, beside its self-test
  `scripts/test-check-container.sh`, each by a `[[check]]` of `nuc.toml`. It fails when:
  - the Dockerfile's `FROM` or `COPY --from` names an image without a digest (clause 1);
  - `.devcontainer/install-shellcheck.sh` names no version, or no SHA-256 for x86_64 or aarch64,
    or runs no `sha256sum --check` (clause 2);
  - the Dockerfile does not run the install script, or installs ShellCheck from a package
    (clause 3);
  - a line of the Dockerfile other than a `FROM` or a `COPY`, comments aside, contains a URL
    scheme, `[a-zA-Z][a-zA-Z0-9+.-]*://` (clause 5);
  - a command of a `RUN` runs a program whose base name is `curl` or `wget`, through `sudo` or
    `env` as well (clause 5);
  - an `ADD` names a source that starts with `git@` (clause 5);
  - the Dockerfile marks an archive as trusted, or allows an unauthenticated package (clause 5);
  - a file `git ls-files '*.sh'` lists is named by no `[[check]]` of `nuc.toml` whose label
    starts with `ShellCheck` (clause 4);
  - `devcontainer.json` builds from anything but `.devcontainer/Dockerfile`, or names a Node.js
    Feature.
- The job `checks` of `checks.yml` runs the install script before the gate step (clause 3).
- The workflow `.github/workflows/devcontainer.yml` builds the container as a smoke test. It runs
  `bun --version`, `cargo --version`, `rustup target list --installed`, and
  `shellcheck --version`. It asserts the pinned Bun, the WebAssembly target, and the ShellCheck
  version the install script names. It asserts that `node` is not on `PATH`.
- The self-test and the workflow each cite this ADR with a `Verifies:` marker.
- The rules `devcontainer/*` of `nuc` hold the Features and the lock of
  [NUC-container-hides-host-daemon](NUC-container-hides-host-daemon.md).

**Not mechanically decidable:** that the job puts the installed ShellCheck ahead of the
runner's on `PATH` (clause 3). Review holds it. Review holds as well:

- that the install script checks the archive before it unpacks anything, and refuses an
  architecture it names no SHA-256 for (clause 2);
- that no action of the job installs ShellCheck (clause 3).
