// The edge mesh's marks for upload, each of which PixiJS 8.24 uploads when the mesh makes it
// (REN-moving-layer-follows-pinned-pixijs).
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import type { Buffer } from "pixi.js";
import { hiddenRanges, holds, MeshBuffers, meshGeometry } from "./edges";

/** A mesh of two edges, in slots 4 and 7, of six indices each. */
const mesh = {
  positions: new Float32Array(16),
  distances: new Float32Array(8),
  colors: new Uint32Array(8),
  dashes: new Float32Array(16),
  indices: new Uint32Array([0, 1, 2, 2, 1, 3, 4, 5, 6, 6, 5, 7]),
};
const [edges, starts] = [new Uint32Array([4, 7]), new Uint32Array([0, 6])];

/** The marks for upload `buffer` takes from now on, `[offset, size]` each in elements of
 *  `bytes` bytes: what a renderer uploads at each mark, read from the public calls that make it. */
function marksOf(buffer: Buffer, bytes = 4): [number, number][] {
  const marks: [number, number][] = [];
  const { setDataWithSize, update } = buffer;
  buffer.setDataWithSize = (data, size, sync) => {
    marks.push([0, size]);
    setDataWithSize.call(buffer, data, size, sync);
  };
  buffer.update = (size, offset) => {
    marks.push([(offset ?? 0) / bytes, (size ?? 0) / bytes]);
    update.call(buffer, size, offset);
  };
  return marks;
}

/** The buffers of a mesh's arrays, and the marks each takes from now on. */
function watched() {
  const geometry = meshGeometry();
  const buffers = new MeshBuffers(geometry);
  const indices = marksOf(geometry.indexBuffer);
  const positions = marksOf(geometry.getAttribute("aPosition").buffer);
  const hide = (slot: number) => buffers.hide(hiddenRanges(edges, starts, 12, new Set([slot])));
  return { buffers, indices, positions, hide };
}

test("a hide after a set marks the span it hides alone, not what the set marked", () => {
  // Verifies: REN-moving-layer-follows-pinned-pixijs
  const { buffers, indices, positions, hide } = watched();
  buffers.set(mesh);
  expect(indices).toEqual([[0, 12]]);
  expect(positions).toEqual([[0, 16]]);
  hide(7);
  hide(4);
  expect(indices).toEqual([
    [0, 12],
    [6, 6],
    [0, 6],
  ]);
  expect(positions).toHaveLength(1);
});

test("a set marks its indices and the last set's past them, once each", () => {
  // Verifies: REN-moving-layer-follows-pinned-pixijs
  const { buffers, indices } = watched();
  buffers.set(mesh);
  // A mesh of none, then a mesh of one edge: the first zeroes the two edges' indices and marks
  // them, so the second marks its own alone, with nothing carried to a draw.
  buffers.set({ ...mesh, indices: new Uint32Array(0) });
  buffers.set({ ...mesh, indices: mesh.indices.subarray(0, 6) });
  buffers.set({ ...mesh, indices: mesh.indices.subarray(0, 6) });
  expect(indices).toEqual([
    [0, 12],
    [0, 12],
    [0, 6],
    [0, 6],
  ]);
});

test("a set of nothing after nothing marks nothing, since a mark of no size uploads the whole array", () => {
  // Verifies: REN-moving-layer-follows-pinned-pixijs
  const { buffers, indices, positions } = watched();
  const none = { ...mesh, positions: new Float32Array(0), distances: new Float32Array(0) };
  buffers.set({ ...none, indices: new Uint32Array(0) });
  expect({ indices, positions }).toEqual({ indices: [], positions: [] });
  buffers.set(mesh);
  buffers.set({ ...none, indices: new Uint32Array(0) });
  // The second empty set marks the indices it zeroes, and no vertex.
  expect(indices).toEqual([
    [0, 12],
    [0, 12],
  ]);
  expect(positions).toEqual([[0, 16]]);
});

test("the edge mesh and the testing entry read no member of PixiJS's that is internal to it", () => {
  // Verifies: REN-moving-layer-follows-pinned-pixijs
  // A member whose name starts with `_` is PixiJS's own; reading one broke the testing entry
  // twice when PixiJS moved its uploads.
  for (const file of ["./edges.ts", "../testing.ts"]) {
    const source = readFileSync(new URL(file, import.meta.url), "utf8");
    expect({ file, internal: source.match(/(\.|\[\s*["'`])_[A-Za-z]\w*/g) }).toEqual({
      file,
      internal: null,
    });
  }
});

test("a mesh's ascending edge slots hold a slot by halving, at either end and in between", () => {
  // Verifies: REN-moving-layer-follows-pinned-pixijs
  const slots = Uint32Array.from([2, 5, 9, 40]);
  expect([0, 2, 3, 5, 9, 39, 40, 41].map((slot) => holds(slots, slot))).toEqual([
    false,
    true,
    false,
    true,
    true,
    false,
    true,
    false,
  ]);
  expect(holds(new Uint32Array(0), 0)).toBe(false);
});
