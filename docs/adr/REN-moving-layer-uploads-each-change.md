# REN-moving-layer-uploads-each-change: A drag, or an edit at the far level, redraws what it changed in a moving layer, a dragged container with what it contains, the scene keeps its query, and the edge mesh uploads each change as Comb hands it over

- **Status:** 🟡 proposed
- **Date:** 2026-11-29
- **Deciders:** Markus Brigl
- **Applies to:** the scene's culling and binding in `packages/comb/src/render/`, the edge meshes of `crates/engine` and `crates/engine-wasm` and their export in `packages/comb/src/bridge/`, the store's signals of a move and of an added node in `packages/comb/src/store/`, the node drag of `packages/comb/src/interaction/`, and what `work()` and `gpuEdgeIndices` of `packages/comb/src/testing.ts` count and read of the edge mesh
- **Supersedes:** [REN-moving-layer-moves-content](REN-moving-layer-moves-content.md)

## Context

[REN-moving-layer-moves-content](REN-moving-layer-moves-content.md) keeps the scene's query while a
drag moves nodes, and at the far level while edits add or remove a few slots, so that Q-1 holds at
50,000 nodes and 50,000 edges and G-2 and G-14 hold in each frame. Its context, its measurements,
and its alternatives stand, and this ADR restates its decision. What changes is the model of how
PixiJS uploads the edge mesh, on which the mesh's marks and the count of `comb/testing` rest.

That ADR read PixiJS 8.22.0 (2026-11-01). There `GlBufferSystem.updateBuffer` ran only when a
geometry was bound for a draw, and uploaded each buffer by the range of its last `update`. A range
marked earlier and not covered by the last one never reached the GPU. So `MeshBuffers` of
`packages/comb/src/render/edges.ts` keeps `wholeMarked`: a `set` marks the indices every `set` since
the last draw marked, and a `hide` after a `set` marks that whole range again instead of its span.
`docs/ARCHITECTURE.md` says the same ("WebGL uploads by the range marked last").

Comb pins `pixi.js` 8.23.0 since 1615006d. Its sources, read 2026-11-29 under
`node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/rendering/renderers/`, upload otherwise:

- `gl/buffer/GlBufferSystem.mjs`, `createGLBuffer`: when PixiJS first makes the GPU buffer of a
  `Buffer`, it subscribes `updateBuffer` to the buffer's `update` event, or `_updateIndexBuffer`
  for an index buffer.
- `shared/buffer/Buffer.mjs`: `update(size, offset)` and `setDataWithSize(data, size, true)` on the
  same array set the range and emit `update`. Data of another length emits `change` instead, and
  uploads nothing at once. `update()` with no size now uploads the whole data; 8.22.0 kept the last
  size.
- `GlBufferSystem._upload`: each `update` uploads that update's range at once, by `bufferSubData`.
  Where the GPU buffer's storage is smaller than the data, it allocates and uploads the whole data
  by `bufferData`.
- `_updateIndexBuffer` uploads through `COPY_WRITE_BUFFER` on WebGL2. It uploads nothing before
  the index buffer's first upload (`GlBuffer.byteLength` is -1 until then).
- `gl/geometry/GlGeometrySystem.mjs`, `bind`: the draw still calls `updateBuffer` for every
  buffer of the geometry, the index buffer among them (`Geometry.addIndex`). It uploads only a
  buffer whose last update no upload took, which is the first draw, by `bufferData` of the whole
  data.

So with 8.23.0 each mark uploads when Comb makes it, whether or not the mesh draws, once the GPU
buffer exists. A mark no longer overwrites an earlier one. `wholeMarked` now uploads the whole
range a second time on a `hide` after a `set`, which costs bytes and pins nothing.

