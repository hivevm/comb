# ARCH-engine-edits-nested-graph: The engine edits its graph in place, one node or edge at a time, reuses freed slots, nests nodes in containers, and draws containers below the other nodes

- **Status:** 🟢 accepted
- **Date:** 2026-11-17
- **Deciders:** Markus Brigl
- **Applies to:** `crates/engine/src/graph.rs`, `crates/engine/src/spatial.rs`, the exports of `crates/engine-wasm` that add and remove nodes and edges, the order in which `packages/comb/src/render/` binds node views and particles, and the map from identifiers to slots and the per-slot lists of `packages/comb/src/store/`

## Context

G-1, G-3, and G-4 ask for nodes and edges to be added and removed one by one: the host
application adds a node or an edge, the user connects two nodes or deletes the selection. A
load builds the whole graph: the node and edge buffers, the lists of edges at each node, and both
grids of the spatial index, each sized for the items it was built with. Lists of edges built as
one packed array (`offsets` and `incident`) would take no item in or out, so that changing the
graph's structure through a load would mean building all of it again.

Q-1 asks for 60 fps with 50,000 nodes and 50,000 edges. A load of that graph takes a good part of
Q-2's second, so an edit that reloads costs that much per edit, and a host application that adds
nodes in a loop pays it each time. A frame of 16.7 ms has no room for it.

A slot is the index of a node or an edge in the engine's buffers, the same on both sides of the
bridge. The shell keeps the map from identifiers to slots, and every call into the engine after a
load names slots ([API-bridge-counts-index-builds](API-bridge-counts-index-builds.md), *Slots*),
which leaves open when slots are compacted after deletions. Removing an item leaves its slot empty;
what fills it decides whether slots stay dense, whether the buffers grow with every edit, and in
what order nodes are drawn, since the scene and the hit test need an order of nodes that says which
one is on top ([REN-virtualized-nested-scene](REN-virtualized-nested-scene.md)). A node the host
application adds has to come to the front, where the user dropped it, also when it takes a freed
slot below others; slot order alone cannot give that.
[REN-virtualized-nested-scene](REN-virtualized-nested-scene.md) binds node views and particles in
the order of the nodes' ranks below, and edges and edge labels in slot order.

The spatial index is a uniform grid over the extent it was built for; items beyond the extent
fall into its border cells, it counts them, and it is built again once more than an eighth of the
items, and at least 16, lie beyond (`Graph::translate`). An item that would cover more than 64
cells lives in an overflow list every query scans.

G-14 places nodes in containers, at any depth: a node in a container is drawn above it and moves
with it, the user drops a node into a container or out of every one, and an edge connects nodes at
any depth. UML 2.5.1 needs it for activity partitions, interruptible and expansion regions,
composite states, and the subject of a use case (G-12). The human chose that the host application
gives a node's position relative to its container, so that a container's move is one change of one
node; that a node may reach past its container's outline; and that removing a container removes
what it contains.

Every edge lies below every node ([REN-virtualized-nested-scene](REN-virtualized-nested-scene.md)),
so a container drawn as a node would cover the edges between the nodes it contains. A container
is therefore drawn below every edge, and every other node above every container.

## Decision

We will edit the engine's graph in place, one node or edge at a time, reuse freed slots, order
nodes for drawing and hitting by a rank, and nest nodes in containers that are drawn and hit below
the other nodes.

- **Edits:** the engine edits the graph in place.
  - An addition takes the most recently freed slot of its kind, or a new slot after the last.
  - A removal frees its slot. It takes the item out of the spatial index and out of the lists of
    edges at its nodes.
  - No edit builds the graph again.
  - No edit builds the index again, beyond the rule of *The spatial index*.
  - Every node carries a rank that orders drawing and hitting. A node added takes the highest.
  - A node lies in a container or on the canvas, at a position relative to its container.
- **Free slots:** the engine keeps a list of free slots for nodes and one for edges, last freed
  first out.
  - An addition pops from that list. It appends a slot after the highest when the list is empty.
  - The engine chooses the slot and returns it. The shell records it.
  - A load empties both lists and numbers slots from 0, so a load gives node `i` and edge `i`
    slot `i`.
