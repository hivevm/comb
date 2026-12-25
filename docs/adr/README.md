# Architecture Decision Records

This directory contains all Architecture Decision Records (ADRs) for this project. Accepted ADRs are
**binding** for humans and coding agents alike (see [`AGENTS.md`](../../AGENTS.md) in the repository
root). ADRs derive from the specification in [`docs/SPECIFICATION.md`](../SPECIFICATION.md).

## Mechanics

The rules live in three `NUC-` ADRs.
[NUC-decisions-are-proposed-then-accepted](NUC-decisions-are-proposed-then-accepted.md) decides
when an ADR is written, how it is developed, who flips its status, and that an accepted one is
immutable. [NUC-adrs-are-named-by-category](NUC-adrs-are-named-by-category.md) decides how it is
named, cited, superseded, and indexed. [NUC-base-is-fixed](NUC-base-is-fixed.md) decides the fixed
base. This section carries only the mechanics of the record;
[`scripts/check-docs.sh`](../../scripts/check-docs.sh) names in its header which of them it
verifies.

- **File.** Copy [`template.md`](template.md) to `<CAT>-<slug>.md` and head it
  `# <CAT>-<slug>: <title>`, the category from the [list](#categories). The identifier follows
  [NUC-adrs-are-named-by-category §1](NUC-adrs-are-named-by-category.md).
- **Wording.** The *Decision* and the *Enforcement* follow the writing rule of
  [`AGENTS.md` §4](../../AGENTS.md#4-working-style).
- **Index.** The tables below follow
  [NUC-adrs-are-named-by-category §5](NUC-adrs-are-named-by-category.md). A row lets a reader
  route a change to the decisions that bind it without opening the file.
- **Supersession.** The successor's `Supersedes` field and the old ADR's status line
  `⚪ superseded by <CAT>-<slug>` name each other, as
  [NUC-adrs-are-named-by-category §4](NUC-adrs-are-named-by-category.md) says. One ADR that
  supersedes several shrinks the set an agent reads, while the old files stay until a
  normalization
  ([NUC-decisions-are-proposed-then-accepted §6](NUC-decisions-are-proposed-then-accepted.md)).
- **Normalization.** The rules are
  [NUC-decisions-are-proposed-then-accepted §8](NUC-decisions-are-proposed-then-accepted.md), and
  the order of work is the `normalize` skill. Its map script moves the references.
- **Citations.** What counts as a citation, and its form in Markdown, is
  [NUC-adrs-are-named-by-category §6](NUC-adrs-are-named-by-category.md).

## Index

**The base:** the template's `NUC-` ADRs in this directory, each named with its blob in
[`NUC.blobs`](NUC.blobs), as `AGENTS.md` is. They bind like any ADR in force, and a project
extends or narrows a clause in an ADR of its own, never edits one
([NUC-base-is-fixed §1](NUC-base-is-fixed.md)).

### Categories

The category of an identifier says what its decision is about
([NUC-adrs-are-named-by-category §2](NUC-adrs-are-named-by-category.md)). The fixed ones:

- **NUC** — the template's own ADRs, reserved to the template repository.
- **SEC** — security.
- **OPS** — build, release, deployment, and operation.
- **API** — interfaces the system offers and consumes, adapters among them.

The project's own follow here, each in the same form with one line on what it holds:

- **ARCH** — the shape of the code: the engine as functional core, the shell around it, the store,
  and how the engine keeps its graph.
- **REN** — what the canvas draws and how: the scene, the levels of detail, node content, node
  shapes, and the renderer.
- **PERF** — the benchmark that decides every performance claim, and how it measures.
- **DEV** — the working environment: the agents' harness, the toolchain, and the Dev Container.

**Status legend:** 🟢 accepted · 🟡 proposed · 🔴 rejected · ⚪ superseded

### Binding

The decisions in force: accepted, and proposed ones that bind the work implementing them. This
is the table a session reads.

| ADR | Title | Applies to | Status |
|-----|-------|------------|--------|
| [SEC-actions-sha-checked-by-adapter](SEC-actions-sha-checked-by-adapter.md) | Workflows reference actions by full commit SHA, which a check of the GitHub adapter holds and Dependabot keeps current | every `uses:` line under `.github/workflows/`, `.github/dependabot.yml`, `scripts/host/github/check-action-refs.sh`, and `scripts/host/github/sensor-action-refs.sh` | 🟢 accepted |
| [SEC-actions-sha-checked-in-github](SEC-actions-sha-checked-in-github.md) | Workflows reference actions by full commit SHA, which a declared check of `.github/scripts/` holds and Dependabot keeps current | every `uses:` line under `.github/workflows/`, `.github/dependabot.yml`, `.github/scripts/check-action-refs.sh` and its `[[check]]` in `nuc.toml` | 🟡 proposed |
| [SEC-no-container-engine](SEC-no-container-engine.md) | The work inside the Dev Container reaches no container engine | `.devcontainer/`, every test that would need a service or a container, `scripts/check-container.sh`, `scripts/test-check-container.sh`, and `.github/workflows/devcontainer.yml` | 🟢 accepted |
| [SEC-no-secrets-in-repository](SEC-no-secrets-in-repository.md) | The repository holds no secrets and relies on GitHub's baseline | the repository, its CI workflows, and the repository settings | 🟢 accepted |
| [SEC-pixijs-without-eval](SEC-pixijs-without-eval.md) | Comb installs PixiJS's code generation without eval before it creates a renderer | `createComb` in `packages/comb/src/api/`, how `packages/comb` imports `pixi.js`, and every host application that embeds Comb | 🟢 accepted |
| [OPS-measuring-workflows-gate-nothing](OPS-measuring-workflows-gate-nothing.md) | A workflow that measures what the local gate cannot is no gate, and a script a listed one runs counts where that one runs | the `# Not a gate:` and `# On instruction:` lines of `scripts/check-all.sh`, the rule `docs/check-lists` of `scripts/check-docs.sh` and its cases in `scripts/fixtures/check-docs-record.txt`, the rule `github/check-lists` of `scripts/host/github/check-github.sh` and its cases in `scripts/host/github/fixtures/check-github.txt`, `scripts/lib/nested.sh`, `.github/workflows/benchmark.yml`, `.github/workflows/mutation.yml`, `.github/workflows/devcontainer.yml` | 🟢 accepted |
| [OPS-measuring-workflows-named-not-gates](OPS-measuring-workflows-named-not-gates.md) | A workflow that measures what the local gate cannot is no gate, and nuc.toml names it | the key `not_gates` of `nuc.toml`, the scripts no `[[check]]` of `nuc.toml` declares, the rule `github/check-lists`, `.github/workflows/benchmark.yml`, `.github/workflows/mutation.yml`, `.github/workflows/devcontainer.yml` | 🟡 proposed |
| [API-bridge-counts-index-builds](API-bridge-counts-index-builds.md) | Structured data crosses the bridge as generated serde types, a load as columns, and coordinate streams as views on engine-owned buffers | `crates/engine-wasm/`, `packages/comb/src/bridge/`, the snapshot of a load in `packages/comb/src/api/snapshot.ts`, the script that writes the corpus of its columns in `packages/comb/src/api/corpus.ts`, every value that crosses between them, the node views of `packages/comb/src/store/`, and the readers of a node's size in `packages/comb/src/render/connectors.ts`, `packages/comb/src/render/particles.ts`, `packages/comb/src/render/nodes.ts`, `packages/comb/src/api/index.ts`, and `packages/comb/src/api/changes.ts`; and the parts of a node shape the engine computes in `crates/engine/src/shape.rs` and the shell asks for in `packages/comb/src/render/scene.ts`; and the height a resize gives back in `packages/comb/src/interaction/resize.ts`; and the count of index builds `packages/comb/src/testing.ts` hands the benchmark in `bench/run.ts` | 🟢 accepted |
| [API-edges-dock-nodes-or-edges](API-edges-dock-nodes-or-edges.md) | An edge's end docks on a connector, on a node's outline, or on another edge, and an edge carries a list of edge labels | the edge paths of `crates/engine/src/geometry.rs`, the point where a loop's end meets a node shape's outline in `crates/engine/src/shape.rs`, the edge records of `crates/engine/src/graph.rs`, the edge fields of `crates/engine-wasm/` and of `EdgeData` in `packages/comb/src/store/`, `CombOptions`, `addEdge`, and `updateEdge` in `packages/comb/src/api/`, the connect gesture of `packages/comb/src/interaction/`, and the connectors layer and the edge labels of `packages/comb/src/render/` | 🟢 accepted |
| [API-edits-report-companion-moves](API-edits-report-companion-moves.md) | Comb applies edits at once, reports each as a typed change, and lets the host application veto a user's edit | `CombOptions` and the `Comb` interface in `packages/comb/src/api/`, the change types `comb` exports, the store's actions in `packages/comb/src/store/`, the gestures of `packages/comb/src/interaction/` that change the graph, and the fields of `NodeData` for containers, regions, border nodes, companions, and resizing | 🟢 accepted |
| [API-export-apply-change](API-export-apply-change.md) | Comb exports the function that applies a change to the host application's copy of the graph | the exports of `packages/comb/src/index.ts`, the change types and the patch merge of `packages/comb/src/api/`, and every host application that keeps a copy of the graph from `onChange`, `examples/metric-tree/src/main.ts` and `examples/uml/src/diagram.ts` among them | 🟢 accepted |
| [API-host-asks-world-box](API-host-asks-world-box.md) | The host application asks Comb the world box of a node or a region by its identifier | the `Comb` interface in `packages/comb/src/api/`, and every host application that places nodes by the box of a node or a region, `examples/uml/src/diagram.ts` among them | 🟢 accepted |
| [API-host-hands-comb-engine](API-host-hands-comb-engine.md) | The host application hands Comb the engine's WebAssembly; Comb requests nothing itself | `createComb` and `CombOptions` in `packages/comb/src/api/`, the loading of the engine in `packages/comb/src/bridge/`, the exports of `packages/comb/package.json`, the library build, and `scripts/check-bundle.sh` | 🟢 accepted |
| [API-shell-mistake-refused-as-shells](API-shell-mistake-refused-as-shells.md) | A number the shell computes is refused as the shell's mistake, never as malformed graph data | the refusals of the exports `hit`, `moveLabel`, `query`, and `translate` of `crates/engine-wasm/`, their generated types in `packages/comb/src/bridge/`, and the callers of those exports in `packages/comb/src/interaction/` and `packages/comb/src/render/` | 🟢 accepted |
| [API-trapped-engine-is-lost](API-trapped-engine-is-lost.md) | A trapped engine is lost for the page; Comb refuses every later call with a typed error and tells the host application | `packages/comb/src/bridge/`, `createComb` and the `Comb` interface in `packages/comb/src/api/`, the error types `comb` exports, and the render's animation frame | 🟢 accepted |
| [ARCH-border-nodes-and-companions](ARCH-border-nodes-and-companions.md) | A border node sits on a side of the node it is attached to, at an offset along that side, and moves with it, and a companion moves with the border node it rides | border nodes and companions in `crates/engine/src/graph.rs`, `crates/engine/src/shape.rs`, `crates/engine-wasm/`, and `packages/comb/src/store/`, their drawing in `packages/comb/src/render/`, and their drag in `packages/comb/src/interaction/` | 🟢 accepted |
| [ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md) | The engine edits its graph in place, one node or edge at a time, reuses freed slots, nests nodes in containers, and draws containers below the other nodes | `crates/engine/src/graph.rs`, `crates/engine/src/spatial.rs`, the exports of `crates/engine-wasm` that add and remove nodes and edges, the order in which `packages/comb/src/render/` binds node views and particles, and the map from identifiers to slots and the per-slot lists of `packages/comb/src/store/` | 🟢 accepted |
| [ARCH-store-helpers-serve-both-writers](ARCH-store-helpers-serve-both-writers.md) | The graph's structure and what the pointer is over live in a vanilla Zustand store, and the graph's coordinates in the engine | `packages/comb/src/store/`, the state `packages/comb/src/interaction/` keeps between pointer events, and every module that reads or writes the state of the graph or the viewport | 🟢 accepted |
| [ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md) | A pure Rust engine as functional core, a TypeScript shell around it, and one workspace for each example | the directory layout, `crates/`, `packages/`, `examples/`, and every import between their modules | 🟢 accepted |
| [ARCH-regions-are-container-slots](ARCH-regions-are-container-slots.md) | A node's regions are containers the engine keeps in slots of their own, inside the node they divide | the regions of a node in `crates/engine/src/graph.rs`, `crates/engine-wasm/`, and `packages/comb/src/store/`, the drawing of regions in `packages/comb/src/render/`, and the drag of a line between regions in `packages/comb/src/interaction/` | 🟢 accepted |
| [REN-moving-layer-uploads-each-change](REN-moving-layer-uploads-each-change.md) | A drag, or an edit at the far level, redraws what it changed in a moving layer | the scene's culling and binding in `packages/comb/src/render/`, the edge meshes of `crates/engine` and `crates/engine-wasm` and their export in `packages/comb/src/bridge/`, the store's signals of a move and of an added node in `packages/comb/src/store/`, the node drag of `packages/comb/src/interaction/`, and what `work()` and `gpuEdgeIndices` of `packages/comb/src/testing.ts` count and read of the edge mesh | 🟢 accepted |
| [REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md) | Node content is a closed set of elements in rows laid out by the engine, and one hit test finds the target on top | the node-content types of `crates/engine` and `crates/engine-wasm`, their generated TypeScript definitions in `packages/comb`, the layout functions of the engine, the drawing of node content in `packages/comb/src/render/`, the report of a click on a content element in `packages/comb/src/api/`, the hit test of `crates/engine/src/graph.rs` and its export in `crates/engine-wasm/`, the label extents the render layer of `packages/comb/src/render/` hands the engine, the press and hover of `packages/comb/src/interaction/`, `Comb.heightOf` in `packages/comb/src/api/` with its export in `crates/engine-wasm/`, and the host applications that place nodes by their height, `examples/metric-tree` among them | 🟢 accepted |
| [REN-node-shapes-cover-uml](REN-node-shapes-cover-uml.md) | A node is drawn and hit in a node shape from a closed set the engine owns | the node fields of `crates/engine-wasm/` and of `NodeData` in `packages/comb/src/store/`, the node-shape geometry of `crates/engine`, the layout of content and `heightOf` in `crates/engine/src/content.rs` and `packages/comb/src/api/`, the hit test of `crates/engine/src/graph.rs`, and the drawing of nodes in `packages/comb/src/render/` | 🟢 accepted |
| [REN-virtualized-nested-scene](REN-virtualized-nested-scene.md) | A virtualized scene graph with culling by the engine and three levels of detail, containers drawn below the edges, nodes bound in the engine's order | `packages/comb/src/render/`, and the exports of `crates/engine` and `crates/engine-wasm` that answer spatial queries and compute edge geometry | 🟢 accepted |
| [REN-webgl2-or-canvas-fallback](REN-webgl2-or-canvas-fallback.md) | Comb draws with WebGL2, and on Canvas 2D only where the host application opts in | `createComb` and `CombOptions` in `packages/comb/src/api/`, the error types `comb` exports, and the edges layer in `packages/comb/src/render/` | 🟢 accepted |
| [PERF-benchmark-judges-q1-q2](PERF-benchmark-judges-q1-q2.md) | The benchmark measures a named graph, from the call of `createComb` to the first frame against Q-2, and against baselines per graph and runner kind | Q-2 in `docs/SPECIFICATION.md`, `bench/run.ts`, `bench/compare.ts`, `bench/options.ts`, `bench/load.ts` and their tests under `bench/`, the baselines under `bench/baselines/`, `.github/workflows/benchmark.yml`, the query of the metric tree's example in `examples/metric-tree/src/`, the load report of `examples/metric-tree/src/main.ts` and its test in `examples/metric-tree/e2e/example.spec.ts`, the **Benchmark** part of `README.md`, and the benchmark in `docs/ARCHITECTURE.md` | 🟢 accepted |
| [PERF-benchmark-splits-frame-time](PERF-benchmark-splits-frame-time.md) | The benchmark reports how each gesture's main-thread time divides among the engine, the render layers, and PixiJS's draw | the spans of `packages/comb/src/render/scene.ts`, their sums and the draw PixiJS times in `packages/comb/src/render/spans.ts`, the split `packages/comb/src/testing.ts` hands the benchmark, `bench/run.ts` and its tests under `bench/`, and the **Benchmark** part of `README.md` | 🟢 accepted |
| [PERF-benchmark-stands-in-on-host](PERF-benchmark-stands-in-on-host.md) | The benchmark can measure in a Chrome on the host, its page's CPU slowed by a factor its record names, as the reference machine's stand-in | `bench/run.ts` and its tests under `bench/`, `bench/compare.ts`, `.devcontainer/devcontainer.json`, and the **Benchmark** part of `README.md` | 🟢 accepted |
| [DEV-bun-vite-wasm-pack](DEV-bun-vite-wasm-pack.md) | TypeScript with Bun, Vite, Playwright, ESLint, and Prettier; Rust with wasm-pack, cargo test, clippy, and rustfmt | `package.json`, `bun.lock`, `Cargo.toml`, the lint and formatter configurations, `scripts/check-code.sh`, `scripts/check-all.sh`, `scripts/check-dependencies.sh`, `scripts/check-mutants.sh`, `crates/engine/mutants-missed.txt`, `bench/`, `playwright.config.ts`, `.github/workflows/`, and the **Build, Test & Run** section of `README.md` | 🟢 accepted |
| [DEV-toolchain-declared-to-nuc](DEV-toolchain-declared-to-nuc.md) | TypeScript with Bun, Vite, Playwright, ESLint, and Prettier; Rust with wasm-pack, cargo test, clippy, and rustfmt; their checks declared to `nuc gate` | `package.json`, `bun.lock`, `Cargo.toml`, the lint and formatter configurations, `scripts/check-code.sh`, the `[[check]]` tables of `nuc.toml`, `scripts/check-dependencies.sh`, `scripts/check-mutants.sh`, `crates/engine/mutants-missed.txt`, `bench/`, `playwright.config.ts`, `.github/workflows/`, and the **Build, Test & Run** section of `README.md` | 🟡 proposed |
| [DEV-commit-checks-on-instruction](DEV-commit-checks-on-instruction.md) | The checks on each commit of a branch run on a human's instruction, before its integration | `scripts/check-commits.sh`, its `# On instruction:` line in `scripts/check-all.sh`, and step 2 of the integration branches in `CONTRIBUTING.md` | 🟢 accepted |
| [DEV-commit-checks-stay-undeclared](DEV-commit-checks-stay-undeclared.md) | The checks on each commit of a branch run on a human's instruction, before its integration, and no `[[check]]` declares them | `scripts/check-commits.sh`, the `[[check]]` tables of `nuc.toml` that declare its self-test and leave it out, and step 2 of the integration branches in `CONTRIBUTING.md` | 🟡 proposed |
| [DEV-container-shares-shellcheck-with-ci](DEV-container-shares-shellcheck-with-ci.md) | The Dev Container adds Bun and a pinned ShellCheck release, which CI's one job installs too, and takes Rust as a locked Feature | `.devcontainer/`, `.vscode/launch.json`, `.vscode/extensions.json`, the job `checks` of `.github/workflows/checks.yml`, which sets up the toolchain, the version line of `scripts/check-shell.sh`, `scripts/check-container.sh`, `scripts/test-check-container.sh`, and `.github/workflows/devcontainer.yml` | 🟢 accepted |
| [DEV-container-and-ci-share-shellcheck](DEV-container-and-ci-share-shellcheck.md) | The Dev Container adds Bun and a pinned ShellCheck release, which CI's one job installs too and declared checks run, and takes Rust as a locked Feature | `.devcontainer/`, `.vscode/launch.json`, `.vscode/extensions.json`, the job `checks` of `.github/workflows/checks.yml`, which sets up the toolchain, the ShellCheck `[[check]]` tables of `nuc.toml`, `scripts/check-container.sh`, `scripts/test-check-container.sh`, and `.github/workflows/devcontainer.yml` | 🟡 proposed |
| [DEV-gh-login-outlives-rebuild](DEV-gh-login-outlives-rebuild.md) | The Dev Container keeps its GitHub login in the host's `~/.config/gh` | the mounts, `initializeCommand`, and `postStartCommand` of `.devcontainer/devcontainer.json`, `scripts/check-devcontainer.sh`, and `scripts/test-check-devcontainer.sh` | 🟢 accepted |
| [DEV-gh-login-kept-on-host](DEV-gh-login-kept-on-host.md) | The Dev Container keeps its GitHub login in the host's `~/.config/gh`, which a check of Comb's own holds | the mounts, `initializeCommand`, and `postStartCommand` of `.devcontainer/devcontainer.json`, `scripts/check-devcontainer-gh-login.sh`, `scripts/test-check-devcontainer-gh-login.sh`, `scripts/fixtures/check-devcontainer-gh-login.txt`, and their `[[check]]` tables in `nuc.toml` | 🟡 proposed |
| [DEV-harness-protects-host-adapter](DEV-harness-protects-host-adapter.md) | One agent implements, a fresh session reviews, and the protected parts, the host's adapter among them, stay with the maintainer | every change and every agent session in this repository, `docs/adr/`, `docs/SPECIFICATION.md`, `.github/CODEOWNERS`, and the tickets under `docs/plan/` | 🟢 accepted |
| [DEV-harness-protects-declared-checks](DEV-harness-protects-declared-checks.md) | One agent implements, a fresh session reviews, and the protected parts, the declared checks among them, stay with the maintainer | every change and every agent session in this repository, `docs/adr/`, `docs/SPECIFICATION.md`, `.github/CODEOWNERS`, `nuc.toml`, and the tickets under `docs/plan/` | 🟡 proposed |
| [DEV-tickets-integrate-on-feat-branch](DEV-tickets-integrate-on-feat-branch.md) | The tickets of a spec the human assigns to a `feat/` branch are claimed and worked there, one after another, their blockers closed on that branch | the frontier and the claim of a ticket whose spec the human assigned to a `feat/` branch, its ticket branch, and its integration on that branch | 🟢 accepted |
| [DEV-tickets-integrate-on-feat](DEV-tickets-integrate-on-feat.md) | The tickets of a spec the human assigns to a `feat/` branch are claimed and worked there, one after another, their blockers closed on that branch | the frontier and the claim of a ticket whose spec the human assigned to a `feat/` branch, its ticket branch, and its integration on that branch | 🟡 proposed |

### Superseded and rejected

The record of what was decided against or replaced: read one when a change touches what it
governed, to learn why the current decision stands. A row moves here in the change that
flips its status.

| ADR | Title | Applies to | Status |
|-----|-------|------------|--------|
| [ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md) | The graph's structure and what the pointer is over live in a vanilla Zustand store, and the graph's coordinates in the engine | `packages/comb/src/store/`, the state `packages/comb/src/interaction/` keeps between pointer events, and every module that reads or writes the state of the graph or the viewport | ⚪ superseded by ARCH-store-helpers-serve-both-writers |
| [DEV-container-adds-bun-rust-shellcheck](DEV-container-adds-bun-rust-shellcheck.md) | The Dev Container builds from a Dockerfile that adds Bun and a pinned ShellCheck release, which CI's shell lint runs too, and takes Rust as a locked Feature | `.devcontainer/`, `.vscode/launch.json`, `.vscode/extensions.json`, the CI job that sets up the toolchain, the `shell` job of `.github/workflows/checks.yml`, the version line of `scripts/check-shell.sh`, `scripts/check-container.sh`, `scripts/test-check-container.sh`, and `.github/workflows/devcontainer.yml` | ⚪ superseded by DEV-container-shares-shellcheck-with-ci |
| [SEC-actions-pinned-by-sha](SEC-actions-pinned-by-sha.md) | Workflows reference actions by full commit SHA, kept current by Dependabot | every `uses:` line under `.github/workflows/`, `.github/dependabot.yml`, `scripts/check-all.sh`, and the `sensors` job of `checks.yml` | ⚪ superseded by SEC-actions-sha-checked-by-adapter |
| [OPS-measuring-workflows-are-no-gate](OPS-measuring-workflows-are-no-gate.md) | A workflow that measures what the local gate cannot is no gate, and a script a listed one runs counts where that one runs | the `# Not a gate:` and `# On instruction:` lines of `scripts/check-all.sh`, the rule `docs/check-lists` of `scripts/check-docs.sh` and its cases in `scripts/fixtures/check-docs-record.txt`, `.github/workflows/benchmark.yml`, `.github/workflows/mutation.yml`, `.github/workflows/devcontainer.yml` | ⚪ superseded by OPS-measuring-workflows-gate-nothing |
| [DEV-implementer-and-fresh-reviewer](DEV-implementer-and-fresh-reviewer.md) | One agent implements, a fresh session reviews, and the protected parts stay with the maintainer | every change and every agent session in this repository, `docs/adr/`, `docs/SPECIFICATION.md`, `.github/CODEOWNERS`, and the tickets under `docs/plan/` | ⚪ superseded by DEV-harness-protects-host-adapter |