The count of the mesh's uploads, `meshBytesUploaded` of `work()`, follows the old model too.
`MeshBuffers.uploaded` adds the last mark of each buffer at each draw of a visible mesh. It misses a
hidden mesh's uploads and every mark but the last, and it counts the used part where PixiJS
allocates and uploads the whole array. Two earlier counts broke on PixiJS's internals: the wrap of
`updateBuffer` and then of `_upload` (12ffb82f), which ticket 03 of revision-2026-11-18 replaced by
Comb's own count. `gpuEdgeIndices` of `packages/comb/src/testing.ts` reads
`indexBuffer._gpuData[renderer.uid]`, internal to PixiJS, and broke once already (dc803c3b). The
review of that ticket, on 2026-11-25, found both.

`work()` counts every other GPU number at the WebGL context, so that it holds whatever PixiJS does.
The WebGL calls are public. A typed array the mesh hands PixiJS is Comb's own, and `Buffer.data`
is public. [REN-webgl2-or-canvas-fallback](REN-webgl2-or-canvas-fallback.md) draws the mesh on
WebGL2 alone, where `getBufferSubData` reads a GPU buffer back.

On WebGL2, PixiJS 8.23.0 uploads the index buffer through `ELEMENT_ARRAY_BUFFER` at the mesh's
first draw alone, when `bind` uploads it with its vertex array bound. Every later update goes
through `COPY_WRITE_BUFFER`. The GPU buffer stays the same `WebGLBuffer` until PixiJS unloads it,
a reallocation by `change` included, since the `Buffer` keeps its `GlBuffer`.

The human decided the two open choices of ticket 05 of backlog-2026-11-29 on 2026-11-29:

- `meshBytesUploaded` is counted at the wrapped WebGL context for the edge mesh's buffers, as
  `work()` counts `bytesUploaded`. Comb's own count by an upload model goes.
- `gpuEdgeIndices` finds the mesh's GPU index buffer as the buffer bound to
  `ELEMENT_ARRAY_BUFFER` when the wrapped WebGL context of `work()` sees the mesh's index data
  uploaded, with no read of `_gpuData`.

Later that day the human added a third decision, once the proposal showed that PixiJS 8.23.0
passes the indices through `ELEMENT_ARRAY_BUFFER` at the first draw alone:

- The wrap also takes the buffer bound to `COPY_WRITE_BUFFER` when the mesh's index data is
  uploaded through it, so that `work()` may be called at any time.

## Decision

We will have the scene keep its query while a drag moves nodes, and at the far level while edits
add or remove a few slots, drawing in a moving layer what they move or add, and hiding in what the
query drew what they move or remove. The edge mesh marks each change once, when it makes it, as
PixiJS 8.23.0 uploads it. The scene queries anew at the release, past those few slots, or as
[REN-virtualized-nested-scene](REN-virtualized-nested-scene.md) says.

1. **A drag's signal:** at its first move, interaction writes the slots it drags into the store's
   `dragged`, and clears them at the release.
   - A dragged container's slots come with the slots of everything it contains at every depth.
   - Every dragged node's slots come with the slots of its border nodes
     ([ARCH-border-nodes-ride-sides](ARCH-border-nodes-ride-sides.md)).
   - A resize (G-15) and the drag of a line between regions (G-16) are drags of the nodes whose
     boxes they change: the resized or divided node, its regions, and what they hold. They signal
     as a drag does.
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
   slots, an edit at the near or the middle level, a load, an edit that clears the selection, and
   a removal that ends a drag.
4. **What is hidden:** in what the query drew, the dragged nodes' edges and the removed edges, by
   their ranges of the edge mesh, and at the far level the dragged and the removed nodes'
   particles.
   - Hiding particles uploads every particle once each time that set grows.
   - A query made anew during a drag hides the dragged nodes' edges and particles in what it
     draws as well, and the moving layer stays.
5. **The dragged nodes' edges:** every edge at a dragged node, and every edge that ends on one of
   those ([API-edges-dock-nodes-or-edges](API-edges-dock-nodes-or-edges.md)). Wherever this ADR
   names the dragged nodes' edges, it means these.
6. **The moving layer, each render while the query is kept:** the engine meshes every one of the
   dragged nodes' edges and every added edge, each once.
   - It meshes them as the query meshes an edge: in its rectangle, at its level, relative to its
     origin, within the mesh budget, in slot order.
   - The scene makes the mesh anew when the drag moves or the arrays change, and keeps it
     otherwise.
   - At the far level the moving layer draws the dragged nodes' particles, and above them the
     added ones, in slot order. The added ones hold the newest ranks, but where an edit reused a
     slot freed since the query.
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
      source data is a view on the mesh's index array, and whose target is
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