- **A free slot holds nothing:** no query, hit test, or inspection returns it.
  - An export that names a free slot treats it as a slot beyond the graph.
  - Where the export refuses a slot beyond the graph, it refuses the free slot.
  - Where inspection answers for a slot beyond the graph instead, with NaN for its ends, it
    answers so for the free slot. The shell's mistake never comes back as a stale node.
  - The slot's position and size stay in the buffers until an addition takes the slot again.
    Nothing reads them.
  - A rebuild of the index, its extent, its cell side, and the counts of its rule cover only the
    slots in use.
- **Lists of edges at a node:** each node slot keeps its own list of the edge slots at it.
  - Adding an edge appends it to the lists of its ends. Removing one takes it out of them.
  - The engine answers which edges are at given nodes without removing anything, so that the
    shell can name them before a deletion.
  - Removing a node removes every edge at it in the same call. The engine returns their slots, so
    that the shell learns which edges went with it.
- **The spatial index:** the grids add an item into the cells its bounds meet and remove it from
  them. They grow their per-item records as slots are appended.
  - The extent stays. An item added beyond it counts as one moved beyond it.
  - The rule that builds the index again after moves holds for additions as it does for moves.
  - Removing an item that lay beyond the extent lowers the count.
  - The engine also builds the index again once the slots in use of a kind exceed twice the count
    it was built for. A grid has at most four cells per item it was built for. So a graph loaded
    small and grown inside its extent keeps cells as small as a load would give it.
  - A rebuild costs what the index part of a load costs. It happens at most once per doubling or
    per eighth of the items moved beyond the extent. So its cost per edit is constant on average.
    The frame that holds it may miss Q-1.
- **Containers:** a node is a container where the host application marks it so.
  - Every node lies in one container or on the canvas, at any depth.
  - The engine keeps, per node slot, the slot of its container or none.
  - The engine keeps, per container slot, the list of the slots it contains, as it keeps the
    lists of edges at a node.
  - The engine refuses a load or an edit that would put a node in a node that is no container.
  - It refuses one that would put a node in itself, or in a node it contains.
  - Each such refusal is a typed error, and the graph stays as it was.
- **Positions:** a node's position is relative to the top left corner of its container. On the
  canvas it is a world position.
  - The engine keeps each node's world position, the sum of the positions along its chain of
    containers.
  - Queries, the hit test, the edge geometry, and the spatial index read these world positions
    from the buffers.
  - A move of a container moves the world positions of everything it contains, and their entries
    in the spatial index, in the same call. It takes time linear in what the container holds.
    Every edge at them follows.
- **Bounds:** the engine culls, queries, and hits each node by its own box alone.
  - A node may reach past its container's outline.
  - A container's box does not grow to hold it.
- **Moving into a container:** an export puts a node into a container or onto the canvas.
  - It keeps the node's world position, so its relative position changes.
  - The node takes the next rank, as an added node does.
- **Removing a container:** removing a container removes everything it contains, at every depth,
  and every edge at any of them, in the same call. The engine returns their slots.
- **Draw order of nodes:** the engine keeps a rank per node slot, a `u32`.
  - A load ranks node `i` as `i`, so after a load rank order is slot order.
  - Each node added takes the next rank, one above the highest given.
  - Containers come before all other nodes.
  - Among containers, a container comes after its own container.
  - Containers in one container, or on the canvas, come in the order of their ranks, each followed
    by what it contains.
  - The other nodes come in the order of their ranks, whatever container they lie in.
  - Each of them is followed directly by the border nodes attached to it, in the order of their
    ranks ([ARCH-border-nodes-and-companions](ARCH-border-nodes-and-companions.md)).
  - A border node of a container follows every container, at the place of the container's rank
    among the other nodes.
  - This is the one order of drawing and hitting nodes.
  - A query returns the containers it found and the other nodes it found as two lists in that
    order.
  - The shell binds node views and particles in the order the query returns them, so the last
    bound is drawn on top.
  - The hit test of nodes takes, of the nodes that hold the point, the last in that order. So it
    takes a node that is no container before every container, and among containers the last.
  - Where the next rank would pass `u32::MAX`, the engine first renumbers the ranks in use from 0
    in their order. This happens once per four billion additions.
  - Edges and edge labels keep slot order.
- **The limits of a load**
  ([ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md)) hold after every edit.
  - The slots in use of each kind stay within the limit.
  - An addition takes a free slot before a new one, so the highest slot stays within it too.
