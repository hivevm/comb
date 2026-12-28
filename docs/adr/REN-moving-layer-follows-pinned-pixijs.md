# REN-moving-layer-follows-pinned-pixijs: A drag, or an edit at the far level, redraws what it changed in a moving layer

- **Status:** 🟢 accepted
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the scene's culling and binding in `packages/comb/src/render/`, the edge meshes of `crates/engine` and `crates/engine-wasm` and their export in `packages/comb/src/bridge/`, the store's signals of a move and of an added node in `packages/comb/src/store/`, the node drag of `packages/comb/src/interaction/`, and what `work()` and `gpuEdgeIndices` of `packages/comb/src/testing.ts` count and read of the edge mesh
- **Supersedes:** [REN-moving-layer-uploads-each-change](REN-moving-layer-uploads-each-change.md)

## Context

Q-1 asks dragging a node, and adding or removing a node or an edge, at 50,000 nodes and 50,000 edges
to draw a frame each refresh of a 60 Hz display. G-2 asks every edge at the dragged node to follow
it in the same frame, and G-14 moves a container with everything it contains. A drag writes the
node's position into the engine's buffer once per pointer move
([ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md)), and
[ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md) moves a container's content in
the same call. The scene binds its views, its particles, and one edge mesh to what a query of the
engine found, and draws containers in a layer of their own below the edges
([REN-virtualized-nested-scene](REN-virtualized-nested-scene.md)).

A query of the far view is far more than a frame can hold. A drag that queries anew each frame, at
the fitted view at 50,010 nodes, the far level, uploaded 15.5 MB a frame: the edge mesh's 9.2 MB and
about 6.3 MB of particles. It spent about 25 ms of WebAssembly on the query and the mesh, though one
node and one edge moved. A pan within the margin, which moves the world alone, uploads 0.26 MB. An
edit gesture that queries anew reached a p95 of 116.7 ms on the reference machine, about seven
frames, and each of its frames uploaded 15.9 MB, 9.4 MB of it the edge mesh, for one node or edge
added or removed. At the near and the middle level the edit held a frame.

A re-meshed edge rarely keeps its vertex count: its length, its splits at the query's rectangle,
and its chords change as its node moves. So a range of the one mesh cannot take it in place without
room to spare.

Apart from what this decision keeps, the scene keeps a query only while the store's `nodes` and
`edges` stay the arrays it drew and `positionsVersion` the counter it drew (`covers` of
`packages/comb/src/render/scene.ts`). Every edit replaces an array. The store replaces the object in
a slot on an edit that adds or removes, on a change of a node's content or an edge's style or label,
and when the engine reuses a free slot
([ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md)). PixiJS's `ParticleContainer`
uploads every particle when a property marked static changes, and
`packages/comb/src/render/particles.ts` marks every property static so that a pan uploads none.

`packages/comb/package.json` pins `pixi.js`, 8.24.0 since Dependabot raised it from 8.23.0. On WebGL
both upload a buffer as follows:

- When PixiJS first makes the GPU buffer of a `Buffer`, it subscribes to the buffer's `update`
  event. Each `update(size, offset)`, and each `setDataWithSize` on the same array, uploads that
  range at once by `bufferSubData`, whether or not the mesh draws. Data of another length emits
  `change` and uploads at the next draw, by `bufferData` of the whole data.
- The draw uploads only a buffer whose last update no upload took, which is the first draw.
- On WebGL2 the index buffer passes `ELEMENT_ARRAY_BUFFER` at the mesh's first draw alone, with its
  vertex array bound. Every later update goes through `COPY_WRITE_BUFFER`. The GPU buffer stays the
  same `WebGLBuffer` until PixiJS unloads it, a reallocation included.

So each mark of the edge mesh uploads when Comb makes it, and a mark does not overwrite an earlier
one.

The ADR this one replaces named PixiJS 8.23.0 in its Decision. The raise to 8.24.0 changed no line
of that upload in the files *Sources* names: it only added to them, as *Sources* lists. The browser
tests that read the mesh back passed under it. A Decision that names a version asks for a successor
at each raise of PixiJS, though the model holds; one that names the pinned PixiJS asks for one only
where the model changes, which those tests tell.

`work()` of `comb/testing` counts every GPU number at the WebGL context, so that it holds whatever
PixiJS does. The WebGL calls are public, a typed array the mesh hands PixiJS is Comb's own, and
`Buffer.data` is public. [REN-webgl2-or-canvas-fallback](REN-webgl2-or-canvas-fallback.md) draws the
mesh on WebGL2 alone, where `getBufferSubData` reads a GPU buffer back. A count or a read-back that
rests on PixiJS's internal methods or members broke each time PixiJS moved its uploads.