**Out of scope:** a label drag, which moves a label and increments `positionsVersion`; the hit
test, which reads the engine's positions and so finds a node where it is drawn; the zoom at the far
level (ticket 18 of revision-2026-10-18); the WebGPU renderer, which Comb does not draw with; the
uploads of particles and node views, which `bytesUploaded` counts already.

## Alternatives considered

Every alternative of [REN-moving-layer-moves-content](REN-moving-layer-moves-content.md) stands,
and for the reasons it gives: the dragged container alone in `dragged`, a query anew on each move
of a container, the engine patching the kept mesh, edits coalesced in a window, every level, the
store's last change as the signal, dynamic particle colours, a drag's ranges updated in place with
room to spare, the moving layer kept past the release, the engine reporting the moves, querying
less often during a drag, an overlay without hiding, and the dragged slots named at the press.
For the upload model and the testing entry:

- **REN-moving-layer-moves-content kept as it stands** — nothing to change, but a `hide` after a
  `set` uploads the whole index range twice, and `meshBytesUploaded` counts a model PixiJS no longer
  follows. A test that holds it passes or fails on what PixiJS happens to batch.
- **Comb's own count, by the new model** — `MeshBuffers` adds each mark's bytes when it makes it;
  no WebGL wrap, and it works before `work()` is first called. But it counts the used part where
  PixiJS allocates and uploads the whole array, on the first draw and after a reallocation, and it
  counts a mark PixiJS skips before the GPU buffer exists. It follows the next change of PixiJS's
  model no better than this one did.
- **The count at the context by GPU buffer** — the wrap records which GPU buffers the mesh's
  arrays went into and counts every upload into them. Exact too, but it needs each buffer's first
  upload seen before it counts, and the source data names the mesh at every call anyway.
- **The binding of `ELEMENT_ARRAY_BUFFER` alone** — the human's first choice. With PixiJS 8.23.0
  on WebGL2 the mesh's indices pass that target at the mesh's first draw alone, so the wrap had to
  begin before the first frame, and the example had to call `work()` then.
- **A wrap of a PixiJS method** — `updateBuffer` or `_upload`, as before 12ffb82f and after it;
  each broke when PixiJS moved its uploads, and `_upload` is internal.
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
- **`_gpuData` kept for the read-back** — it works with 8.23.0, but it is internal and broke once
  already (dc803c3b).

## Sources / Prior art

- [REN-moving-layer-moves-content](REN-moving-layer-moves-content.md), which this ADR restates
  with the upload model of PixiJS 8.23.0, and its sources.
- PixiJS 8.23.0, read 2026-11-29 under `node_modules/.bun/pixi.js@8.23.0/node_modules/pixi.js/lib/`:
  `rendering/renderers/gl/buffer/GlBufferSystem.mjs` (`createGLBuffer`, `updateBuffer`, `_upload`,
  `_updateIndexBuffer`), `rendering/renderers/gl/buffer/GlBuffer.mjs`,
  `rendering/renderers/shared/buffer/Buffer.mjs` (`update`, `setDataWithSize`),
  `rendering/renderers/shared/geometry/Geometry.mjs` (`addIndex`), and
  `rendering/renderers/gl/geometry/GlGeometrySystem.mjs` (`bind`, `updateBuffers`,
  `activateVao`).
- The same files of PixiJS 8.22.0 under `node_modules/.bun/pixi.js@8.22.0/`, compared by `diff`:
  8.22.0 subscribes no listener to `update` and uploads at the bind alone.
- The WebGL 2.0 specification (Khronos), `bufferData`, `bufferSubData`, `getBufferSubData`,
  `getBufferParameter`, and the binding targets `COPY_READ_BUFFER` and `COPY_WRITE_BUFFER`, as
  `work()` and `gpuEdgeIndices` use them today.