- **The shell's side:** the map from identifiers to slots drops the identifier of a removed item.
  It gains that of an added one with the slot the engine returned.
  - The store's per-slot lists of nodes and edges hold no entry at a free slot.
  - Every reader of them skips such a hole, as the scene already reads only the slots a query
    returns.
  - The shell clears a selection that names a removed item.

**Out of scope:** the layer the scene draws containers in; how the host application marks a
container and how a move into one is reported and refused, which the public interface decides;
where an edge at a container docks; compacting slots between loads, which this decision makes
unnecessary; adding or removing many items as one batch, beyond removing a node's edges and a
container's content with it; undo, which the host application owns
([ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md)).

## Latitude

None.

## Alternatives considered

- **A node added last drawn on top of every node, a container as any other node by its rank** —
  the first form of this decision, before containment: no order beyond the ranks, but a container
  added last covers every edge and every node inside it.
- **Absolute world positions for every node** — no sum along the chain, but a move of a container
  writes and reports the position of everything it contains.
- **One order for the whole tree, edges of each container drawn above it** — the drawing of UML
  tools, also where two containers overlap, but one edge mesh and one draw call per container
  instead of one in all, against Q-1 where a diagram holds many containers.
- **A container that grows to hold what it contains** — no node reaches past its outline, but
  every move near the outline resizes the container and reports a change the user did not make.
- **A container that clips what reaches past it** — nothing drawn outside, but a mask per
  container, and an edge to a clipped node ends where nothing is drawn.
- **Content moved up a level when its container is removed** — nothing lost, but UML tools remove
  a composite state, a partition, or a subject with what it holds, and the user deletes a part
  where the whole was meant.
- **The tree of containers kept by the shell alone** — no change to the engine, but the engine's
  queries, hit test, and edge geometry need world positions, so the shell would write every
  descendant's position across the bridge on each move of a container.
- **Reload per edit** — no new code in the engine, and every edit is exactly a load, but an edit
  then costs what a load costs, against Q-1 at 50,000 nodes.
- **Append only, removed slots left as holes** — a new node always takes the highest slot, so it is
  drawn on top, but every addition grows the buffers and the grids for good. A session that adds and
  removes reaches the limit of 1,000,000 slots without holding as many items, and needs the
  compaction [API-bridge-counts-index-builds](API-bridge-counts-index-builds.md) leaves open, which
  renumbers slots under the shell's map.
- **A draw-order key the shell keeps** — the scene would sort the found node slots by a key of
  its own per frame, in JavaScript, and the engine's hit test would still need the same key to
  find what is drawn on top, so the key would cross the bridge anyway.
- **Nodes never reuse a slot** — a new node then is always the highest slot and on top, but the
  node buffers grow with every addition, as under *Append only*.
- **Swap-remove, the last slot moved into the freed one** — slots stay dense and no free list is
  needed, but the moved item changes its slot: the shell's map, the store's lists, every edge
  that names the moved node, and every view bound to it would follow, in one edit.
- **Lowest free slot first** — slots fill from the bottom, which keeps the highest slot low, but a
  heap or a sorted set instead of a list, for a gain the limits do not need.
- **A packed list of edges per node, rebuilt on an edit** — one array for all nodes, as a load
  alone would need; an edit would rebuild it in time linear in the edges, the cost this decision
  avoids.

## Sources / Prior art

- The human's answers of 2026-11-17 on positions, layers, nodes past the outline, and removal.
- The slot map and the generational arena, which reuse freed slots through a free list: the
  `slotmap` crate — <https://docs.rs/slotmap>; and Catherine West, *Using Rust for game
  development* (RustConf 2018) — <https://kyren.github.io/2018/09/14/rustconf-talk.html> (both read
  2026-10-24). This decision keeps the free list without generations, because the shell's map from
  identifiers is the one source of names, and every name is checked against it before a slot
  crosses.
- `Graph::new`, `Graph::translate`, and `Grid` in `crates/engine` (read on 2026-10-24).

## Consequences

- Positive: an edit costs time in the number of edges at the nodes it touches and the cells their
  bounds cover, plus the overflow list the removal searches, not in the size of the graph, which
  serves Q-1.
