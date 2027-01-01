# OPS-tags-publish-bundle-and-engine: An annotated tag vX.Y.Z on main releases the library bundle and the engine as assets of a GitHub release

- **Status:** 🟡 proposed
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** `.github/workflows/release.yml`, the `version` of `packages/comb/package.json`, the key `not_gates` of `nuc.toml`, `.github/scripts/check-workflow-permissions.sh`, and every tag of the repository
- **Supersedes:** [OPS-tags-release-library-and-engine](OPS-tags-release-library-and-engine.md)

## Context

A web page outside this repository wants to embed Comb, such as a page of a site built with Hugo
and served by GitHub Pages. Until now Comb reached a host application only as the workspace
package `comb`, which nobody outside the repository can install. No tag and no release exist.

What a host application needs is two files.

- **The library bundle.** `bun run build:lib` writes `packages/comb/dist/comb.js`, an ES module
  without PixiJS, which the host application brings itself (`pixi.js`, `pixi.js/browser`, and
  `pixi.js/unsafe-eval`, as SEC-pixijs-without-eval decides).
- **The engine.** wasm-pack writes `packages/comb/wasm/engine_bg.wasm`. The host application
  fetches it and hands it to `createComb`, as API-host-hands-comb-engine decides. The bundle does
  not inline it.

A file attached to a GitHub release is not served for a page of another origin to fetch. Its
download answers with a redirect, and neither the redirect nor its target sends a CORS header. The
target serves `application/octet-stream`, while `WebAssembly.instantiateStreaming` asks for
`application/wasm`.
So a site copies the assets of a release into its own files when it deploys, and serves them from
its own origin. The release is the versioned source of that copy.

NUC-releases-are-semver-tags decides the releases of the template, which the README's
`Template release` line names. It decides nothing about the releases of a derived project. Comb's
own versions are a series of their own, and the release line keeps naming the template's.

The human decided on 2026-12-31: the assets are the library bundle and the engine; CI builds them
when a tag is pushed; the first release is `v0.1.0`; a human pushes the tag.

A release builds and publishes. It decides nothing about a change. The rule `github/check-lists`
fails a job that runs more than `nuc gate --ci`, unless `not_gates` names its workflow.
OPS-no-gates-measure-or-publish names a publishing workflow there.

The build runs the install scripts and the build scripts of the dependencies. The token that can
create a release is kept from them.

OPS-tags-release-library-and-engine decided the same seven clauses, and its *Enforcement* left
clause 6 to review. The first review of the release workflow found `contents: write` granted
job-wide, in the workflow's one job, where the build could read it. The design revision of
2026-12-31 filed a check for it, which `.github/scripts/check-workflow-permissions.sh` now is. This
ADR restates that *Decision* unchanged and moves clause 6 from review to the check.

## Decision

We will release Comb by an annotated tag `vX.Y.Z` on `main` and attach its bundle and engine.

The tag starts a workflow. It builds a GitHub release with the library bundle, the engine, and
their checksums as assets.

1. **Tag.** A release is an annotated tag `vX.Y.Z` on a commit of `main`, versioned by SemVer
   2.0.0. The tag carries no pre-release suffix and no build metadata. Its version must equal the
   `version` of `packages/comb/package.json`.
2. **Cut.** Only a human pushes a release tag. A pull request moves the `version` of
   `packages/comb/package.json` first. The tag's annotation must say what changed for a host
   application. The release's notes are that annotation.
3. **Assets.** `.github/workflows/release.yml` must attach exactly three assets to the release:
   - `comb.js`, the library bundle that `bun run build:lib` writes;
   - `engine_bg.wasm`, the engine that `bun run build:engine` writes and `comb` exports as
     `comb/engine.wasm`;
   - `SHA256SUMS`, the SHA-256 checksums of both, in the form `sha256sum --check` reads.
4. **Refusal.** The workflow must refuse to release, before it builds, in each of these cases:
   - the tag is not of the form `vX.Y.Z`;
   - the tag is not annotated;
   - the tag's commit is not on `main`;
   - the tag's version differs from the package's.
5. **The gate's bundle.** The workflow must build the bundle with `scripts/check-bundle.sh`. A
   bundle that check fails must not be released.
6. **Write permission.** Only the job that creates the release may hold `contents: write`. That
   job must run no build and no script of the repository. It takes the assets from the job that
   built them.
7. **No gate.** The key `not_gates` of `nuc.toml` must name `.github/workflows/release.yml`, as
   OPS-no-gates-measure-or-publish decides.

**Out of scope:**

- a package on a registry such as npm;
- the deployment of a site that uses the assets, such as GitHub Pages with Hugo, which the site
  does, not Comb;
- the build of the examples as assets;
- which releases receive fixes;
- a changelog file.