- Commits 1615006d (PixiJS 8.23.0), 12ffb82f (the count wrapped `_upload`), and dc803c3b
  (`gpuEdgeIndices` read `_gpuData`), and the review of ticket 03 of revision-2026-11-18 of
  2026-11-25.

## Consequences

- Positive: everything [REN-moving-layer-moves-content](REN-moving-layer-moves-content.md) gains
  stays: a drag frame, and an edit frame at the far level, upload and compute in the size of what
  they changed (Q-1).
- Positive: a `hide` after a `set` within one frame uploads its span alone, not the whole index
  range again, and the mesh keeps no state across draws.
- Positive: `meshBytesUploaded` holds whatever PixiJS uploads from the mesh, as `bytesUploaded`
  does, and neither entry reads PixiJS's internals. A change of PixiJS's upload model shows as a
  failed count or a failed read-back, not as a count that follows the old model.
- Negative / trade-offs: the marks follow PixiJS 8.23.0's model. A PixiJS that uploads at the draw
  again needs the marks of the old model back; the read-back test of a `set` and a `hide` before
  one draw fails then.
- Negative / trade-offs: `gpuEdgeIndices` and `meshBytesUploaded` see only what the context
  uploaded after the wrap began. A read of `gpuEdgeIndices` before the mesh's indices uploaded
  once since then returns no index.
- Negative / trade-offs: every negative of
  [REN-moving-layer-moves-content](REN-moving-layer-moves-content.md) stays: the particle upload of
  a removed node, the edge ranges and the move counter, the growth of the moving layer up to 256
  slots, and the comparison of about 100,000 slots.
- Follow-ups: the change that accepts this ADR moves the citations and the `Verifies:` markers of
  REN-moving-layer-moves-content to it; until then only the text that states clauses 9 to 11
  cites this ADR. `docs/ARCHITECTURE.md` drops "WebGL uploads by the range marked last" with the
  implementation. Further: whether
  the near and the middle level take the edits' path once they need it; whether a label drag takes
  the drag's path.

## Enforcement

Browser tests of the example, citing `Verifies: REN-moving-layer-uploads-each-change`:

- a drag of a node with one edge at 15 and at 50,010 nodes uploads per frame bytes that do not grow
  with the graph, beyond its first frame, every edge at the node follows it in each frame (G-2),
  and the release queries once;
- at the fitted view at 15 and at 50,010 nodes, an edit a frame that adds a node, adds an edge to
  it, removes an edge the query drew, and removes the added node queries in no frame and uploads
  per frame bytes that do not grow with the graph; each added node and edge is drawn and each
  removed one is not, as `isDrawn` and `inspect()` report; 257 slots changed at once query anew,
  and so does a removal of a dragged node;
- a drag of a container that holds nodes and an edge between them moves every node and edge it
  holds in each frame, at each level of detail, and keeps the container's particle below the edges;
- a drag of an action with pins moves the pins and the edges at them in each frame, and a resize
  of the node the partitions divide and the drag of a line between two partitions query in no
  frame before the release;
- a render that queries during a drag and then hides leaves the GPU's indices equal to those Comb
  handed the mesh (`gpuEdgeIndices` equals `edgeIndices`); where no array of the mesh grew, its
  `meshBytesUploaded` is the new mesh's used bytes, its indices past them up to the last `set`'s,
  and the hidden span, no more;
- a query of no edge between a query of many edges and one of fewer leaves no index of the first
  on the GPU (`examples/metric-tree/e2e/hidden-mesh.spec.ts`).

`examples/metric-tree/e2e/remove.spec.ts` keeps deciding that `isDrawn` answers as `inspect()` does
at the far level before and after a removal. A Rust test of the engine asserts that the mesh of
given node and edge slots holds the edges at those nodes and those edges, each once, and no other.
A unit test of `packages/comb/src/render/edges.test.ts` asserts that a `hide` after a `set` marks
its span alone. A unit test reads the source of `packages/comb/src/render/edges.ts` and
`packages/comb/src/testing.ts` and finds no member of a PixiJS object whose name starts with `_`.