## Decision

We will have the scene keep its query while a drag moves nodes. At the far level, it keeps it too
while edits add or remove a few slots. The moving layer draws what they move or add, and the scene
hides in what the query drew what they move or remove. The edge mesh marks each change once, when it
makes it, as the PixiJS that `packages/comb/package.json` pins uploads it. The scene queries anew at
the release, past those few slots, or as
[REN-virtualized-nested-scene](REN-virtualized-nested-scene.md) says.

1. **A drag's signal:** at its first move, interaction writes the slots it drags into the store's
   `dragged`, and clears them at the release.
   - A dragged container's slots come with the slots of everything it contains at every depth.
   - Every dragged node's slots come with the slots of its border nodes
     ([ARCH-border-nodes-and-companions](ARCH-border-nodes-and-companions.md)).
   - A resize (G-15) and the drag of a line between regions (G-16) are drags of the nodes whose
     boxes they change. These are the resized or divided node, its regions, and what they hold.
     They signal as a drag does.
   - Each pointer move increments `movesVersion`, which a kept query survives. The release
     increments `positionsVersion` ([ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md)).
2. **An edit, as the scene sees it:** the slots in which the store's `nodes` and `edges` differ
   from the arrays of the query it keeps.
   - The scene compares them slot by slot when either array is a new one since the last render.
     Several edits within a frame count as the slots they changed.
   - A slot empty in the kept query and filled now is added. One filled then and empty now is
     removed.
   - A slot filled in both by another object queries anew: a change of content, style, or label,
     or a slot reused.
   - An added node increments no counter
     ([ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md)).
3. **Which edits keep the query:** at the far level, at most 256 changed slots since the query.
   That bounds what the moving layer draws each frame and the comparison. These query anew: more
   slots, an edit at the near or the middle level, and a load. So do an edit that clears the
   selection and a removal that ends a drag.
4. **What is hidden:** in what the query drew, the dragged nodes' edges and the removed edges, by
   their ranges of the edge mesh. At the far level, the dragged and the removed nodes' particles
   are hidden too.
   - Hiding particles uploads every particle once each time that set grows.
   - A query made anew during a drag hides the dragged nodes' edges and particles in what it
     draws as well, and the moving layer stays.
5. **The dragged nodes' edges:** every edge at a dragged node, and every edge that ends on one of
   those ([API-edges-dock-nodes-or-edges](API-edges-dock-nodes-or-edges.md)). Wherever this ADR
   names the dragged nodes' edges, it means these.
6. **The moving layer, each render while the query is kept:** the engine meshes the dragged nodes'
   edges and the added edges. It meshes each once.
   - It meshes them as the query meshes an edge. That is in its rectangle, at its level, relative
     to its origin, within the mesh budget, and in slot order.
   - The scene makes the mesh anew when the drag moves or the arrays change, and keeps it
     otherwise.
   - At the far level the moving layer draws the dragged nodes' particles, and above them the
     added ones, in slot order. The added ones hold the newest ranks, except where an edit reused
     a slot freed since the query.
   - At the near and the middle level a dragged node's view stays where the kept query bound it.
     It keeps its place in the order of
     [ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md) and moves to the node's
     position. The labels of the dragged nodes' edges move to their points (G-6).
7. **Layers:** the moving edges lie directly above `edges`. The moving particles of containers lie
   directly above the particles of `containers`. The other moving particles lie directly above
   `particles` ([REN-virtualized-nested-scene](REN-virtualized-nested-scene.md)). A dragged
   particle drawn above the nodes it passes is the one departure from the order of ranks, until
   the next query.
8. **Inspection:** `draws`, `isDrawn`, and `inspect()` report the moving layer's nodes and edges as
   drawn and the hidden ones as not, against the store's arrays, not the query's. The moving
   mesh's detail joins the query's.
9. **What an edge mesh marks for upload:** each `set` and each `hide` marks its own change, once.
   No mark waits for a draw, and no mark repeats an earlier one.
   - A `set` must mark the used part of each vertex buffer. It must mark the indices of the new
     mesh and the indices of the last `set` past them, which it sets to 0.
   - A `hide` must mark the one span of the index buffer that covers its ranges, and nothing else,
     whatever a `set` marked before it.
   - The mesh must not track what it marked since a draw.
   - `packages/comb/src/render/edges.ts` must not read a member of a PixiJS object whose name
     starts with `_`.
