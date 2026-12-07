# API-edits-report-companion-moves: Comb applies edits at once, reports each as a typed change, and lets the host application veto a user's edit

- **Status:** 🟢 accepted
- **Date:** 2026-12-01
- **Deciders:** Markus Brigl
- **Applies to:** `CombOptions` and the `Comb` interface in `packages/comb/src/api/`, the change types `comb` exports, the store's actions in `packages/comb/src/store/`, the gestures of `packages/comb/src/interaction/` that change the graph, and the fields of `NodeData` for containers, regions, border nodes, companions, and resizing

## Context

G-1 to G-6 and G-14 to G-17 make the graph editable. The host application adds nodes and edges,
changes their attributes, marks containers, divides nodes into regions, attaches border nodes and
companions, and lets the user resize a node. The user moves nodes, drops them into a container or
out of every one, connects them, deletes the selection, drags edge labels, resizes a node by its
resize handles, drags the line between two regions, and drags a border node along an outline.

The specification leaves persistence to the host application
([Non-Goals](../SPECIFICATION.md#non-goals)). So the host has to learn of every edit the user
makes. It owns what a graph means, so it has to be able to refuse an edge, a deletion, or a move
into a container its model does not allow. Q-3 asks for a public interface fully typed in
TypeScript and free of any UI framework. Q-7 asks that every change through it that names a node
the graph does not hold be refused with a typed error, the graph kept as it was.

Beside the editing methods below, the public interface has `load`, `updateNode`, and
`onSelectionChange`. [ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md) derives the
events to the host application from store changes in `api`, "so the host application sees one
sequence of events whatever caused them". The store keeps the structure and the engine the
coordinates. [API-trapped-engine-is-lost](API-trapped-engine-is-lost.md) makes every call that
needs the engine throw an `EngineLostError` once the engine is lost.
[ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md) adds and removes nodes and
edges in the engine one at a time.
[ARCH-regions-are-container-slots](ARCH-regions-are-container-slots.md) makes a divided node hold
its regions alone, gives each region a size apart from its extent, and stretches the last region
of a division to the rest. [ARCH-border-nodes-and-companions](ARCH-border-nodes-and-companions.md)
lets a border node ride another, its leader, as a companion: a move of the leader takes the
companion to its side, and removing the leader removes the companion. These three leave to the
public interface how the host application describes nesting and how its changes are reported and
refused.

Two shapes of data flow are common. In the *controlled* shape, as xyflow has it, the editor
proposes each change, and the application applies it and hands the graph back. In the
*uncontrolled* one, the editor applies the change and tells the application. The controlled shape
puts the host's code into every frame of a drag, and every edit round a copy of the graph, against
Q-1 at 50,000 nodes. Neither the store nor the engine can wait for the host. So Comb applies the
edit, and the host refuses in advance where it has to.

A refusal can be asked for in three ways: a callback that answers before the edit, a promise that
answers later, or an event the host cancels. A test decides a synchronous answer by its return
value in the same call. A promise leaves the gesture pending, with the canvas unsure what to show
and the nodes of the pending edge free to be deleted meanwhile.

Some refusals only the store's map from identifiers to slots can give:

- an identifier that `removeNodes`, `removeEdges`, or `updateEdge` names and the graph does not
  hold;
- an identifier of `addNode`, `addEdge`, or a user's connection that the graph holds already;
- an end of `addEdge` that the graph does not hold.

The engine keeps no identifiers
([API-bridge-counts-index-builds](API-bridge-counts-index-builds.md)), so the bridge crate cannot
check them against the graph it holds.
[ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md) makes them `api`'s.

The changes, the vetoes, and the methods are one contract between Comb and the host, each part
shaped by the others: a veto exists because the change is applied at once, and a change reports
what a method or a gesture did. This ADR records their interplay as one integration
([`AGENTS.md` §3](../../AGENTS.md#3-adr-rules), rule 1).

A veto is the host's code, and it may call `Comb` while it runs: add an edge, remove a node, update
one. `docs/CONVENTIONS.md` (*Host code may change the graph*) asks that after host code returns,
Comb decide from the graph as it stands then. A veto is asked about one proposal. Once the graph
has changed under it, its answer is about a graph that is gone. What `canDelete` was asked about
may no longer be what would go. A `canConnect` that removed the source or the target leaves the
user's edge without an end. One that added an edge between the two itself would leave the user's
edge beside its own, which
[API-edges-dock-nodes-or-edges](API-edges-dock-nodes-or-edges.md) (*Compatible*) does not let the
user make. So a gesture ends with nothing done once Comb told a change during the veto's call.
The check of the user's edge holds with that one exception: a `canConnect` that adds the edge `x`
and returns `x` throws no `duplicateEdge`.

A division of a node can strand nodes. `updateNode` may divide a container that holds nodes
directly, and a divided node holds its regions alone. A region's size can also differ from its
extent after a drag whose line or box ends where it began: each region at the drag's side takes
the extent it reached on the way. The host's copy of a region's size and the engine's have to
stay equal, so that a load of the host's copy lays the regions out as the engine does.

## Decision

We will apply every edit at once, report each as a typed change, and let the host application
veto a user's connection, deletion, or move into a container.

- **The rule:**
  - Comb applies every edit to the store and the engine at once.
  - Comb asks the host application synchronously before a user's connection, deletion, or move
    into a container.
  - Comb reports each change of the graph, whoever made it, to the listeners of `Comb.onChange`.
    It reports it as one value of a union discriminated by `kind`.
  - `CombOptions.canConnect` allows a connection only by returning the new edge's identifier.
  - `CombOptions.canDelete` allows a deletion only by returning `true`.
  - `CombOptions.canMoveInto` allows a move into another container only by returning `true`.
  - A veto allows only where Comb told no change of the graph during the veto's call.
- **Changes:** each carries `by`, `"user"` or `"host"`, and is one of:

  | `kind`         | `by`           | fields                                                   |
  | -------------- | -------------- | -------------------------------------------------------- |
  | `loaded`       | host           | none: `load` replaced the graph                          |
  | `nodeAdded`    | host           | `node`, the `NodeData` as Comb took it                   |
  | `nodeUpdated`  | host           | `id`, `patch` as Comb merged it                          |
  | `nodeMoved`    | user or host   | `id`, `x`, `y`, `container`: where a drag left the node  |
  | `nodeResized`  | user           | `id`, `x`, `y`, `width`, `height`, `moved`               |
  | `regionsMoved` | user           | `node`, `regions`, `moved`                               |
  | `nodesRemoved` | user or host   | `nodes`, and `edges`, every edge removed with them, ids  |
  | `edgeAdded`    | user or host   | `edge`, the `EdgeData` as Comb keeps it, defaults filled |
  | `edgeUpdated`  | host           | `id`, `patch` as Comb merged it                          |
  | `edgesRemoved` | user or host   | `edges`, ids                                             |
  | `labelMoved`   | user           | `edge`, `label`, `t`, `offset`: where a drag left it     |

  - `nodeMoved` carries `x` and `y` relative to `container`. `container` is the identifier of the
    container or the region the node lies in after the drag, or `null` on the canvas. For a border
    node, `nodeMoved` carries `side` and `offset` instead of `x`, `y`, and `container`.
  - A division moves nodes:
    - Where `updateNode` divides a region the patch keeps into regions of its own, each node that
      region held moves, at its world position, into the first of its new inner regions.
    - `updateNode` may also divide a node that holds nodes directly. Each of them then moves, at
      its world position, into a region not divided again whose box holds its position.
    - Of several such regions, the node moves into the last in the order of containers, where a
      drop there lands.
    - Where no such region holds it, the node moves into the first region, or that region's first
      region, to any depth.
    - Comb delivers a `nodeMoved` by the host for each node a division moves, after the
      `nodeUpdated`.
  - A change of a leader's place moves its companions
    ([ARCH-border-nodes-and-companions](ARCH-border-nodes-and-companions.md)):
    - Comb delivers a `nodeMoved` for each companion whose side or offset changed, with the `by`
      of the change that moved its leader.
    - That `nodeMoved` comes after the leader's `nodeMoved` or `nodeUpdated`, in the order of the
      companions in the graph.
    - A resize moves no leader and tells no companion.
  - `nodeResized` carries the node's new position, relative to its container, and its new size.
    - `moved` lists `{ id, x, y }` for each node the node holds whose position relative to it
      changed, since a resize at the left or the top keeps the content's world position.
    - `regions` lists `{ id, size }` for each of its regions whose size the resize changed
      ([ARCH-regions-are-container-slots](ARCH-regions-are-container-slots.md)).
  - `regionsMoved` carries the divided node, `regions` as `{ id, size }` for each region whose size
    the drag of a line changed, and `moved` as above for the nodes in them.
  - `nodesRemoved` names the nodes the gesture or the call named. Beside them it names everything
    they hold, their border nodes, and the companions of any border node among them. Its `edges`
    names every edge at any of them and every edge that ends on one of those.

  The selection stays with `onSelectionChange`; it is no change of the graph.
- **Delivery:**
  - `onChange(listener)` returns the function that removes the listener, like
    `onSelectionChange`.
  - Comb delivers a change synchronously, after the store and the engine hold it and before the
    call or the input event that made it returns, in the order made.
  - Comb delivers `nodeMoved`, `nodeResized`, `regionsMoved`, and `labelMoved` once, when the
    pointer is released, not per frame of the drag.
  - Comb delivers none of them for a drag that moved nothing or that a veto took back.
  - Comb still tells a region's changed size after a drag whose line or box ends where it began.
    Each region the drag changed then holds the extent it ended at.
  - The store's action records the kind of the change and the identifiers it touched, never a
    coordinate ([ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md), *The graph's
    coordinates*).
  - `api` derives the delivery from that store change, as
    [ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md) asks. `api` reads the positions
    a change carries from the engine's buffer as it delivers.
  - Where an edit also clears the selection, Comb delivers its change before `onSelectionChange`
    reports `null`.
  - Lists of identifiers are `readonly string[]`.
- **Graph data of nesting:** `NodeData` has these optional fields. The bridge crate checks each as
  a load checks a field, and a refusal names the node and the field.
  - `container` is the identifier of the container or the region the node lies in. A node without
    it lies on the canvas. A node's `x` and `y` are relative to its container where it has one.
  - `isContainer` is `true` for a container, which may hold nodes even while empty. A node without
    it holds none. The bridge crate refuses a node whose `container` names a node without it.
  - `divide` is `"across"` for regions side by side or `"down"` for regions one above the other.
  - `regions` is the list of the node's regions. Each has an identifier, an optional name, a size,
    a line, `"solid"` or a dash pattern, and optionally `divide` and `regions` of its own. A node
    with regions is a container.
  - `attachedTo` is the identifier of the node a border node sits on. A border node carries `side`
    and `offset` with it, in place of `x`, `y`, and `container`.
  - `rides`, on a border node alone, is the identifier of the border node it rides as a companion,
    its leader. The bridge crate refuses a `rides` that names no border node. It refuses a leader
    attached to another node or riding one itself, and a `side` other than the leader's.
  - `resizable` is `true` where the user may resize the node by its resize handles.

  A node carries `x` and `y` or `attachedTo`, never both. The TypeScript type of `NodeData` is a
  union of a node and a border node. Identifiers of nodes and regions share one space.
- **Methods of `Comb`:**
  - `addNode(node: NodeData)`.
  - `removeNodes(ids: readonly string[])` removes with those nodes everything they hold, their
    border nodes, the companions of any border node among them, and the edges at any of them.
  - `addEdge(edge: EdgeData)`.
  - `updateEdge(id, patch)`: the patch may set `color`, `arrow`, `sourceSide`, and `targetSide`.
    It may set `dash` or clear it with `null`, set `labels` or clear them with `null`, and set
    `lightning`.
  - `updateNode(id, patch)` may also set `height`, `outline`, `resizable`, `regions`, and `divide`.
    A region the patch leaves out goes with everything it holds.
  - `updateNode(id, patch)` may also set a border node's `side` and `offset`, which moves its
    companions. No patch sets `rides`.
  - `removeEdges(ids: readonly string[])`.
  - `worldPointAt(clientX, clientY)` returns the world point under a point of the page in the
    coordinates of the browser's viewport, for a drop from the host's palette (G-1).

  Each method but `worldPointAt` returns nothing. Each method that changes the graph changes all
  it names or nothing. It throws a `GraphDataError` on a refusal, and an `EngineLostError` once the
  engine is lost ([API-trapped-engine-is-lost](API-trapped-engine-is-lost.md)). `worldPointAt`
  needs no engine and keeps working. It throws a `RangeError` on a coordinate that is not finite,
  like `setViewport`.
- **Validation:**
  - `api` reads each input once into primitives
    ([ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md)).
  - The bridge crate checks what a load would check of that one node or edge. It checks a patch
    of `updateEdge` as a load checks those fields.
  - The limits of a load hold for the graph after the edit. They limit the count of nodes and
    edges, and the code units of all identifiers it holds, which the store counts.
  - `api` refuses, as the store's map shows, as
    [ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md) decides:
    - an unknown node (`unknownNode`);
    - an unknown edge (`unknownEdge`);
    - an identifier the graph holds already (`duplicateNode`, `duplicateEdge`);
    - an edge to a node the graph does not hold (`missingNode`).
  - Every kind of refusal is a kind of the generated `GraphDataProblem`
    ([API-bridge-counts-index-builds](API-bridge-counts-index-builds.md)), never one written in
    TypeScript.
- **Vetoes:** Comb calls each synchronously, in the input event that ends the gesture, and never
  for the host application's own calls. Where one throws, Comb makes no edit, ends the gesture,
  and then throws the error on.
  - Comb calls `canConnect({ source, sourceSide, target, targetSide })` when the user releases a
    connection over a connector Comb would connect to.
    - It returns the identifier of the new edge as a string, or `false` to refuse.
    - Any other value refuses as `false` does, with no error, so a callback that forgets to return
      makes no edge.
    - Without `canConnect`, Comb begins no connection: Comb has no name to give the edge.
  - Comb calls `canDelete({ nodes, edges })` when the user deletes the selection.
    - `nodes` holds the selected node and everything that would go with it: what it holds, its
      border nodes, and their companions.
    - `edges` holds every edge that would go with the nodes, as the engine names them before it
      removes anything ([ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md)).
    - Both are `readonly string[]`.
    - Comb deletes only where it returns `true`. Without `canDelete`, a deletion is allowed.
  - Comb calls `canMoveInto({ node, container })` when the user releases a dragged node over a
    container or a region other than its own, or outside every container while it lies in one.
    - `container` is the identifier of the topmost container or region under the pointer, or
      `null` for the canvas.
    - The dragged node, what it holds, and its regions are never that container.
    - Comb moves the node into it only where it returns `true`. Otherwise Comb takes the whole
      drag back, the node stands where it stood before it, and Comb delivers no change.
    - Without `canMoveInto`, a move into a container is allowed.
    - A drag that ends in the node's own container asks nothing.
- **A veto during whose call Comb tells a change:**
  - This rule covers a change of the graph that the store records between a veto's call and its
    return. Comb tells such a change to the listeners of `onChange` as it records it.
  - The gesture then ends with nothing done, whatever the veto returned. The gesture adds no edge
    and removes nothing. Comb delivers no change of the user's and throws nothing. This holds even
    where `canConnect` returned an identifier, or `canDelete` or `canMoveInto` returned `true`.
  - What the veto did through `Comb` stands, and Comb delivered it as that call delivers it.
  - A change of the selection or the viewport is no change of the graph. It leaves the gesture to
    the veto's answer.
  - Comb refuses a veto that throws as above, and throws its error on after the gesture ended,
    whether or not Comb told a change during its call.
  - One module of `api` asks the vetoes, beside the user's edits, and states this rule once.
- **The user's edge:**
  - Except where Comb told a change during the veto's call, `api` checks the identifier that
    `canConnect` returns as the identifier of an edge `addEdge` receives. `api` reads it once.
  - The bridge crate refuses it where it is too long. It refuses it where it holds a lone
    surrogate, which `api` hands over as `false`
    ([ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md)).
  - `api` refuses it where the graph holds an edge of that identifier already.
  - A refused identifier refuses the connection. Comb makes no edge, delivers no change, ends the
    gesture, and then throws the `GraphDataError` of the generated kind from the input event. It
    throws it as it throws the error of a callback that threw, so that the host's mistake reaches
    the page as an error.
  - Comb draws a connection made with the defaults of an edge without appearance. Comb delivers it
    as `edgeAdded` with `by: "user"`.
- **A drop from the palette** is the host application's own `addNode`, so it arrives as
  `by: "host"`. A host that persists only `by: "user"` persists a drop in its own drop handler.
- **Resizing:**
  - A selected node whose `resizable` is `true` shows eight resize handles in the overlay: at its
    four corners and the middles of its four sides.
  - A drag of one resizes the node from that side or corner. It keeps the world positions of the
    nodes the node holds.
  - The node never grows smaller than its content or than the boxes of the nodes that lie directly
    in it. It never grows smaller than 8 world units a side.
  - A resize keeps a node shape that is as high as wide so.
- **Deleting:**
  - With the canvas focused, Delete or Backspace deletes the selection, after `canDelete`. The
    selection is a node with every edge at it, or an edge alone.
  - The deletion clears the selection.
  - The canvas takes focus when pressed.

**Out of scope:**

- undo and redo, copy and paste, and a selection of more than one item;
- moving a node from the host application, into a container among them, which the host does by
  removing the node and adding it again;
- a veto on a resize or on a line's drag;
- node content (G-10);
- a refusal the host gives later than the gesture.

## Latitude

None.

## Alternatives considered

- **Controlled, the host applies every change** — the host keeps the one copy of the graph and
  Comb shows what it is handed. But each edit and each frame of a drag waits on host code and a
  round of the graph through `load` or a diff, against Q-1. The store and the engine would hold a
  graph that is not yet the host's.
- **Report the user's changes only** — the host never hears back what it did itself, and no `by` is
  needed. But [ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md) asks for one sequence
  of events whatever caused them, and a host that mirrors the graph from `onChange` would miss its
  own calls.
- **A listener per kind of change** (`onNodeAdded`, `onEdgesRemoved`, …) — each narrowly typed,
  but a listener per kind where one switch on `kind` does, and a new kind is a new method rather
  than a new member of the union, as the error kinds are.
- **Asynchronous vetoes returning a promise** — a host can ask its server first, but the gesture
  stays pending: the canvas has to show an edge that may not be, the user may delete one of its
  nodes meanwhile, and a test has to wait on timing. A host that needs its server refuses at once
  and calls `addEdge` itself once the server agrees, with the proposal it was given.
- **A cancelable event, as the DOM's `preventDefault`** — familiar, but several listeners could
  disagree, and allowing by default where a listener forgot to return makes a forgotten case an
  edit; returning `true` to allow makes it a refusal.
- **Comb applies and the host undoes** — no veto at all, the host removes what it does not allow,
  but the canvas shows the edge for a frame, and the host hears two changes for none.
- **Comb names the user's edge**, such as the first free `edge-n` — a boolean veto and no callback
  needed to connect. But Comb's names would share the host's namespace, a host naming its own
  edges `edge-n` would meet a `duplicateEdge`, and the host would rename or map every edge the user
  draws.
- **The refused identifier reported through `onChange` or a listener of its own** — no error
  escapes an input event, but a refusal is no change of the graph, and a listener only for the
  host's own mistake is more interface than throwing the error the method calls throw.
- **Vetoes as listener methods of `Comb`** — they could change while Comb runs, but each is one
  function, not a list, and a host that needs to change one reads its own state inside it.
- **A veto during whose call Comb tells a change: re-check and carry out against the changed
  graph** — the connection would add its edge where both nodes still exist and no edge joins
  them, and the deletion would recompute what goes. The veto would then have allowed something it
  was never asked about: a deletion that now takes an edge the veto added, a connection beside an
  edge the veto drew between the same nodes. Asking the veto again could loop with a veto that
  changes the graph each time.
- **A veto during whose call Comb tells a change: throw a typed error** — a `GraphDataError` from
  the input event, as a refused identifier is thrown. The host's call that changed the graph
  succeeded, and the host chose to make it. Reporting that as its mistake makes every host that
  edits in a veto handle an error for a case it made on purpose, and a deletion would throw where
  it can end silently.
- **The veto's answer stands whatever changed during its call** — the identifier `canConnect`
  returns is checked and the edge added as when nothing changed, and a deletion `canDelete` allowed
  is made, or silently dropped, as each gesture happens to handle it. But a `canConnect` that
  removed the source or the target throws `missingNode` from the pointer's release. One that added
  an edge between the two itself gets a second edge from the user's gesture beside its own, which
  [API-edges-dock-nodes-or-edges](API-edges-dock-nodes-or-edges.md) (*Compatible*) does not let the
  user make. One that adds the edge `x` and returns `x` meets a `duplicateEdge` for a case it made
  on purpose, and the vetoes answer the same situation differently.
- **Count only a change that touches the proposal's nodes or edges** — an `updateNode` of a third
  node would leave the gesture to the veto's answer. But a change touches a proposal in more ways
  than by naming its items: an edge the veto adds between the two nodes makes the connection no
  longer compatible ([API-edges-dock-nodes-or-edges](API-edges-dock-nodes-or-edges.md)), one it
  adds at a node to delete joins what would go, and a slot freed and reused moves what an
  identifier names. Deciding which changes touch the proposal is a second check of compatibility
  and of what goes, run on host-made state, where one comparison of the store's change before and
  after the call is exact and costs nothing.
- **Vetoes on a connection and a deletion alone, and no change for containers, regions, border
  nodes, or resizing** — the interface as it stood before G-14 to G-17. It did not stand: a host
  could neither refuse a move into a container nor learn of a resize, a line's drag, or a border
  node's move.
- **A container as any node that holds one** — no field, but no empty swimlane or composite state,
  and a drop could make any node a container.
- **The container under the node's centre as the drop target** — independent of where the user
  grabbed the node, but the pointer is where the user looks.
- **A change of its own for a move into a container** — a host that cares only for that filters
  more easily, but one drag delivers two changes.
- **A refused move left where it was dropped, in the old container** — the user's drag stays, but
  the node then lies over a container it does not belong to.
- **The content moving with the left or the top edge** — one change instead of a list, but the
  content jumps as the user drags, which UML tools do not do.
- **A division of a node that holds nodes refused** — no node moves unasked, but a host could not
  divide a container it filled, and a swimlane or a composite state is often filled first.
- **Every node a division moves into the first region** — one rule for a kept region's content and
  for what the node held, but a node lying in the second partition's place would land in the first
  and be drawn outside it.
- **The moves of a division left untold, only a kept region's content told** — no further change,
  but the host's copy of the graph would keep the node in a container that holds regions alone.
- **Nothing told of a drag whose line or box ends where it began** — no change for a gesture the
  user sees as undone. But the host's copy would keep a region's size the engine no longer holds,
  and a load of that copy would lay the regions out otherwise than the engine did.
- **Border nodes that move only with the node they are attached to** — no `rides` field and no
  `nodeMoved` for a companion, the interface as it stood before companions. It did not stand:
  [ARCH-border-nodes-and-companions](ARCH-border-nodes-and-companions.md) lets a border node ride
  another as a companion, and a host application would neither name a leader nor learn where a
  leader's move took its companion.
- **A companion's place relative to its leader** — `rides` and a difference of offsets in place of
  `attachedTo`, `side`, and `offset`. A move of the leader would change no companion's data and
  need no `nodeMoved`. But a host application that draws or stores a companion's place would
  compute it, and a border node would have two shapes of data.
- **Only the leader's `nodeMoved`** — fewer changes, but every host application repeats the
  geometry of [ARCH-border-nodes-and-companions](ARCH-border-nodes-and-companions.md) to keep its
  copy equal to the engine's.

## Sources / Prior art

- The maintainer's answers that shaped the nesting (2026-11-17), the moves of a division and the
  sizes after a drag that ends where it began (2026-11-25), and the companions (2026-12-01,
  2026-12-02).
- xyflow (React Flow), *Uncontrolled flow*: controlled means the application holds the state of
  nodes and edges, uncontrolled that React Flow handles it internally —
  <https://reactflow.dev/learn/advanced-use/uncontrolled-flow>; its `NodeChange`, a union
  discriminated by `type` (`dimensions`, `position`, `select`, `remove`, `add`, `replace`) —
  <https://reactflow.dev/api-reference/types/node-change> (both read 2026-10-24).
- Svelte Flow, `onbeforedelete` and `onbeforeconnect` on `<SvelteFlow />` —
  <https://svelteflow.dev/api-reference/svelte-flow>; `OnBeforeDelete` takes `{ nodes, edges }`
  and returns `Promise<boolean | { nodes, edges }>`, false to abort —
  <https://svelteflow.dev/api-reference/types/on-before-delete> (both read 2026-10-24): the
  asynchronous alternative above, with the nodes and edges of a deletion in one argument, as
  `canDelete` has them.
- The `Comb` interface, `api/index.ts`, and the store, `store/index.ts` (read on 2026-10-24).
- `interaction/delete.ts`, whose comparison of the store's change before and after `canDelete`
  this decision takes for every veto, and `connectorOf` in `api/index.ts`, where the user's edge
  is made (read on 2026-10-25).

## Consequences

- Positive: one listener and one switch tell the host everything that changed, and its type says
  what each change holds.
- Positive: a veto is decided in the same call, so a test asserts it by returning `false` and
  finding no edge.
- Positive: every edge carries a name of the host's, the user's too, so the host persists it as it
  comes.
- Positive: edits never wait on the host, so a drag and an edit cost what they cost in Comb (Q-1).
- Positive: a host that edits the graph in a veto gets exactly the graph it made, for every
  gesture, and no error from the page. The user's gesture never names a node the graph no longer
  holds, so it never throws `missingNode` for a graph the host changed (Q-7 holds without a
  refusal the host did not cause).
- Positive: the rule after a veto stands in one place, so a further veto would take it as it is.
- Positive: a host application stores a companion's place as it stores any border node's, from
  the `nodeMoved` it receives, and keeps its copy of a region's size equal to the engine's.
- Negative / trade-offs: a host that persists has to filter `by: "host"` out, or it stores its own
  calls twice. What it adds through its own calls, a palette drop among them, it persists where it
  makes the call.
- Negative / trade-offs: a refusal that needs the host's server cannot be given during the
  gesture.
- Negative / trade-offs: a host has to give `canConnect` to let the user connect at all, where a
  missing `canDelete` or `canMoveInto` allows; and `canConnect` answers two questions at once,
  whether and under which name.
- Negative / trade-offs: a refused identifier surfaces as an error thrown from an input event,
  which the host sees in its error handling for the page, not at a call of its own.
- Negative / trade-offs: the public interface carries the methods, the vetoes, the fields of
  nesting, and the change types, each a promise to every host application (Q-3).
- Negative / trade-offs: a veto during whose call Comb tells a change has its answer ignored
  without being told. The change it made through `Comb` is how the host learns what happened. An
  identifier it returned is not checked, so a mistake in it goes unseen, which narrows what *The
  user's edge* reports through the typed errors of Q-7.
- Negative / trade-offs: the meaning of the vetoes holds a case a host has to know: any change of
  the graph counts, also one unrelated to the proposal, such as an `updateNode` of a third node.
- Negative / trade-offs: a drag of a leader tells one `nodeMoved` per companion besides its own,
  and a division tells one per node it moves, so one gesture or one call is not always one change.
- Follow-ups:
  - moving a node from the host application, and bringing an existing one to the front;
  - a selection of several items, which would widen `canDelete` and the removal changes, not their
    shape;
  - whether a veto is told that its answer was dropped, should a host ask for it.

## Enforcement

Each test below cites this ADR with `Verifies: API-edits-report-companion-moves`.

- **Changes:** browser tests in `examples/metric-tree/e2e/` make each change of the table. The
  host application makes it through the public interface, and the user through the canvas where
  the user can. The tests assert the one change `onChange` delivers, its `kind`, `by`, and fields,
  and that it arrives before the call returns.
- **Vetoes:** browser tests do the following.
  - They connect two nodes with `canConnect` returning an identifier, `false`, `undefined`, a
    number, an identifier the graph holds, and one past the length limit, and throwing.
  - They delete the selection with `canDelete` returning `true`, `false`, and `undefined`, and
    throwing.
  - They assert that only an identifier the graph does not hold connects, under that identifier,
    and that only `true` deletes.
  - They assert that a refused gesture delivers no change.
  - They assert that a thrown error and the `GraphDataError` of a refused identifier reach the
    page after the gesture ended.
  - They assert that without `canConnect` no connection begins.
- **A veto during whose call Comb tells a change:**
  - Browser tests in `examples/metric-tree/e2e/connect.spec.ts` release a connection with a
    `canConnect` that removes the target and returns an identifier. They assert that no edge is
    added, no change of the user's is told, and no error reaches the page.
  - With a `canConnect` that adds an edge between the two nodes itself and returns another
    identifier, they assert that only its own edge exists.
  - With a `canConnect` that sets the viewport, fits the view, and returns an identifier, they
    assert that the edge is made.
  - With a `canConnect` that adds an edge and then throws, they assert that only its own edge
    exists and its error reaches the page after the gesture ended.
  - Browser tests in `examples/metric-tree/e2e/delete.spec.ts` delete with a `canDelete` that adds
    an edge and returns `true`, and with one that adds an edge and then throws. They assert that
    nothing is deleted. With one that sets the viewport and returns `true`, they assert that the
    deletion is made.
  - Unit tests in `packages/comb/src/interaction/delete.test.ts` assert the same of a veto that
    updates a node and of one that changes the selection.
- **Refusals:** browser tests call each method of *Methods of `Comb`* with an unknown identifier,
  a duplicate one, and a value of the wrong type. They assert a `GraphDataError` of the generated
  kind and a graph as it was. They also `Verifies: Q-7`. A test asserts that every kind `api`
  builds is one of the generated `GraphDataProblem`.
- **Nesting:** browser tests of `examples/metric-tree/` do the following.
  - They drop a node into a container with `canMoveInto` returning `true`, `false`, and throwing.
    They assert the one `nodeMoved` with its container, or the node back where it stood and no
    change.
  - They resize a container at its left edge and assert `nodeResized` with the moved content.
  - They drag the line between two regions and assert `regionsMoved`.
  - They resize a divided node, whose last region took the rest, out and back to the box it began
    at. They assert one `nodeResized` whose `regions` name that region with the extent it holds.
    They drag a line of it out and back to where it began and assert `regionsMoved`. These tests
    stand in `examples/metric-tree/e2e/regions.spec.ts`.
  - They drag a border node and assert `nodeMoved` with its side and offset.
  - They drag a leader round its node's corner. They assert a `nodeMoved` for it and then one for
    each companion, on the leader's new side. They update a leader's offset through `updateNode`
    and assert a `nodeMoved` by the host for each companion after the `nodeUpdated`.
  - They load a companion whose `rides` names no border node, a leader on another node, a leader
    that rides itself, and another side. They assert a `GraphDataError` for each.
  - They remove a leader and assert that `nodesRemoved` names its companions and the edges at them.
  - They divide a container that holds nodes through `updateNode`. They assert one `nodeMoved` by
    the host per node after the `nodeUpdated`. Each node lies where it lay, in the region at its
    position, or in the first region where no region holds it.
  - They delete a container and assert that `nodesRemoved` names its content and the edges at it.
- **Nesting in the UML example:**
  - Browser tests move an action into another partition and out of the activity's frame, which
    the example's `canMoveInto` allows and refuses. They assert the one `nodeMoved` with the
    partition, or the action back where it stood and no change.
  - Browser tests release a drop with a `canMoveInto` that removes the target container and
    returns `true`. They assert that the drag is taken back and no change of the user's is told.
  - Browser tests drag a container over a container it holds and assert that `canMoveInto` is not
    asked for it.
- **Types:** a type test in `packages/comb/src/` asserts that `GraphChange` admits exactly the
  kinds of the table.