- Positive: slots stay as dense as the graph is large; buffers grow only with the graph.
- Positive: a load stays what it is, so Q-2 and every test of a load keep their meaning.
- Positive: a node the host adds appears on top of every node that is no container, where the
  user dropped it, and is hit first.
- Positive: a container's move is one change of one node for the host application, and the edges
  between the nodes it contains stay visible above it.
- Negative / trade-offs: a move of a container costs time in what it contains; dragging a
  container with thousands of nodes inside it may miss Q-1 in that frame.
- Negative / trade-offs: where two containers overlap, a node inside the lower one is still drawn
  above the upper one, and edges are drawn above both, which UML tools would not do.
- Negative / trade-offs: a node that reaches past its container's outline is not clipped, so a
  diagram can show a node outside the container it belongs to.
- Negative / trade-offs: a query sorts the node slots it found by rank, `k log k` for `k` found,
  the same cost as a sort by slot; the engine keeps four bytes per node for the rank, and 16 bytes
  per slot, up to the highest slot that lies in a container, for each contained node's position
  relative to its container, so that a container moved or placed back puts its content exactly.
- Negative / trade-offs: node order and slot order part after the first addition, so a test or a
  reader that takes the highest slot for the top node is wrong from then on.
- Negative / trade-offs: the frame in which a rebuild for growth or moves falls costs what the
  index of a load costs, which at 50,000 nodes may exceed one frame.
- Negative / trade-offs: a list per node is a small allocation per node at load time, where a
  packed array would be one; the benchmark's first frame shows what that costs (Q-2).
- Negative / trade-offs: the store's lists are sparse after removals, and every reader has to
  skip a hole; a reader that forgets it reads a removed node as present.
- Follow-ups: bringing an existing node to the front, such as on selection, which a new rank would
  give; batching many additions into one call, should a host application add thousands at once.

## Enforcement

Each test below cites this ADR with `Verifies: ARCH-engine-edits-nested-graph`.

- **Edits against a scan:** a property test of `crates/engine/src/graph/tests.rs` applies random
  sequences of additions, removals, and moves of nodes and edges to a graph. After each step it
  asserts the following:
  - a query and a hit test find exactly what a brute-force scan of the items in use finds;
  - no free slot is ever returned;
  - the lists of edges at each node hold exactly the edges in use that end there.

  It also `Verifies: G-4`.
- **No rebuild per edit:** a test of `crates/engine/src/graph/tests.rs` counts how often the
  engine builds the index.
  - It asserts that adding and removing a node and an edge within the extent at 50,000 nodes
    builds it no time. Replacing an edit by a rebuild turns it red.
  - A second test grows a graph of 100 nodes to 1,000 by additions inside its extent. It asserts
    that the engine builds the index again at each doubling and no more often.
- **Reuse:** a test asserts that the next addition of a kind takes the slot of that kind freed
  last. It asserts that an addition takes a slot past the highest only when no slot is free.
- **Draw order:** a test of `crates/engine/src/graph/tests.rs` adds a node into a freed slot below
  others, overlapping them.
  - It asserts that a query returns the node last and the hit test finds it.
  - A browser test asserts that inspection draws it above the nodes it overlaps.
  - Taking the highest slot instead turns both red.
  - A second test adds a container last, over nodes and over an edge. It asserts that a query
    returns it among the containers and below every other node. It asserts that the hit test finds
    the nodes inside it first.
- **Containment:** a property test of `crates/engine/src/graph/tests.rs` builds random trees of
  containers. It moves containers and moves nodes into and out of them. After each step it asserts
  the following:
  - every node's world position is the sum along its chain;
  - a query and a hit test find what a scan of the world positions finds;
  - the engine refuses a move into a node the moved node contains.
- **Removal and refusals of containers:** a test asserts the following:
  - removing a container removes everything it contains and every edge at it;
  - a container's box does not grow when a node it holds moves past its outline;
  - the engine refuses a load or an edit that puts a node in a node that is no container.
- **Border nodes in the order:** a test of `crates/engine/src/graph/borders.rs` adds a node above
  an action with pins and moves the action into a container. It asserts that a query returns each
  pin directly after the action, and that the hit test finds a pin before the action.
- **Free slots refused:** a test of `crates/engine-wasm/src/lib.rs` names a freed slot in each
  export that takes slots. It asserts the refusal of a slot beyond the graph.