10. **What `comb/testing` counts of the mesh:** `meshBytesUploaded` of `work()` is the bytes the
    WebGL context's `bufferData` and `bufferSubData` calls upload from an array of the query's edge
    mesh.
    - `work()` must tell those calls by their source data: a view on the array of a buffer of the
      mesh's geometry, read through `Buffer.data` at the call.
    - The count must start where `work()` starts the other GPU numbers: at its first call for the
      canvas.
    - Comb must keep no count of the mesh's uploads of its own.
11. **What `comb/testing` reads back:** `gpuEdgeIndices` reads the GPU buffer into which the
    wrapped context of `work()` last saw the mesh's index data uploaded.
    - The wrapped context must take that buffer at a `bufferData` or `bufferSubData` call whose
      source data is a view on the mesh's index array. The call's target must be
      `ELEMENT_ARRAY_BUFFER` or `COPY_WRITE_BUFFER`.
    - It must read the binding of that target by `getParameter`, at that call:
      `ELEMENT_ARRAY_BUFFER_BINDING` or `COPY_WRITE_BUFFER_BINDING`.
    - `gpuEdgeIndices` must read the buffer's size by `getBufferParameter` and its data by
      `getBufferSubData`, through `COPY_READ_BUFFER`, and restore that binding.
    - `gpuEdgeIndices` must return no index until the context has seen such an upload. Its first
      call for a canvas starts the wrap, as a call of `work()` does.
    - A caller may start the wrap at any time. The first upload of the mesh's indices after
      it, at a draw or at a `set` or a `hide`, names the buffer.
    - `packages/comb/src/testing.ts` must not read a member of a PixiJS object whose name starts
      with `_`.

**Out of scope:**

- a label drag, which moves a label and increments `positionsVersion`;
- the hit test, which reads the engine's positions and so finds a node where it is drawn;
- the zoom at the far level;
- the WebGPU renderer, which Comb does not draw with;
- the uploads of particles and node views, which `bytesUploaded` counts already.

## Latitude

None.

## Alternatives considered

The moving layer:

- **The dragged nodes alone, moving particles above `particles`** — the signal and the layers stay
  simpler, but a dragged container leaves what it contains, and its edges, where the query drew
  them until the release, and its particle crosses above the edges.
- **A query anew on each move of a container** — nothing new to keep, but each frame of the drag
  pays a query, the cost the moving layer exists to avoid (Q-1).
- **The engine patches the kept mesh** — the edges an edit touched re-meshed in place and their
  ranges uploaded; exact, with no second path, but a range with no room for an edge that grew needs
  spare room or a reallocation, the cost the moving layer avoids.
- **Edits coalesced in a window** — several edits share one query; cheap to build, but one edit a
  frame still pays the whole query, about 25 ms and 15.9 MB, once a window, and keeps missing Q-1.
- **Every level** — the moving layer would bind views for added nodes at the near and the middle
  level, a second binding of node content for no frame those levels miss.
- **The store's last change as the signal** — the store names the change it recorded, but several
  edits within a frame leave only the last visible to the render that follows.
- **Dynamic particle colours** — a removed node's particle hidden by its colour alone, but a
  dynamic property uploads every frame, every pan among them.
- **A drag's ranges updated in place, room to spare** — each edge's range of the one mesh keeps
  spare vertices and a frame overwrites it; the mesh grows for every edge, and an edge that
  outgrows its room brings back the full upload it was to avoid.
- **The moving layer kept past the release** — merged into the kept query, no upload at the
  release; but the main mesh then holds what no query computed, its coarsening detail and its
  culling inexact until the next query.
- **The engine reports the moves** — it records the slots `translate` moved since the last query
  and the scene asks each frame; the store stays as it is, but the engine keeps state of the
  shell's rendering.
- **Query less often during a drag** — every few frames, or past a distance; the dragged node lags
  the pointer, which G-2 does not allow.
- **Overlay without hiding** — draw the moved node and edges on top and leave the old ones in the
  kept query; the old edges stay visible where the node was.
- **The dragged slots named at the press** — the hiding and the moving layer begin before the
  pointer moves, but a press within the slop is a click on the node or one of its elements, not a
  drag ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)), and would hide
  and upload for a gesture that moves nothing.

The upload model and the testing entry:

