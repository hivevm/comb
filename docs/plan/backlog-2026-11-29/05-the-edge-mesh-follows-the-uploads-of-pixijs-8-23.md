# Ticket: The edge mesh counts and reads its uploads as PixiJS 8.23 makes them

## What to build

The edge mesh marks, counts, and reads back its uploads by the model of the PixiJS version Comb
pins, 8.23.0, and its testing entry reads nothing internal to PixiJS. Two findings of the review of
ticket 03 of revision-2026-11-18, on 2026-11-25, show where it does not:

- **The upload model.** REN-moving-layer-moves-content rests on WebGL uploading at the draw by the
  range marked last, and `docs/ARCHITECTURE.md` says so too ("WebGL uploads by the range marked
  last"). PixiJS 8.23 no longer works so: once a buffer has its GL buffer, `GlBufferSystem`
  uploads it at every `update` event of the buffer
  (`lib/rendering/renderers/gl/buffer/GlBufferSystem.mjs` of `pixi.js@8.23.0` subscribes
  `updateBuffer` and `_updateIndexBuffer` to `update`). `MeshBuffers` in
  `packages/comb/src/render/edges.ts` still keeps `wholeMarked` for the old model: a `hide` after a
  `set` marks the whole index buffer again. The count of the mesh's uploads in `comb/testing`
  (`meshBytesUploaded` of `work()`, from `MeshBuffers.uploaded`) follows that model, so it may count
  what PixiJS no longer uploads, or miss what it does.
- **The read-back.** `gpuEdgeIndices` in `packages/comb/src/testing.ts` reads
  `indexBuffer._gpuData[renderer.uid]`, internal to PixiJS. A change of PixiJS's internals broke it
  once already, at dc803c3b, as `_upload` broke the count of the mesh's uploads at 12ffb82f, which
  ticket 03 of revision-2026-11-18 replaced by a count of Comb's own.

The session that works this ticket proposes an ADR that supersedes REN-moving-layer-moves-content,
with the `propose-adr` skill, before it implements: it states the upload model of PixiJS 8.23.0
with its source, what the mesh marks and when, and what `comb/testing` counts. The human accepts
it. The open choices it decides with the human:

- whether `meshBytesUploaded` stays a count of Comb's own, by the new model, or is counted at the
  WebGL context for the mesh's buffers, as `work()` counts `bytesUploaded`; the human chose the
  count at the context on 2026-11-29;
- how `gpuEdgeIndices` finds the mesh's GPU buffer without `_gpuData`: for instance from the
  buffer bound to `ELEMENT_ARRAY_BUFFER` when the wrapped WebGL context of `work()` sees the mesh's
  index data uploaded; the human chose that one on 2026-11-29, and the buffer bound to
  `COPY_WRITE_BUFFER` at such an upload as well.

## Acceptance criteria

- [ ] Given `work()` of `comb/testing`, when a browser test reads `meshBytesUploaded`, then it
      is the bytes the WebGL context's `bufferData` and `bufferSubData` calls uploaded from an
      array of the query's edge mesh, told by the call's source data, and `MeshBuffers` keeps no
      count of its own (REN-moving-layer-uploads-each-change, clause 10).
- [ ] Given a render that queries during a drag and then hides, where no array of the mesh grew,
      when the frame draws, then its `meshBytesUploaded` is the new mesh's used bytes, its indices
      past them up to the last `set`'s, and the hidden span, no more: a `hide` after a `set`
      uploads its span alone, and `MeshBuffers` keeps no `wholeMarked`.
- [ ] Given a `set` and then a `hide` of the edge mesh before one draw, when the frame draws, then
      the GPU buffer of indices holds the indices Comb handed it (`gpuEdgeIndices` equals
      `edgeIndices`).
- [ ] Given `packages/comb/src/testing.ts` and `packages/comb/src/render/edges.ts`, when a test
      reads their source, then neither reads a member of a PixiJS object whose name starts with
      `_`.
- [ ] Given a drag of a node with one edge at 15 and at 50,010 nodes, when the browser test of
      the ADR's *Enforcement* runs under the new model, then the bytes uploaded per frame do not
      grow with the graph beyond the first frame, and the hand-off records them at both sizes.
- [ ] Given `examples/metric-tree/e2e/hidden-mesh.spec.ts` and
      `examples/metric-tree/e2e/drag.spec.ts`, which read `gpuEdgeIndices`, when they run, then
      they pass.
- [ ] Given a wrap of the context begun at any time, when the mesh's index data next uploads
      through `ELEMENT_ARRAY_BUFFER` or `COPY_WRITE_BUFFER`, then `gpuEdgeIndices` reads the
      buffer bound to that target at the upload, and returns no index before
      (REN-moving-layer-uploads-each-change, clause 11).
- [ ] Given the tests that cite `Verifies: REN-moving-layer-moves-content`, when the change lands,
      then they cite REN-moving-layer-uploads-each-change, and `docs/ARCHITECTURE.md` no longer
      says that WebGL uploads by the range marked last.

## Read first

- Touches: `packages/comb/src/render/edges.ts`, `packages/comb/src/render/edges.test.ts`,
  `packages/comb/src/testing.ts`, `examples/metric-tree/src/main.ts`,
  `examples/metric-tree/e2e/hidden-mesh.spec.ts`, `examples/metric-tree/e2e/drag.spec.ts`,
  `docs/adr/REN-moving-layer-moves-content.md`, `docs/ARCHITECTURE.md`
- REN-moving-layer-uploads-each-change, proposed 2026-11-29, which decides this ticket once the
  human accepts it; REN-moving-layer-moves-content, which it supersedes, for what it restates;
  REN-webgl2-or-canvas-fallback for the WebGL-only parts of `comb/testing`.
- The `propose-adr` skill.
- `docs/CONVENTIONS.md`: *Work that should not happen is pinned by a count, never by a time*.
- `GlBufferSystem` of `pixi.js@8.23.0` under `node_modules/.bun/`.

## Blocked by

- None (can start immediately)

## Mode

with the human: the session proposes an ADR that supersedes the accepted
REN-moving-layer-moves-content, which the human accepts before the implementation it decides, and
what `comb/testing` counts is the human's call.
