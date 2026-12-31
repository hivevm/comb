# Comb

[![Checks](https://github.com/hivevm/comb/actions/workflows/checks.yml/badge.svg)](https://github.com/hivevm/comb/actions/workflows/checks.yml)

**Comb** is a high-performance, interactive node-editor framework for the browser, built to stay
responsive with tens of thousands of nodes. The work is driven by a written **specification**
([`docs/SPECIFICATION.md`](docs/SPECIFICATION.md)) and **Architecture Decision Records**
([`docs/adr/`](docs/adr/)), so intent and the reasoning behind every structural choice stay
explicit and reviewable.

> For agent instructions, see [`AGENTS.md`](AGENTS.md), the single source of truth for all coding
> agents.

## Overview

Comb draws nodes, edges, connectors, and edge labels on a WebGL2 canvas with PixiJS and lets the
user create, connect, move, and delete them directly; every form for their attributes stays in the
host application's HTML. Geometry runs in a Rust engine compiled to WebAssembly. It is built for
developers whose web applications edit graphs of tens of thousands of nodes. The full problem
statement and goals live in [`docs/SPECIFICATION.md`](docs/SPECIFICATION.md), the vocabulary in
[`docs/GLOSSARY.md`](docs/GLOSSARY.md).

## Prerequisites

- [VS Code](https://code.visualstudio.com/) with the
  [Dev Containers](https://marketplace.visualstudio.com/items?itemName=ms-vscode-remote.remote-containers)
  extension, or any DevContainer-compatible IDE
- Docker / Podman (rootless) available on the host
- Outside the Dev Container: bash 4.4 or later for the template's scripts and their self-tests
  ([NUC-checks-run-by-nuc §6](docs/adr/NUC-checks-run-by-nuc.md)), which macOS does not ship, and
  [`nuc`](https://github.com/hivevm/nuc-tools/releases) for the git hooks
  ([NUC-hooks-and-index-run-nuc](docs/adr/NUC-hooks-and-index-run-nuc.md))

## Getting Started

1. Open the repository in VS Code and choose **Reopen in Container**. The Dev Container and the
   preconfigured agent extensions build automatically, and the container enables the repository's
   git hooks with the merge settings they rely on ([Git hooks](CONTRIBUTING.md#git-hooks)):
   nothing lands on `main` locally, the documentation checks run before a commit that stages a
   Markdown file and before a merge, and the checks before a push. Working outside the container?
   Run the commands listed there yourself, once per clone.
2. Authenticate your coding agent inside the container (for Claude Code: `claude login`), and
   the GitHub CLI with `gh auth login`. Both logins lie on the host, in `~/.claude` and
   `~/.config/gh`, which the container mounts, so they outlive a rebuild; the container sets `gh`
   up as git's credential helper on every start
   ([DEV-gh-login-kept-on-host](docs/adr/DEV-gh-login-kept-on-host.md)).
3. Start working with the agent. Drive the work from the specification and the ADRs.

## Build, Test & Run

Inside the Dev Container, which provides Bun, Rust, wasm-pack, and Chromium
([DEV-toolchain-declared-to-nuc](docs/adr/DEV-toolchain-declared-to-nuc.md),
[DEV-container-lints-every-script](docs/adr/DEV-container-lints-every-script.md)).
[`scripts/check-code.sh`](scripts/check-code.sh) runs, in order, the first three below, build, lint,
and test, the engine check before the tests, and then the bundle budget of Q-3 (`bun run build:lib`,
at most 300 kB gzipped without PixiJS). The checks that need no toolchain, the structural check of
[ARCH-one-workspace-per-example](docs/adr/ARCH-one-workspace-per-example.md), the dependency check,
the container check, the overview check of
[NUC-documents-are-fixed](docs/adr/NUC-documents-are-fixed.md), and the rules of `nuc`, among them
`comments/width`, which holds each comment line to 100 columns, run beside it in `nuc gate`, each
check with its self-test, as do the self-tests of the engine and the bundle checks.

- **Build:** `bun run build` — the engine with wasm-pack, the type check, and both examples
- **Test:** `bun run test` — `cargo test`, `bun test`, and the Playwright browser tests; it
  refuses to start on a missing engine or one older than a file under `crates/` that a build
  reads, than `Cargo.toml`, or than `Cargo.lock` (`scripts/check-engine.sh`), naming the file and
  `bun run build:engine`; so does `bun run dev`, which serves the example to Playwright
- **Lint:** `bun run lint` — rustfmt, clippy, ESLint, and Prettier
- **Checks on each commit:** `bash scripts/check-commits.sh feat/<topic> <branch>` — runs the
  checks that need no browser on every commit of the branch since `feat/<topic>`, each in a
  temporary worktree of its own, and names every commit and check that fails. It runs on a human's
  instruction, in step 2 of the integration branches in [`CONTRIBUTING.md`](CONTRIBUTING.md), and
  no `[[check]]` of `nuc.toml` declares it; the gate runs its self-test
  ([DEV-commit-checks-run-from-readme](docs/adr/DEV-commit-checks-run-from-readme.md))
- **Corpus:** `bun run corpus` — writes the columns the shell writes of each case of
  `packages/comb/src/bridge/corpus.ts` into `crates/engine-wasm/src/graph_data/corpus.rs.in`, which
  the bridge crate's tests include; `bun test` fails while that file is stale
- **Run:** `bun run example`, or the launch configuration **Example: metric tree** in VS Code,
  which opens the example in the host's browser; `?copies=3334` opens it with 50,010 nodes;
  `bun run example:uml`, or the launch configuration **Example: UML**, opens the UML example the
  same way (G-12)
- **Benchmark:** `bun run bench` — the example at 50,010 nodes and edges, each node with the content
  of its type, in Chromium: the time from the call of `createComb` to the first frame against Q-2
  (PERF-benchmark-judges-q1-q2), the time to that first frame from the load against the
  kind's baseline alone, and p95 frame times of drag, pan, zoom, and edits against Q-1, at the
  fitted view the example opens with and at each level of detail (`drag near` … `edit middle`),
  written with the content loaded, nodes by type and elements by kind, to
  `bench-results/latest.json`. The edits at the
  fitted view begin at its scale and position wherever the zoom before them stopped, and
  `edit.scale` records the scale they ran at. At 50,010 nodes the fitted view draws the far level,
  so `drag`, `pan`, and `edit` are far's and far adds only `zoom far`; `fitted` in the result names
  the level the fitted view draws, and a smaller graph whose fitted view is nearer times all four
  gestures at far as well. A gesture the kind's baseline lacks is reported as new and not judged.
  `BENCH_HEADED=1` opens a window that uses the machine's GPU, which is how the numbers on the
  reference machine are taken; `BENCH_COPIES` sets another size. `BENCH_GRAPH=shaped` measures the
  shaped graph instead of the metric tree
  ([PERF-benchmark-judges-q1-q2](docs/adr/PERF-benchmark-judges-q1-q2.md)): the same
  nodes and edges in the same columns and order, the nodes in the node shapes in turn, a filled one
  without content and a circle 64 wide, each centred on its row and column, the rows spaced for the
  tallest node so that no two overlap, every end docked on the outline, and a loop on one node in a
  hundred, which the example loads with `?graph=shaped`. The record names `graph`, and a run is
  compared only with baselines of its graph: the metric tree's under `bench/baselines/<kind>.json`,
  the shaped graph's under `bench/baselines/<kind>.shaped.json`. The Dev Container has no display
  and no GPU, so from it the run measures in a Chrome on the host
  ([PERF-benchmark-stands-in-on-host](docs/adr/PERF-benchmark-stands-in-on-host.md)). On the host,
  for the measurement only, start Chrome with a throwaway profile and bridge its debugging port to
  the Docker bridge alone (`ip -4 addr show docker0` names its address, often `172.17.0.1`):
  `google-chrome --remote-debugging-port=9222 --user-data-dir="$(mktemp -d)"` and
  `socat TCP-LISTEN:9223,bind=172.17.0.1,fork TCP:127.0.0.1:9222`. Then, in the container,
  `BENCH_CDP=http://host.docker.internal:9223 bun run bench` attaches to that Chrome, which loads
  the example from the port VS Code forwards, 4173; the record says `attached` and names the
  browser. The run looks the name up and attaches by its address, since Chrome refuses a request
  to its debugging port whose Host header is a name other than `localhost`.
  `BENCH_CPU_THROTTLE=2` slows the measured page's CPU by that factor, where the machine's
  processor outruns the reference's
  ([PERF-benchmark-stands-in-on-host](docs/adr/PERF-benchmark-stands-in-on-host.md)); the record
  names `cpuThrottle`, and a run is compared only with baselines of the same factor and kind of
  browser.
  Stop Chrome and socat after the measurement: the port gives whoever reaches it the browser. After
  the load and the first frame, before the gestures, each run times a fixed reference workload in
  the same page (`bench/reference.ts`: a JavaScript loop, a WebAssembly loop, and a WebGL2 draw of a
  fixed mesh), recorded as `reference` with its parts. Each gesture records as well, under
  `split`, the main-thread milliseconds of each span of its frames summed over the gesture, the
  engine's calls of a render, the moving layer, the nodes, particles, edges, labels, and overlay,
  and PixiJS's draw, with the renders and draws counted; the log prints each span's mean per frame
  beneath the gesture's p95, and the record names `crossOriginIsolated`, whether the timer ran at
  5 µs or at 100 µs. No baseline judges the split
  ([PERF-benchmark-splits-frame-time](docs/adr/PERF-benchmark-splits-frame-time.md)).
  The **Benchmark** workflow runs each graph three times on a GitHub runner, weekly and on demand
  (*Actions* → *Benchmark* → *Run workflow*), and fails when the median of a number exceeds the
  baseline of its graph on the runner's kind, the
  CPU model the run records, under `bench/baselines/` by more than 25 %, naming it. The shaped graph
  gates the workflow only where its baseline exists on the runner's kind; where none does
  (`bench/compare.ts` exits 3 for a kind without a baseline of the runs' graph), the workflow
  reports its median, `median.shaped.json`, and the file its baseline would be saved as, and fails
  on the metric tree alone. The reference is a gate within a kind: when a part of it differs from
  the kind's baseline by more than 25 %, either way, the runner is not comparable and the comparison
  is refused, naming the parts; every part's ratio to the baseline is in the log. The runs and their
  median are uploaded as the artefact `bench-results`
  (`bun bench/compare.ts bench/baselines <run>...` compares locally; a run in the Dev Container is
  compared with the baseline of its CPU model where one is saved, and refused where none is, or
  where the run differs from it in mode, in attaching to a browser, or in the factor its CPU is
  slowed by, as a plain run differs from the maintainer's taken on the host). The maintainer records
  a kind's baseline: take `median.json`, or `median.shaped.json` for the shaped graph, from the
  artefact of a workflow run on `main` on that kind, save it under the file name the refusal prints,
  and open a pull request that says why. Against a baseline without a reference, the comparison says
  that the runner gate is not checked and judges the numbers alone. A runner's numbers are compared
  only with a runner's of its kind: runs on a kind without a baseline of their graph or naming no
  CPU model, runs of another graph, size, mode, or GPU than the baseline's, runs of different graphs
  together, runs that name no GPU, and runs without a reference against a baseline with one are
  refused.
- **Mutation testing:** `cargo mutants -p comb-engine --no-shuffle --timeout 120` mutates
  `crates/engine` and runs its tests against each mutant, writing `mutants.out/`. It tests them one
  after another: 3,379 mutants on 2026-12-21, about 23 s each in the Dev Container and 28 s on a
  runner, a day or so. `--shard k/32 --sharding round-robin` tests every 32nd of them, from the
  `k`-th, in under an hour. The timeout of 120 s, about four times the run of the tests, also
  bounds the unmutated baseline that each run tests first. It needs cargo-mutants 27.1.0
  (`cargo install cargo-mutants --version 27.1.0 --locked`).
  `bash scripts/check-mutants.sh mutants.out crates/engine/mutants-missed.txt` then compares the
  survivors with the recorded list by file, function, and replacement, not by line, and fails
  naming each survivor the list does not, or when the run caught no mutant. It reports each
  listed survivor now caught, and each listed survivor whose tests timed out as timed out, not
  caught: a timeout neither fails the run nor shrinks the list. The key does not tell mutants of
  one function apart, so a listed survivor now caught and a new one under the same key in that
  function pass unnoticed.
  The **Mutation testing** workflow does both on GitHub runners, weekly and on demand
  (*Actions* → *Mutation testing* → *Run workflow*): it runs the 32 shards, 16 at a time, and
  uploads each shard's `mutants.out` with its logs. It joins their `missed.txt`, `caught.txt`, and
  `timeout.txt` into one `mutants.out`, compares it, and uploads it as an artefact. By hand, with
  each shard's output in a directory of its own under `shards/`, `mkdir -p mutants.out` and
  `for o in missed caught timeout; do cat shards/*/$o.txt > mutants.out/$o.txt; done` join them
  for the comparison.
  The list shrinks with each change that kills a mutant: delete its line, or lower its count. It
  grows only in a pull request that says why each new survivor stays; a survivor no test can
  tell from the code, an equivalent mutant, carries its reason in the list after ` # `.
  `bash scripts/check-mutants.sh --record mutants.out crates/engine/mutants-missed.txt` prints
  the list of a run, each survivor with the reason the list gives it. The timeouts lie in
  `Point::lerp`, `distance_to_segment`, and `subdivide`: their mutants keep a path from ever
  getting flat enough, so edges are subdivided to the deepest level and the suite runs past the
  timeout. Those tried with a timeout of ten minutes were caught, their suite failing after 38 to
  110 seconds.

## Usage

A host application gives Comb an element to fill and the engine's WebAssembly, hands it the
graph, and keeps the forms:

```ts
import { createComb } from "comb";
import engineUrl from "comb/engine.wasm?url"; // Vite emits the file and gives its URL

const comb = await createComb(document.getElementById("canvas")!, {
  engine: fetch(engineUrl),
});
comb.load({
  nodes: [
    { id: "a", x: 0, y: 0, width: 220, content: [[{ kind: "text", role: "title", text: "Premium trial users" }]] },
    { id: "b", x: 320, y: 0, width: 220, content: [[{ kind: "text", role: "title", text: "Time spent listening" }]] },
  ],
  edges: [
    {
      id: "a-b",
      source: "a",
      target: "b",
      color: 0x22a55b,
      labels: [{ id: "correlation", text: "0.998" }],
    },
  ],
});
comb.fitView();
comb.onSelectionChange((selection) => console.log(selection)); // fill the sidebar from here
comb.onChange((change) => {
  if (change.kind === "nodeAdded") console.log(change.node.id, change.by); // "c", "host"
});
comb.addNode({
  id: "c",
  x: 640,
  y: 0,
  width: 220,
  content: [
    [{ kind: "text", role: "title", text: "Churned users" }],
    [{ kind: "text", role: "body", text: "Users who cancelled" }, { kind: "text", role: "caption", text: "monthly", weight: 2 }],
  ],
});
```

A host application outside this repository takes Comb from a
[release](https://github.com/hivevm/comb/releases): `comb.js`, the library bundle as an ES
module without PixiJS, which imports `pixi.js`, `pixi.js/browser`, and `pixi.js/unsafe-eval` of the
version `packages/comb/package.json` pins, `engine_bg.wasm`, the engine to fetch and hand to
`createComb`, and `SHA256SUMS` to check both
([OPS-tags-release-library-and-engine](docs/adr/OPS-tags-release-library-and-engine.md)). A site
serves both files from its own origin, since a browser fetches no release asset across origins and
streaming instantiation wants the media type `application/wasm`.

A node's `content` is rows of weighted columns, each a `text` of role `title`, `body`, or
`caption` (its `weight`, 1 where left out, shares out the row's width); Comb lays the rows out
inside the node's `width`, cuts a text too long for its column with an ellipsis, and makes the node
as high as its rows, at least 64. A node's `height` makes it that high, never less than its
content needs, and a node without content, `content: []`, as high as its `height` however small,
or as high as it is wide; `heightOf` still answers the content's height alone.
`updateNode(id, { content })` replaces a node's content whole, and `updateNode` may also set
`height`, `resizable`, and `outline`. A row may instead be the string `"separator"`, a line across
the node between the rows above and below it, with the padding of 10 on each side.

A node's `shape` is one of a closed set, `rectangle` where left out. Besides the shapes of a state
diagram, a `pentagon` points to the right and a `notched-rectangle` is notched at its left, each
by half its height and at most a quarter of its width, and a `note` folds its top right corner. A
`frame` lays its content out in a tab at its top left, as wide as the content needs, and holds
what lies below. A pentagon or a notch is hit within its outline, and a note or a frame within its
rectangle. A `crossed-circle` and a `cross` hold no content and are as high as wide; an `actor`
and an `hourglass` draw a stick figure or two triangles at their top, at most 48 high, and lay
their content out directly below it, never lower than both and, with content, at least 64 as a
whole. Its `outline` is `"solid"` where left out, `"none"`, or a dash and a gap, which Comb lays
along the outline clockwise from its top left; a selected node's outline is drawn solid.

A selected node marked `resizable: true` shows eight resize handles, at its corners and the middles
of its sides; a drag of one resizes the node from that side or corner, never smaller than 8 a side,
than its content, or than the boxes of the nodes that lie directly in it, and a circle, a crossed
circle, and a cross stay as high as wide. What the node holds keeps its place on the canvas, and
the release is told once as `nodeResized` with the node's `x`, `y`, relative to its container,
`width`, `height`, and `moved`, the new positions relative to it of the nodes it holds that a
resize at its left or top moved within it; a resize that changed no box is not told.

A node marked `isContainer: true` is a container, drawn below the edges and the other nodes; a
node whose `container` names one lies in it, its `x` and `y` relative to the container's top left
corner, and moves with it. `load` and `addNode` refuse a `container` that names no node of the
graph, or a node without `isContainer`, as `invalidContainer`. Removing a container, by
`removeNodes` or by the user's deletion, removes everything it holds at every depth and every edge
at any of it, and a drag of a container takes everything it holds along.

A node with `divide`, `"across"` or `"down"`, and `regions` is divided below its content into
regions side by side or one above the other, each `{ id, name?, size, line, divide?, regions? }`:
its identifier, shared with no node, its size along the division, `line` `"solid"` or a dash and a
gap for the line after it, and optionally regions of its own. Each region is a container that nodes
lie in by its identifier, which no edge, `removeNodes`, or `updateNode` names as a node; the node
grows to what its regions add up to, and the last region takes any rest. Comb tells a region's
`size` as it holds it, never that rest: as given, or as a drag of a line or a resize left its
extent, so that a load of the host's copy draws the same. A region's name stands in a
band 24 high at its top, or 24 wide at its left, turned, for regions one above the other, cut to the
band's length. A drag of the line between two regions changes their sizes, never past the nodes they
hold, and is told once as `regionsMoved` with the divided `node`, the `regions` whose `size`
changed, and the nodes `moved` within them; a resize of the node changes the region at the side it
pulls and tells it in `nodeResized`'s `regions`. A press on an empty region drags the node it
divides; a drop into a region places the node there. `updateNode(id, { regions })` replaces the
regions: one kept by its identifier keeps what it holds, or, divided now into regions of its own,
moves it at its place on the canvas into its first region, told after `nodeUpdated` as a `nodeMoved`
by the host, and one left out goes with what it holds, told first as `nodesRemoved`, the node laid
out from its own `width` as a load of it would be. A node divided while it holds nodes moves each,
where it lies, into the region its position falls in, as a drop there would, else into its first
region, told the same way, since a divided node holds its regions alone; `regions: []`,
or a `divide` without regions, leaves it undivided. A region's name counts against the budget of
content. `load` and `addNode` refuse a `container` that names a divided node, or a region divided
again, as `invalidContainer`.

A node with `attachedTo`, `side`, and `offset`, and no `x`, `y`, or `container`, is a border node,
such as a pin of an action: it sits centred on the outline of the node `attachedTo` names, on `side`
of that node's box, `offset` world units from the side's start, its left end or its top end, where
the line at right angles to the side there meets the outline, held within the side's length. It
moves with that node, into a container too, keeps its side and offset through a resize, and is drawn
and hit directly after that node; edges dock on it as on any node; removing that node removes its
border nodes and the edges at them, which `nodesRemoved` and `canDelete` name. The user drags a
border node along the outline, onto another side where that one is nearer, told once as `nodeMoved`
with its `side` and `offset`, and not where it ends where it began; no `canMoveInto` is asked.
`updateNode(id, { side, offset })` places it anew; `nodeUpdated` tells the offset Comb held within
the side, also where the patch set the side alone. `load` and `addNode` refuse a border node
attached to itself or to another border node, one with `isContainer`, `regions` that are not empty,
or `resizable`, and one with `x`, `y`, or `container` beside `attachedTo`, as `invalidAttachment`
naming the node and the field, as `load`, `addNode`, and `updateNode` refuse a `side` or an `offset`
of a node that is no border node, an `attachedTo` that names no node as `missingNode` with the
`borderNode`, and an offset that is not finite as `nonFiniteCoordinate`.

`addNode` adds one node at its `x` and `y` without a load, drawn above every node it overlaps. For a
node dropped from the host application's palette, `comb.worldPointAt(event.clientX, event.clientY)`
returns the world point under the drop; Comb handles no drag and drop itself, and `worldPointAt`
throws a `RangeError` on a coordinate that is not finite. `comb.boxOf(id)` returns the world box
`{ x, y, width, height }`, a `WorldBox` that `comb` exports, of a node, a border node, or a region
at any depth, its top-left corner in world coordinates and a region's with its name band, as Comb
keeps it then, also inside an `onChange` listener; a new object at each call, and `undefined` for
an identifier the graph does not hold (API-host-asks-world-box). `removeNodes(ids)` removes those
nodes, everything they hold, and every edge at any of them, and `removeEdges(ids)` those edges, each
removal with every edge that ends on an edge it removes, without a load. `addEdge(edge)` adds an
edge between two ends the graph holds, and `updateEdge(id, patch)` changes an edge's `color`,
`dash`, `arrow`, `lightning`, `labels`, `sourceSide`, or `targetSide`, `null` clearing a dash or
the labels. `arrow` is `"end"`, a filled triangle and the default, `"open"`, two strokes meeting at
the target, `"hollow"`, a triangle's outline around a white fill, or `"none"`; `lightning: true`
draws the middle of the edge as a zigzag. An edge carries at most 8 `labels`, each with an `id`
unique within its edge, its `text`, its path parameter `t` and label offset `offset`, 0.5 and 0
where it gives none, which Comb fills in as it takes the label, and its `background`; a label
without one is drawn in the edge's colour, and follows it when the edge is recoloured. A patch's
`labels` replace the whole list, never merged by `id`, so a label without `t` goes back to the
middle. An edge that still carries `label`, the one label of before, is refused, by `load` and
`addEdge` as `invalidField` and by `updateEdge` as `unknownEdgePatchField`. An edge leaves its
source by `sourceSide` and enters its target by `targetSide`, each `top`, `right`, `bottom`, `left`,
or `outline`, by default `right` and `left`, and `top` for both of a loop, an edge from a node back
to itself, which is drawn on that side of its node. Where the host names `sourceEdge` with
`sourceT` instead of `source`, or `targetEdge` with `targetT` instead of `target`, that end lies on
another edge, at the path parameter from 0 to 1 of that edge's path, follows it, and takes no side;
the edge it lies on must itself end on nodes, so that an edge on an edge on an edge, on itself, or
in a cycle is refused as `invalidEdgeEnd`, and an end on an edge the graph does not hold as
`missingEdge`. Only the host makes such an edge; the user connects nodes. `onChange` tells every
change of the graph, a `GraphChange` that `comb` exports, typed by its `kind` and by `by`, `"user"`
or `"host"`: `loaded` after `load`, `nodeAdded` with the node as Comb took it after `addNode`, its
`height` raised to its content's, `nodeUpdated` with the merged patch after `updateNode`, of a node
given a height, by its data, a patch, or a resize, its `height` as raised where the patch changed
its content, its division, or its height, `nodesRemoved` with the nodes and the edges that went with
them after `removeNodes`, `edgesRemoved` with the edges after `removeEdges`, `edgeAdded` with the
edge as Comb keeps it, its colour, arrowhead, and its labels' places filled, after `addEdge`,
`edgeUpdated` with the patch as merged after `updateEdge`, nothing for a removal that names none,
and `nodeMoved` with where the node lies, `x` and `y` relative to `container`, the identifier of the
container it lies in or `null` on the canvas, once, when the user releases a node dragged, not per
frame and not for a press that moved nothing; a host that compares a `nodeMoved` whole sees
`container` on each, `null` for a node on the canvas. Each arrives before the call or input event
that made it returns, and before `onSelectionChange` reports a selection the change cleared;
`onChange` returns the function that removes the listener. A change a listener makes reaches every
listener after the change being delivered, so that each hears the changes in the order made. A
listener that throws keeps no other from being told; once all are told, its error is thrown from the
call that made the change, or for a change the user made from the input event, and the graph holds
the change all the same.

`load` throws a `GraphDataError` on graph data it refuses, `updateNode` one on a node the graph does
not hold or a patch it refuses, and `addNode` one on a node of an identifier the graph holds already
(`duplicateNode`), a node a load would refuse, or one past the limits of a load, and `removeNodes`
and `removeEdges` one on an identifier the graph does not hold among those they name (`unknownNode`,
`unknownEdge`) or identifiers that are no list of strings, `addEdge` one on an edge of an
identifier the graph holds (`duplicateEdge`), to a node it does not hold (`missingNode`), from a
node to itself unless `CombOptions.allowLoops` allows loops (`selfEdge`, which a load accepts
either way), one a load would refuse, or one past the limits
of a load, and `updateEdge` one on an edge the graph does not hold, a patch of another field
(`unknownEdgePatchField`), or a field a load would refuse; each keeps the graph it had and tells
`onChange` nothing (Q-7). The error's `problem` is a `GraphDataProblem`, which `comb` exports, and
its `kind` says what was wrong and where: `invalidField` for a field missing or of another type,
with the list, the index, the identifier where the item has one, the field, and what it expects;
`unknownNode` and `unknownEdge` for a node or an edge the graph does not hold; `malformed` for graph
data that is no object of node and edge lists; and a kind of its own for every other refusal, such
as `nonFiniteCoordinate` or `missingNode`. `problem.kind` narrows the union to the fields of its
kind. A `switch` on it without a `default` has to handle every kind, so that a kind a later version
adds fails the host application's type check; the example handles two and leaves the rest to a
`default`:

```ts
import { GraphDataError, type GraphDataProblem } from "comb";

function where(problem: GraphDataProblem): string {
  switch (problem.kind) {
    case "invalidField":
      return `${problem.list}[${problem.index}].${problem.field}: expected ${problem.expected}`;
    case "unknownNode":
      return `no node ${problem.node}`;
    default:
      return problem.kind;
  }
}

try {
  comb.load(graph);
} catch (error) {
  if (!(error instanceof GraphDataError)) throw error;
  console.warn(where(error.problem));
}
```

Comb makes no request of its own (Q-6). The host application requests the file `comb/engine.wasm`
however it serves its assets, so its Content Security Policy governs that request, and hands over
the `Response`, or a promise of one, a compiled `WebAssembly.Module`, or the bytes (an
`ArrayBuffer` or a view on one). `createComb` rejects with an `EngineSourceError` before it touches
the element where `engine`, or what its promise resolves to, is missing (`reason` `"missing"`), a
string, `URL`, or `Request`, which Comb would have to fetch itself (`"fetchable"`), or anything
else (`"invalid"`); `comb` exports the type of `reason`, `EngineSourceProblem`. The engine is
instantiated once per page: a later `createComb` checks its `engine` but reuses the first
instance.

Should the engine trap, as WebAssembly does when it runs out of memory, it is lost for the page, for
every Comb on it (API-trapped-engine-is-lost). From then on `load`, `updateNode`, `addNode`,
`heightOf`, `boxOf`, `addEdge`, `updateEdge`, `removeNodes`, `removeEdges`, `fitView`,
`setViewport`, and `createComb` throw an `EngineLostError`, which `comb` exports; `viewport`,
`worldPointAt`, `onSelectionChange`, `onChange`, and `destroy` keep working, the canvas keeps its
last frame, and input on it changes nothing. `comb.onEngineLost(listener)` calls `listener` once
with the error, at once where the engine is lost already, and returns the function that removes
it. The only recovery is loading the page anew, so a host application tells its user and offers a
reload:

```ts
comb.onEngineLost(() => showBanner("The graph stopped responding. Reload the page."));
```

Comb runs under a Content Security Policy that allows `wasm-unsafe-eval` but not `unsafe-eval`, such
as `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'` (Q-6). For that it imports PixiJS's
module `pixi.js/unsafe-eval`, which replaces PixiJS's code generation with code that uses no eval
(SEC-pixijs-without-eval). The module patches PixiJS's classes, so it reaches every PixiJS renderer
on the host application's page, also one the host application creates itself. Comb also imports
`pixi.js/browser`, so that PixiJS's browser extensions arrive with Comb rather than one request
after the renderer. They are registered for the page once Comb is imported, also for a renderer
the host application creates with `manageImports: false`.

`createComb` throws a `RendererUnavailableError` where the browser offers no WebGL2. A host
application that would rather draw slowly, with dash patterns solid, than draw nothing opts into
PixiJS's Canvas 2D renderer:

```ts
const comb = await createComb(host, { engine: fetch(engineUrl), allowCanvasFallback: true });
```

[`examples/metric-tree/`](examples/metric-tree/) is a complete host application with a sidebar and a
palette, whose kinds the user drags onto the canvas to add a node under the drop. A click on a node
or an edge selects it, an edge within 4 screen pixels of its path, a drag from an edge beyond 4
pixels pans, and the sidebar edits a node's title text or an edge's colour, line, arrowhead, and
label.
With the canvas focused, which a press on it does, Delete or Backspace deletes the selection, a node
with everything it holds and every edge at any of them, or an edge, each with every edge that ends
on an edge that goes, once `CombOptions.canDelete` returns `true`
for the identifiers of everything that would go; without `canDelete` a deletion is allowed, and the
host application's own `removeNodes` and `removeEdges` never ask it. The deletion is told as
`nodesRemoved` or `edgesRemoved` with `by: "user"`. Where `CombOptions.canConnect` is set, hovering
a node shows its four connectors, and a drag from one to a connector of another node the source does
not reach yet connects them: `canConnect({ source, sourceSide, target, targetSide })` names the
new edge, checked as `addEdge` checks one, or refuses with `false`; the edge is told as
`edgeAdded` with `by: "user"`. Where `CombOptions.allowLoops` allows loops, a drag back onto
another connector of the source, which has no loop yet, proposes a loop the same way. Without
`canConnect`, no connection begins. A veto during whose call
Comb tells a change to `onChange` ends its gesture with nothing done, whatever it returns. The
example names each edge after its ends. At the near level a press inside an edge label's pill
selects its edge and drags the label, which stays where it is dropped: the engine places it at the
nearest path parameter and the distance along the normal there, and the release is told as
`labelMoved` with the edge, the `label` it moved, the edge's other labels where they were, and that
`t` and `offset`. A node dropped over a container other than its own, or
outside every container while it lies in one, asks `CombOptions.canMoveInto({ node, container })`,
`container` the topmost container under the pointer or `null` for the canvas; on `true` the node
moves there, keeping its place on the canvas, and is told as `nodeMoved` with that container, and
otherwise the whole drag is taken back and nothing is told. Without `canMoveInto` the move is
allowed, and a drop within the node's own container asks nothing.

## Template

- **Template release:** v0.18.0 — the release of [NUC](https://github.com/hivevm/nuc) this
  repository carries; a project moves the line when it takes up a later one
  ([NUC-releases-are-semver-tags §5](docs/adr/NUC-releases-are-semver-tags.md)).

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for the workflow (specification- and ADR-driven, small
reviewable changes), the project layout, the Dev Container, the coding agents, the git hooks, the
integration branches, and the repository settings, and [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)
for the community standards we expect of everyone taking part. Security issues: please follow
[`SECURITY.md`](SECURITY.md) instead of opening a public issue.

## License

Released under the MIT License. See [`LICENSE`](LICENSE).
