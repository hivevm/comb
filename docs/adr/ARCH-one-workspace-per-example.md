# ARCH-one-workspace-per-example: A pure Rust engine as functional core, a TypeScript shell around it, and one workspace for each example

- **Status:** 🟢 accepted
- **Date:** 2026-11-05
- **Deciders:** Markus Brigl
- **Applies to:** the directory layout, `crates/`, `packages/`, `examples/`, and every import between their modules

## Context

The specification splits Comb into a TypeScript canvas rendered with PixiJS and a Rust engine
compiled to WebAssembly ([Constraints](../SPECIFICATION.md#constraints)). The logic that decides
the goals is geometry: edge paths, the position of an edge label from its path parameter and
label offset (G-6), the path parameter nearest to a dragged label, hit tests for connectors (G-3),
and the spatial query that culling needs (G-7). Q-4 asks for that geometry to be exact to 0.5 px,
which wants exhaustive tests of pure functions. The effects are few: pointer and keyboard input,
drawing with PixiJS, and the events to the host application.

That is the shape the catalogue's *functional core, imperative shell* fits: rich logic, few
effects. Its *Does not fit* warns of large mutable state copied on every step; with 50,000 nodes
(Q-1) the engine cannot copy the graph per frame, so its functions read and write buffers handed
to them and stay deterministic and free of effects.

The engine knows nodes and edges by slot only and keeps no identifiers
([API-bridge-counts-index-builds](API-bridge-counts-index-builds.md)); the map from identifiers to
slots is the store's, in the shell. So some refusals of graph data need that map, and the bridge
crate cannot make them: an identifier that `updateNode`, `removeNodes`, `removeEdges`, or
`updateEdge` names and the graph does not hold, an identifier that `addNode`, `addEdge`, or a
user's connection adds and the graph holds already, and an `addEdge` whose end the graph does not
hold ([ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md),
[API-edits-report-companion-moves](API-edits-report-companion-moves.md)). The maintainer chose that
`api` makes every refusal that needs the map, whichever method or gesture asks.

The bridge refuses a coordinate or a size that is not finite as the engine keeps it, `f32`, but
that bounds nothing the engine derives from them. A node at `x = 3e38` of `width = 3e38` holds
both as `f32` and has its far side past `f32::MAX`; a drag moves a node in `f32` without bound;
and an edge between nodes near the two ends of `f32`'s range pulls its control points up to
twice the distance between its ends, past it too. An edge end, a vertex, or a label point that
turns infinite breaks Q-4, and accepted graph data would then draw what Q-7 says it never does.
So the bridge's bounds of a load include a bound of where the graph lies, and the engine keeps
the graph there; on the maintainer's decision, a drag is cut at the bound rather than refused.

The specification asks for two example host applications: the metric tree of G-9, which the
benchmark loads, and one that draws UML diagrams (G-12), which the maintainer wants to grow diagram
by diagram into further ones. A layout that names a fixed list of examples would need a new
decision for every example added.

*Ports and adapters* would put the renderer behind a port, but PixiJS is a constraint, so the
port would have one adapter forever. A *plugin* interface for content elements (G-10) would
freeze a shape nobody can describe before the elements exist.

## Decision

We will build Comb as a *functional core* of pure Rust functions in `crates/engine`, wrapped for
WebAssembly by `crates/engine-wasm`, and an imperative shell in TypeScript in `packages/comb`,
whose only door to the engine is its `bridge` module.

- **Layout:** the repository holds a Cargo workspace and Bun workspaces.
  - The Cargo workspace holds `crates/engine` and `crates/engine-wasm`.
  - The Bun workspaces hold `packages/comb`, the library.
  - They hold one workspace under `examples/` for each example host application a goal of the
    specification asks for, named by what it shows.
  - These are `examples/metric-tree`, the example of G-9, and `examples/uml`, the example of G-12.
  - Each example is a host application of its own. No example imports another.
- **Engine:** `crates/engine` depends on no crate that reaches the browser, the clock,
  randomness, or I/O.
  - It does not depend on `wasm-bindgen`, `js-sys`, `web-sys`, `getrandom`, or
    `serde-wasm-bindgen`.
  - Its functions take values and buffers. They return values or write into buffers they are
    given.
- **Bridge:** `crates/engine-wasm` holds every `#[wasm_bindgen]` export.
  - It converts between the bridge's data and the engine's types. It holds no geometry of its own.
  - It is the one place that validates graph data.
  - Every field the host application hands over crosses the bridge, and the bridge crate checks
    it there.
  - This holds also for a field the engine does not keep, such as a label's text, a label's
    background, and the patch of `updateNode`.
  - It bounds what a load may hold:
    - at most 1,000,000 nodes and 1,000,000 edges;
    - at most 256 UTF-16 code units per identifier: a node's or an edge's, a source, a target;
    - at most 64,000,000 code units of identifiers per load;
    - at most 1,000 code units per text of content, a title among them, and per label text;
    - a graph within the world limit, as *World* says.
  - It refuses a node whose coordinate or far side lies more than 2^120 world units from the
    origin. The far side is `x + width` or `y + height` as `f32` holds them.
  - It refuses a label offset beyond that limit.
  - It refuses both also as `addNode`, `addEdge`, and `updateEdge` hand them over.
  - Each of these refusals has the kind `beyondWorld`. It names the list, the node or edge, the
    field, and the limit.
- **World:** the engine keeps the graph within the world limit, `WORLD_LIMIT`, 2^120 world units
  of the origin on each axis.
  - So every point the engine derives from the graph stays within `f32`: a connector, a control
    point, a vertex, a label point.
  - So does every coordinate it writes relative to a query's origin.
  - A move of nodes stops each where its far side meets the limit. This holds for a drag's move
    too.
  - A label dragged to a point beyond the limit stops at it.
  - A query strokes for at most 2^114 world units a screen pixel, far beyond the shell's least
    zoom.
  - The limit lies far beyond any graph a host application draws. The origin of
    [API-bridge-counts-index-builds](API-bridge-counts-index-builds.md) holds the rounding near the
    rectangle to Q-4 at 5e7 world units, 2^25 and more. 2^120 is about 1.3e36.
- **What the bridge cannot see:** `api` decides two things itself, each because the bridge cannot.
  - A string the store keeps may hold a lone surrogate. serde-wasm-bindgen hands it to the bridge
    crate as U+FFFD, so the bridge crate would check another string than the store keeps. `api`
    therefore hands such a string over as `false`. The bridge refuses `false` as a value of the
    wrong type.
  - A patch's key, which the store does not keep, crosses as written. A refusal names the key
    with U+FFFD in place of the lone surrogate.
  - `api` checks what only the store's map from identifiers to slots knows. Only the shell keeps
    that map ([API-bridge-counts-index-builds](API-bridge-counts-index-builds.md)). The check holds
    whichever method of the public interface or gesture asks.
  - `api` refuses an identifier named that the graph does not hold (`unknownNode`,
    `unknownEdge`), as `updateNode`, `removeNodes`, `removeEdges`, and `updateEdge` name one.
  - `api` refuses an identifier added that the graph holds already (`duplicateNode`,
    `duplicateEdge`), as `addNode`, `addEdge`, and the identifier of a user's connection add one.
  - `api` refuses an end of an edge added that the graph does not hold (`missingNode`).
  - A load needs nothing of the map, since it replaces the graph and its batch holds every
    identifier it names. So the bridge crate keeps checking a load's duplicates and missing ends
    within the batch.
  - Every other refusal, the limits among them, is the bridge crate's. `api` reads the limits from
    it.
  - The defaults `api` fills in for an edge's colour, arrowhead, and sides refuse nothing.
  - Each refusal `api` makes is a kind of the generated `GraphDataProblem`
    ([API-bridge-counts-index-builds](API-bridge-counts-index-builds.md)).
- **Shell:** `packages/comb/src` has the following modules:
  - `api`, the public interface, which only reads. It copies the host application's graph data
    once into primitives, and what it cannot read is malformed. It hands the copy to the bridge
    before the store keeps any of it.
  - `store`, the graph and viewport state.
  - `interaction`, which turns input into commands on the store.
  - `render`, the PixiJS scene: nodes, edges, and edge labels in containers of their own.
  - `bridge`, the one module that imports the WebAssembly package.
- **Direction:**
  - `render` reads the store and never writes it.
  - Only `bridge` imports the WebAssembly package.
  - `examples/` import only the package's entries:
    - `comb`, the public interface;
    - `comb/testing`, which reads what the canvas draws for browser tests and the benchmark, and
      is no part of the stable interface;
    - `comb/engine.wasm`, the engine's file, which a host application hands to `createComb`
      ([API-host-hands-comb-engine](API-host-hands-comb-engine.md)), bare or as a URL (`?url`).

**Out of scope:** the data format of the bridge, the store library, the structure of the scene
graph, and the model of node content, each a decision of its own.

## Latitude

None.

## Alternatives considered

- **No bound beyond `f32`** — nothing to refuse beyond what `f32` holds, but a node near
  `f32::MAX`, a drag, or an edge across its range turns a derived point infinite, against Q-4 and
  Q-7.
- **A far side finite as `f32`** — refuses the node at `3e38` of `width = 3e38`, but an edge
  between nodes at `±3e38` still pulls its control points past `f32::MAX`; a bound has to leave
  room for what is derived.
- **A drag refused at the bound** — the gesture would stop with an error the user never caused;
  the maintainer chose cutting it.
- **Derived points cut to `f32` as they are written** — nothing refused, but a vertex cut is no
  longer on its path, and the drawing would be wrong where it should be absent.
- **The query's rectangle cut to the world** — keeps the origin within the world as well, but moves
  it off what [API-bridge-counts-index-builds](API-bridge-counts-index-builds.md) decides, the
  rectangle's centre snapped to its grid, and the bound needs it not: an origin of a rectangle that
  finds anything lies within 2^127 of it.
- **`api` refusing against the map only an identifier `updateNode` names** — the narrowest refusal
  in the shell, but every other method that names or adds an identifier would refuse it nowhere,
  or the engine would keep a second map of identifiers, against the slots of
  [API-bridge-counts-index-builds](API-bridge-counts-index-builds.md).
- **A string with a lone surrogate handed over as `false` wherever it stands** — one rule for
  every string, but a patch's key is no string the store keeps, so there is no other string the
  bridge could check in its place; it crosses as written and is named with U+FFFD in its place.
- **The bridge handed what the map says** — `api` would pass the bridge crate a flag "known" or
  "taken" with each identifier, so that the bridge crate formally refuses; the decision would
  still be `api`'s, behind a flag that hides it.
- **Validation split by where a field is kept** — the bridge crate checks what the engine keeps,
  and `api` checks in TypeScript what only the store keeps. No text crosses the bridge, but there
  are two places of validation, and error kinds written by hand stand beside the generated ones
  of [API-bridge-counts-index-builds](API-bridge-counts-index-builds.md).
- **Lone surrogates checked in the bridge crate** — one place for that refusal too, but the
  bridge would have to read each string as a JavaScript string before serde-wasm-bindgen converts
  it, outside the generated types of
  [API-bridge-counts-index-builds](API-bridge-counts-index-builds.md), for a refusal `api` makes
  with one expression.
- **Validation in `api` alone** — the shell checks all graph data in TypeScript before the
  bridge. The bridge crate would check again in its own types, so every rule would be written
  twice in two languages.
- **Ports and adapters** — a seam for swapping the renderer, which the PixiJS constraint rules
  out; every port would have one adapter forever.
- **Plugin for content elements** — third parties could add elements, but an extension interface
  before the elements exist freezes the wrong shape; a later ADR can add one.
- **One Rust crate with the `#[wasm_bindgen]` exports beside the geometry** — one crate fewer, but
  then no check can tell the engine from the bridge, and the geometry is no longer testable without
  WebAssembly.
- **Inspection through the public interface** — one entry fewer, but every probe a test or the
  benchmark needs would become part of the stable interface a host builds on.
- **Examples read the scene through a path inside `packages/comb`** — no second entry, but then
  no check can tell an allowed probe from a reach into the library's internals.
- **A layout with `examples/metric-tree` as its one example** — the first form of this decision,
  every other clause the same. A second example would breach it, and every later example would
  need a new decision for one line of the layout.
- **The UML diagrams as a second view of `examples/metric-tree`** — no new workspace, but the
  example of G-9, which the benchmark loads, would carry a second application, and its browser
  tests and its size would grow with diagrams G-9 does not ask for.
- **`examples/uml` named in the layout alone** — the narrowest change, but every later example
  would need another decision of the whole of this record for one line.
- **The layout's list read as open, without an ADR** — `examples/*` is a Bun workspace glob
  already, and the structural check holds every directory under `examples/`, but a reader of a
  layout with one example would take a second example for a breach; the maintainer chose to record
  it.
- **One example workspace for each UML diagram** — each diagram stands alone, but the build, the
  browser tests, the sidebar, and the launch configuration would be repeated for each.
- **A flat layout with `src/`, `engine/`, and `example/` in one package** — simpler at first, but
  the example would import the library's internals, and the library could not be published on its
  own.

## Sources / Prior art

- The *Functional core, imperative shell* entry of the `propose-adr` concept catalogue; Gary
  Bernhardt, *Boundaries* — <https://www.destroyallsoftware.com/talks/boundaries>.
- Cargo workspaces — <https://doc.rust-lang.org/cargo/reference/workspaces.html>; Bun workspaces
  — <https://bun.sh/docs/install/workspaces>.

## Consequences

- Positive: the geometry that decides G-3, G-6, G-7, and Q-4 runs under `cargo test` natively,
  fast and without a browser.
- Positive: the bridge is one module on each side, so its format can change in one place when the
  benchmark asks for it.
- Positive: no graph data the bridge accepts, and no drag, makes the engine write a coordinate
  `f32` does not hold (Q-4, Q-7).
- Negative / trade-offs: two crates and two npm packages, more files than a skeleton needs.
- Negative / trade-offs: functions over buffers are less obviously pure than functions over
  values; review holds that they write only the buffers they are given.
- Negative / trade-offs: `api` holds a few refusals of its own beside the bridge crate's, each a
  lookup in the map; review keeps them to what only the map knows.
- Negative / trade-offs: label texts, which the engine does not keep, cross the bridge when a
  graph loads only to be checked; the benchmark's first frame shows what that costs (Q-2).
- Negative / trade-offs: graph data between 2^120 and `f32::MAX` world units from the origin,
  which `f32` holds, is refused, and `GraphDataProblem` has a kind for it, `beyondWorld`, which a
  host's `switch` on its kinds has to take.
- Negative / trade-offs: a node dragged to the limit stops there without a word; the user sees
  it stop, the host the `nodeMoved` of where it stopped.
- Negative / trade-offs: each example adds a development server and a browser-test setup of its
  own to the checks.
- Follow-ups: none; the data format of the bridge, the store, the scene graph and its culling, and
  the model of node content are decided in
  [API-bridge-counts-index-builds](API-bridge-counts-index-builds.md),
  [ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md),
  [REN-virtualized-nested-scene](REN-virtualized-nested-scene.md), and
  [REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md).

## Enforcement

Each test below cites this ADR with `Verifies: ARCH-one-workspace-per-example`, except where it
says otherwise.

- **Structure:** a structural test in `scripts/` fails in each of these cases:
  - `crates/engine/Cargo.toml` names a forbidden crate;
  - a file outside `packages/comb/src/bridge/` imports the WebAssembly package;
  - a file in `packages/comb/src/render/` calls a writing action of the store;
  - a file in `examples/` imports anything of `packages/comb` other than its entries `comb`,
    `comb/testing`, and `comb/engine.wasm`, the last bare or with `?url` alone;
  - a file in one directory under `examples/` imports a file of another.
- **Every field crosses:** the property test of the bridge crate generates every field of graph
  data, those the engine does not keep among them.
- **Malformed fields:** a browser test refuses a malformed title, label text, label background,
  and patch of `updateNode` through the public interface.
- **Lone surrogates:** browser tests refuse a lone surrogate in an identifier and in a title
  through the public interface.
- **The map:** a browser test refuses an `updateNode` of an identifier the graph does not hold
  through the public interface. It cites Q-7, not this ADR.
  - Browser tests of each other method that names or adds an identifier refuse an unknown, a
    duplicate, and a missing identifier through the public interface.
  - They cite this ADR and Q-7.
- **World:** a test of the bridge crate refuses a node whose coordinate or far side lies beyond
  the world limit. It refuses a label offset beyond the limit. Each refusal names the field.
  - A browser test refuses both through `load`.
  - A test of the engine drags nodes by `f32::MAX` and labels to `1e300`.
  - The same test queries rectangles at `±1e300`, at `3e38`, and one whose origin snaps to 2^127,
    at every level and at a pixel of `1e300`.
  - It asserts that every coordinate written is one `f32` holds.
- **Snapshot only:** a type test refuses handing the bridge anything but the snapshot and the plain
  patch `api` builds (`packages/comb/src/bridge/snapshot-only.test.ts`).

**Not mechanically decidable:** review checks that a function of the engine writes only the
buffers it is given. Review checks that `api` refuses nothing of graph data beyond what the bridge
cannot see.