- **Marks by the model of PixiJS 8.22.0** — there a buffer uploaded only when the draw bound its
  geometry, by the range of its last `update`, so a `set` marked every index the `set`s since the
  last draw marked, a `hide` after a `set` marked that whole range again, and `meshBytesUploaded`
  added each buffer's last mark at each draw of a visible mesh. Under 8.23.0 and 8.24.0 that uploads
  the whole index range twice on a `hide` after a `set`, and the count misses a hidden mesh's
  uploads and every mark but the last, and counts the used part where PixiJS uploads the whole
  array. A test that holds it passes or fails on what PixiJS happens to batch.
- **Comb's own count, by the new model** — `MeshBuffers` adds each mark's bytes when it makes it;
  no WebGL wrap, and it works before `work()` is first called. But it counts the used part where
  PixiJS allocates and uploads the whole array, on the first draw and after a reallocation, and it
  counts a mark PixiJS skips before the GPU buffer exists. It follows the next change of PixiJS's
  model no better than the old count did.
- **The count at the context by GPU buffer** — the wrap records which GPU buffers the mesh's
  arrays went into and counts every upload into them. Exact too, but it needs each buffer's first
  upload seen before it counts, and the source data names the mesh at every call anyway.
- **The binding of `ELEMENT_ARRAY_BUFFER` alone** — on WebGL2 the mesh's indices pass that target
  at the mesh's first draw alone, so the wrap would have to begin before the first frame, and the
  example would have to call `work()` then.
- **A wrap of a PixiJS method** — `updateBuffer` or `_upload`; each broke when PixiJS moved its
  uploads, and `_upload` is internal.
- **The GPU buffer from `ELEMENT_ARRAY_BUFFER_BINDING` at the mesh's draw** — the vertex array
  PixiJS binds for the mesh names its index buffer. But the testing entry then has to tell the
  mesh's draw among all draws, by the count or the program, which PixiJS's batching changes.
- **The wrap installed when the canvas is created** — `createComb` would call a hook that
  `comb/testing` registers on import, so that every upload is seen from the first frame.
  Exact from the first frame, but `comb` gains a seam for its testing entry, and a host
  application that imports `comb/testing` pays the wrap on every canvas.
- **`gpuEdgeIndices` forcing an upload** — its first call would update the whole index buffer and
  render, so that the wrap sees it. It works without a prior call, but it changes what it reads and
  hides the stale indices it exists to find.
- **`_gpuData` for the read-back** — it works with 8.23.0, but it is internal and broke once
  already.
- **The version named in the Decision** — what the ADR this one replaces did, PixiJS 8.23.0. Each
  raise of PixiJS then asks for a successor, though the model holds and the browser tests that read
  the mesh back tell whether it does.

## Sources / Prior art

- The measurements and profiles of 2026-11-01, taken with `work()` of `comb/testing` and the CPU
  profile of the page, and `bench/baselines/13th-gen-intel-r-core-tm-i7-13700.json`.
- PixiJS v8's `ParticleContainer` uploads a property marked static whole when it updates;
  `packages/comb/src/render/particles.ts` marks every property static.
- PixiJS 8.23.0, read 2026-11-29 under `node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/`:
  `rendering/renderers/gl/buffer/GlBufferSystem.mjs` (`createGLBuffer`, `updateBuffer`, `_upload`,
  `_updateIndexBuffer`), `rendering/renderers/gl/buffer/GlBuffer.mjs`,
  `rendering/renderers/shared/buffer/Buffer.mjs` (`update`, `setDataWithSize`),
  `rendering/renderers/shared/geometry/Geometry.mjs` (`addIndex`), and
  `rendering/renderers/gl/geometry/GlGeometrySystem.mjs` (`bind`, `updateBuffers`,
  `activateVao`).
- The same files of PixiJS 8.22.0, compared by `diff`: 8.22.0 subscribes no listener to `update`
  and uploads at the bind alone.
- The same files of PixiJS 8.24.0, compared with 8.23.0 by `diff` on 2026-12-27: 8.24.0 adds
  `write`, `copy`, `_ensureStorage`, an index format, and `_indexLength`, and makes
  `autoGarbageCollect` read false for a buffer without `data`. It changes no line of the upload
  above, and the edge mesh's buffers hold their `data`.
- The WebGL 2.0 specification (Khronos), `bufferData`, `bufferSubData`, `getBufferSubData`,
  `getBufferParameter`, and the binding targets `COPY_READ_BUFFER` and `COPY_WRITE_BUFFER`, as
  `work()` and `gpuEdgeIndices` use them.