## Latitude

None.

## Alternatives considered

- **A release built by hand with `gh release create`.** It is faster once. Each later release
  repeats the steps by hand, on whatever machine cuts it.
- **One job that builds and releases.** It is shorter. Every step of the build, the dependencies'
  install scripts among them, could read a token that creates releases and tags.
- **Only the engine as an asset.** A page cannot use the engine without Comb's JavaScript.
- **The built examples as an asset too.** They are demonstrations, not what a host application
  embeds. A site that shows an example builds its own page around the library bundle.
- **A package on npm.** A CDN such as jsDelivr would then serve both files across origins with the
  right media type. It needs a public package name, a registry account, and a token among the
  host's secrets. Nobody asked for it yet. The release does not block it later.
- **A page that loads the assets straight from the release.** The browser refuses the fetch across
  origins, and streaming instantiation refuses the media type, as the Context says.
- **The release built on every push to `main`.** Every merge would be a version. A tag keeps the
  version a human's decision.
- **Clause 6 held by review alone.** It needs no script. A review missed the job-wide write
  permission once, in the first draft of the workflow, and nothing would catch its return.
- **The release as a job of `checks.yml`.** The rule `github/check-lists` allows a job there only
  if it runs `nuc gate --ci` and nothing else.

## Sources / Prior art

- Semantic Versioning 2.0.0 — <https://semver.org/spec/v2.0.0.html>, item 4 on `0.y.z`.
- GitHub, *About releases* —
  <https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases>: a
  release is built on a tag and carries assets and notes.
- GitHub CLI, `gh release create --help` of gh 2.108.0, read on 2026-12-31: `--verify-tag`
  aborts when the tag does not exist on the remote, and `--notes-file` reads the notes from a
  file.
- MDN, `WebAssembly.instantiateStreaming()` —
  <https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/instantiateStreaming_static>:
  the response must carry the media type `application/wasm`.
- `nuc explain github/check-lists` of nuc 0.16.2: a job of a workflow under `not_gates` may run
  its own commands, each script one the gate runs.
- `curl -I -H 'Origin: …'` against a public release asset of `cli/cli` on 2026-12-31: a `302` from
  `github.com` and a `200` from `release-assets.githubusercontent.com`, neither with
  `Access-Control-Allow-Origin`, the second with `content-type: application/octet-stream`.
- actions/checkout issue 290 — <https://github.com/actions/checkout/issues/290>: a checkout of a
  pushed annotated tag may leave it lightweight, which is why the workflow fetches the tag again.

## Consequences

- Positive: a host application outside the repository gets Comb as two files of a named version,
  with checksums to verify them.
- Positive: a released bundle passed the same bundle check as the gate, so it keeps Q-3 and carries
  no seam of the test mode.
- Negative / trade-offs: the version stands in `packages/comb/package.json` and in the tag, and a
  pull request moves it before each release. The workflow refuses a tag that differs.
- Negative / trade-offs: the release workflow holds the one write permission of the repository's
  workflows, on its release job alone. The assets cross from the build job as an artifact.
- Negative / trade-offs: Comb's part ends at the release. Each site that shows Comb copies the
  assets into its own files when it deploys, such as a GitHub Pages site built with Hugo. Each
  page without a bundler also resolves the bare imports of `comb.js` itself, `pixi.js` and its two
  side modules, such as by an import map.
- Follow-ups: none.

## Enforcement

The workflow holds clauses 1, 3, 4, and 5 when it runs. Its first step refuses the tag of clause 4,
and `scripts/check-bundle.sh` fails the bundle of clause 5. The rule `github/check-lists` of `nuc`
fails the workflow's jobs unless `not_gates` names it, which holds clause 7.

`.github/scripts/check-workflow-permissions.sh`, a check of the gate, holds clause 6. It fails a
workflow that grants `contents: write` or `write-all` at its top. It fails a job other than the
release job that grants either. It fails a release job that uses `actions/checkout`, or an
action or a workflow of the repository. It fails a release job whose `run` names a command of the
list its header gives. That list names bun, cargo, the package managers, node, deno, python, and
make. It names a shell or `source` on a file, and a clone or checkout of a repository. It names a
path of the repository too. The check fails a workflow it cannot read in the layout it reads.
Review holds a command outside that list. Its self-test,
`.github/scripts/test-check-workflow-permissions.sh`, cites this ADR with a `Verifies:` marker
once this ADR is accepted.

**Not mechanically decidable:** only a pushed tag runs the release workflow, and no gate can push
one. Review holds that the workflow attaches exactly the assets of clause 3. That only a human
pushes a release tag (clause 2) rests on NUC-main-only-via-pr, which leaves every push to a
human's instruction.
