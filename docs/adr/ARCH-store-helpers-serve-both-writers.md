# ARCH-store-helpers-serve-both-writers: The graph's structure and what the pointer is over live in a vanilla Zustand store, and the graph's coordinates in the engine

- **Status:** 🟢 accepted
- **Date:** 2026-12-07
- **Deciders:** Markus Brigl
- **Applies to:** `packages/comb/src/store/`, the state `packages/comb/src/interaction/` keeps between pointer events, and every module that reads or writes the state of the graph or the viewport
- **Supersedes:** [ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md)

## Context

The specification asks for a lightweight TypeScript store, such as Zustand or signals
([Constraints](../SPECIFICATION.md#constraints)), and for Comb to depend on no UI framework
(Q-3). Both candidates have a framework-free core under the MIT license: `zustand/vanilla` and
`@preact/signals-core`.

What decides Q-1 is not the library but what passes through it. With 50,000 nodes, an immutable
update of every position on every frame of a drag rebuilds a large object for each frame, and a
signal per node keeps 50,000 reactive objects alive.
[API-bridge-counts-index-builds](API-bridge-counts-index-builds.md) puts node positions, edge path
points, and culling results into buffers the engine owns. The store then holds what changes at the
pace of the user's edits, not of the frames: the structure of the graph, attributes, node content,
edge appearance, the selection, and the viewport.

Connecting ([API-edges-dock-nodes-or-edges](API-edges-dock-nodes-or-edges.md)) and hovering keep
state of their own: the node under the pointer, and the connection the user drags, with its
source, side, the node it is over, compatibility, and the connector a release connects to. That
state changes at the pace of what the pointer is over, not of its moves, and belongs with the rest
of the store.
The world point a connection is dragged to is a coordinate too, but no part of the graph and in no
engine buffer: the engine derives nothing from it, and a store update for it every frame is the
cost the store avoids for positions.

A coordinate outside the store reaches its readers only through a signal, and the scene reads
each signal for what it may keep. A drag keeps the query of its press and redraws what it moves in
a layer of its own, and an edit at the far level keeps the query too
([REN-moving-layer-uploads-each-change](REN-moving-layer-uploads-each-change.md)). The scene can
do that only where it tells a move of the dragged nodes, and an added node, from a change of
positions no kept query survives, such as a load. One counter cannot say which. The scene reads an
edit from the slots in which the store's arrays differ from the ones it drew, so an added node's
slot is a signal already; a drag's moves need a counter of their own, and the store names the nodes
a drag moves.

Two writers tell a companion's move: `updateNode` in `api/editors.ts`, and the leader's drag in
`interaction/node-drag.ts`. Each reads the companions' places from the bridge before the change
and calls the store's `nodeMoved` for each companion the change moved. Before #145, each writer
held its own copy of that reading. #145 merged the two copies into
`packages/comb/src/store/companions.ts`, which both writers import. It is the first module of
`store/` that reads the bridge at run time and calls a store action. The *Writers* clause named
`api` and `interaction` alone, so a reader without this record could take the helper for a
misplaced writer and move it into one of the two.

## Decision

We will keep the state below in one store created with `createStore` from `zustand/vanilla`, and
keep every coordinate out of it. The state is the structure of the graph, its attributes, node
content, edge appearance, the selection, the viewport, and what the pointer is over. A counter of
its own signals each kind of coordinate.

- **Coordinates:** the store holds no coordinate.
  - The graph's coordinates live in the engine's buffers.
  - The pointer's coordinate lives in interaction's own state.
  - The store increments a counter of its own for each kind of coordinate when it moves. The
    counter signals the move to its readers.
- **Writers:** `api` and `interaction` change the store through its actions.
  - A shared helper of the store is a module of `store/` that reads the bridge and calls the
    store's actions. Today it is `packages/comb/src/store/companions.ts`.
  - A shared helper may do so on behalf of `api` and `interaction`.
  - `render` only reads the store
    ([ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md)). It calls no shared
    helper.
- **Rendering:** `api` subscribes to the store.
  - `api` schedules at most one render per animation frame, however many changes it carries.
  - `whenRendered` resolves once every change made before the call is drawn. It is part of the
    public interface.
  - The scene decides itself what changed since it last drew
    ([REN-virtualized-nested-scene](REN-virtualized-nested-scene.md)), so no selector narrows the
    subscription.
- **The graph's coordinates:** a drag of nodes writes positions into the engine's buffer.
  - Its first move names the dragged slots in the store's `dragged`.
  - Each pointer move increments `movesVersion`. A browser delivers a pointer move at most once a
    frame.
  - A query the scene keeps survives `movesVersion`
    ([REN-moving-layer-uploads-each-change](REN-moving-layer-uploads-each-change.md)).
  - The drag's release clears `dragged` and increments `positionsVersion`.
  - `positionsVersion` counts the changes of positions a kept query does not survive: a load, a
    drag's release, and each move of a label drag.
  - An added node increments none of these counters. Its slot in the store's `nodes` is the
    signal, which the scene compares with the arrays it last drew
    ([REN-moving-layer-uploads-each-change](REN-moving-layer-uploads-each-change.md)).
  - No position is copied into the store.
  - The scene compares the counters with the ones it last drew.
- **What the pointer is over:** the store holds the node under the pointer. It holds the
  connection the user drags, without the point it is dragged to.
  - Every writer writes them only where one of them changes.
  - A move that changes none of them writes nothing of them.
- **The pointer's coordinate:** the world point a connection is dragged to belongs to interaction.
  - `api` hands it to each render.
  - A move of it increments `pointerVersion` and nothing else.
  - The frame it schedules redraws the connection's line without querying the engine or
    redrawing the connectors.
  - The counter is the signal of the move. No reader needs its value.
- **Events to the host application** (G-5): `api` derives them from store changes, so the host
  application sees one sequence of events whatever caused them.

**Out of scope:**

- persistence and undo, which the host application owns;
- batching several actions into one notification;
- where a coordinate of a later gesture lives, which follows this decision.

## Latitude

None.

## Alternatives considered

- **The graph's coordinates in the store** — one place for all state, but an update per frame of
  a drag through an immutable store works against Q-1, and
  [API-bridge-counts-index-builds](API-bridge-counts-index-builds.md) already moves them through
  buffers.
- **The dragged point in the store** — one place for all state besides the graph's coordinates,
  but a store update per frame of a connection drag, the cost the store avoids for positions.
- **The dragged point in an engine buffer** — one home for every coordinate, but the engine
  derives nothing from the point; a buffer and an export for a value only the shell reads.
- **One counter, `positionsVersion`, for every move** — one signal and one contract between the
  store and the engine's buffers, but a connection drag would have the scene query the engine and
  redraw the connectors on every move, and a node drag's every move could not be told from a
  load, so the scene would query every frame, which
  [REN-moving-layer-uploads-each-change](REN-moving-layer-uploads-each-change.md) decides it does
  not.
- **An added node counted in `positionsVersion`** — every change of positions behind one counter,
  but the scene cannot tell it from a load, so an edit at the far level would query the whole
  view, which [REN-moving-layer-uploads-each-change](REN-moving-layer-uploads-each-change.md)
  decides it does not.
- **A notification without a counter** (`set({})`) — the same render, but a write that names no
  field shows in no test of what a move writes; the counter makes the move visible.
- **Signals with `@preact/signals-core`** — fine-grained updates without selectors, but one signal
  per node or edge means tens of thousands of reactive objects, and its benefit, updating exactly
  what changed, is what the counters and the engine's buffers already give the hot path.
- **`render` subscribing with selectors** — each layer would hear only its slice, but the scene's
  render cache already compares what it last drew with the store, and selectors per layer would
  schedule several renders for one change instead of one per frame.
- **A hand-written observable** — no dependency, but it rewrites what `zustand/vanilla` already
  provides in about the same number of lines Comb would have to test and maintain.
- **The companion helper moved to `api`** — the writer that owns the public edit would hold it,
  but `interaction` would then import from `api`, or keep a copy of its own, which #145 merged
  away.
- **The companion helper moved to `interaction`** — the gesture that reads companions most would
  hold it, but `api` would then import from `interaction`, or keep a copy of its own again.
- **The helper left in `store/` and unrecorded** — no change to the record, but the *Writers*
  clause names `api` and `interaction` alone, so the next reader could take the helper for a
  writer outside the rule and split it again.

## Sources / Prior art

- Zustand, using it without React — <https://zustand.docs.pmnd.rs/apis/create-store>; npm
  `zustand` 5.0.15, MIT (checked 2026-10-17).
- Preact Signals core — <https://github.com/preactjs/signals>; npm `@preact/signals-core` 1.14.4,
  MIT (checked 2026-10-17).
- `packages/comb/src/store/index.ts` (`Connection`, `pointerVersion`), `interaction/connect.ts`,
  and `render/connectors.ts` (`ConnectionLine`).
- `packages/comb/src/store/companions.ts`, its callers `api/editors.ts` (`updateNode`) and
  `interaction/node-drag.ts`, and #145, which merged their two copies into it.

## Consequences

- Positive: the store stays small and changes at the pace of edits and of what the pointer is
  over, so subscriptions stay cheap; a connection drag writes one counter a frame.
- Positive: where each coordinate lives, and why there are three counters, is in the record.
- Positive: a familiar library with a small footprint for the bundle budget of Q-3.
- Negative / trade-offs: the state of the graph is split in three places, the store, the engine's
  buffers, and interaction's point; the counters are the contract between them, and a write that
  forgets one leaves the canvas stale.
- Negative / trade-offs: `render` takes the pointer's point as an argument of each render beside
  the store's view.
- Positive: the two writers tell a companion's move in one place, and the record says why that
  place is `store/`.
- Negative / trade-offs: a module of `store/` reads the bridge at run time and calls the store's
  actions, so `store/` is no longer only the state, its actions, and their arithmetic.
- Follow-ups: whether actions are batched into one notification when the host application loads
  a large graph (Q-2).

## Enforcement

Each test below cites this ADR with `Verifies: ARCH-store-helpers-serve-both-writers`.

- A test in `packages/comb` adds a node. It asserts that `positionsVersion` stays and that the
  node's slot is in the store's `nodes` (`packages/comb/src/store/store.test.ts`).
- A test in `packages/comb` drags a node across many frames
  (`packages/comb/src/interaction/interaction.test.ts`). It asserts the following:
  - the store's graph object stays the same reference;
  - `movesVersion` rises once per frame;
  - `positionsVersion` stays;
  - `dragged` names the node's slot;
  - the release clears `dragged` and increments `positionsVersion`.
- A test in `packages/comb` drags a connection across the empty canvas, one move a frame
  (`packages/comb/src/interaction/interaction.test.ts`). It asserts that each move writes
  `pointerVersion` alone while the line follows the pointer.
- A browser test drags a connection (`examples/metric-tree/e2e/connect.spec.ts`). It asserts that
  the drag neither queries the engine nor redraws the connectors per move.
- The structural check of
  [ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md) fails when `render` reaches a
  writing action.
- A test in `packages/comb` hands the companion helper a store and a bridge
  (`packages/comb/src/store/companions.test.ts`). It asserts that the helper calls `nodeMoved` for
  each companion whose place the bridge reads as moved, and for no other.
- Each function of the companion helper takes the store as a `GraphStore`. Rule 3 of
  `scripts/check-structure.sh` fails when a file of `render` names `GraphStore`, so `render` cannot
  call the companion helper.
- `scripts/check-dependencies.sh` fails when `packages/comb` depends on a store library other than
  `zustand`.

**Not mechanically decidable:** whether a later shared helper takes the store as a `GraphStore`
too. Only then does rule 3 keep `render` from calling it, so the review holds it.