- Commits 12ffb82f (the count wrapped `_upload`) and dc803c3b (`gpuEdgeIndices` read `_gpuData`),
  each of which broke on PixiJS's internals.

## Consequences

- Positive: a drag frame, and an edit frame at the far level that adds or removes an edge, upload
  and compute in the size of what they changed, which is what Q-1 asks at 50,000 nodes. A drag's
  first frame and its release cost one partial and one full upload.
- Positive: a node drag does not query, so a pan or a zoom that follows it starts from a query the
  drag did not invalidate frame by frame.
- Positive: a dragged container moves with everything it contains, and its particle stays below
  the edges.
- Positive: a `hide` after a `set` within one frame uploads its span alone, and the mesh keeps no
  state across draws.
- Positive: `meshBytesUploaded` holds whatever PixiJS uploads from the mesh, as `bytesUploaded`
  does, and neither entry reads PixiJS's internals. A change of PixiJS's upload model shows as a
  failed count or a failed read-back, not as a count that follows the old model.
- Negative / trade-offs: an edit that removes a node the query drew uploads every particle once, in
  the size of the far view, about 6.3 MB at the fitted view; the benchmark's gesture removes only
  nodes it added, which the moving layer drew.
- Negative / trade-offs: the engine's mesh names each edge's range, so that the scene can hide an
  edge by it, and the store holds a counter of moves and the dragged slots besides the graph
  ([ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md)).
- Negative / trade-offs: the moving layer grows with the edits until the next query, up to 256
  slots, and a second drawing path draws a node and its edges as the kept level does.
- Negative / trade-offs: a comparison of about 100,000 slots each time an array changes while a
  query is kept.
- Negative / trade-offs: the marks follow the model of the PixiJS the package pins, 8.23.0's and
  8.24.0's alike. A PixiJS that uploads at the draw again needs marks of the old model back; the
  read-back test of a `set` and a `hide` before one draw fails then.
- Negative / trade-offs: `gpuEdgeIndices` and `meshBytesUploaded` see only what the context
  uploaded after the wrap began. A read of `gpuEdgeIndices` before the mesh's indices uploaded
  once since then returns no index.
- Follow-ups: whether the near and the middle level take the edits' path once they need it;
  whether a label drag takes the drag's path.

## Enforcement

Browser tests of the example, citing `Verifies: REN-moving-layer-follows-pinned-pixijs`:

- a drag of a node with one edge, at 15 and at 50,010 nodes. Beyond its first frame, it uploads per
  frame bytes that do not grow with the graph. Every edge at the node follows it in each frame
  (G-2), and the release queries once;
- an edit a frame at the fitted view, at 15 and at 50,010 nodes. It adds a node, adds an edge to it,
  removes an edge the query drew, and removes the added node. It queries in no frame and uploads
  per frame bytes that do not grow with the graph. Each added node and edge is drawn and each
  removed one is not, as `isDrawn` and `inspect()` report. 257 slots changed at once query anew,
  and so does a removal of a dragged node;
- a drag of a container that holds nodes and an edge between them. It moves every node and edge it
  holds in each frame, at each level of detail, and keeps the container's particle below the edges;
- a drag of an action with pins moves the pins and the edges at them in each frame. A resize of the
  node the partitions divide and the drag of a line between two partitions query in no frame
  before the release;
- a render that queries during a drag and then hides leaves the GPU's indices equal to those Comb
  handed the mesh (`gpuEdgeIndices` equals `edgeIndices`). Where no array of the mesh grew, its
  `meshBytesUploaded` adds up three parts and no more. These are the new mesh's used bytes, its
  indices past them up to the last `set`'s, and the hidden span;
- a query of no edge between a query of many edges and one of fewer leaves no index of the first
  on the GPU (`examples/metric-tree/e2e/hidden-mesh.spec.ts`).

`examples/metric-tree/e2e/remove.spec.ts` keeps deciding that `isDrawn` answers as `inspect()` does
at the far level before and after a removal. A Rust test of the engine takes the mesh of given
node and edge slots. It asserts that the mesh holds the edges at those nodes and those edges, each
once, and no other.
A unit test of `packages/comb/src/render/edges.test.ts` asserts that a `hide` after a `set` marks
its span alone. A unit test reads the source of `packages/comb/src/render/edges.ts` and
`packages/comb/src/testing.ts` and finds no member of a PixiJS object whose name starts with `_`.
