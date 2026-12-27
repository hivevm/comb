import { describe, expect, test } from "bun:test";
import type { Comb } from "./api";
import { scenes } from "./api/scenes";
import type { Scene } from "./render/scene";
import { EdgesContainer, meshGeometry } from "./render/edges";
import { gpuEdgeIndices, UncountedRendererError, work } from "./testing";

/** What the testing entry reads behind a Comb whose canvas is `scene`, a press hitting nothing. */
const inspected = (scene: Scene) => ({
  scene,
  hitAt: () => ({ kind: "none" }) as const,
  nodeId: () => undefined,
  indexBuilds: () => 0,
});

describe("work", () => {
  test("refuses, naming the renderer, where the canvas draws without WebGL", () => {
    // A canvas that draws with Canvas 2D has no WebGL context to count the calls of.
    const comb = {} as Comb;
    const scene = { app: { renderer: { name: "canvas" } } } as unknown as Scene;
    scenes.set(comb, inspected(scene));
    expect(() => work(comb)).toThrow(UncountedRendererError);
    expect(() => work(comb)).toThrow(/canvas/);
  });
});

/** A WebGL2 context of the calls `work` and `gpuEdgeIndices` make: it binds buffers per target,
 *  answers their bindings, and keeps each buffer's bytes. */
function fakeGl() {
  const ELEMENT_ARRAY_BUFFER = 1;
  const COPY_WRITE_BUFFER = 2;
  const COPY_READ_BUFFER = 3;
  const ARRAY_BUFFER = 4;
  const bindingOf = { 11: ELEMENT_ARRAY_BUFFER, 12: COPY_WRITE_BUFFER, 13: COPY_READ_BUFFER };
  const bound = new Map<number, object | null>();
  const data = new Map<object, Uint8Array>();
  const bytes = (source: ArrayBufferView) =>
    new Uint8Array(source.buffer, source.byteOffset, source.byteLength);
  return {
    ELEMENT_ARRAY_BUFFER,
    COPY_WRITE_BUFFER,
    COPY_READ_BUFFER,
    ARRAY_BUFFER,
    ELEMENT_ARRAY_BUFFER_BINDING: 11,
    COPY_WRITE_BUFFER_BINDING: 12,
    COPY_READ_BUFFER_BINDING: 13,
    BUFFER_SIZE: 20,
    createBuffer: () => ({}),
    bindBuffer: (target: number, buffer: object | null) => bound.set(target, buffer),
    getParameter: (name: number) => bound.get(bindingOf[name as keyof typeof bindingOf]) ?? null,
    isBuffer: (buffer: object) => data.has(buffer),
    bufferData: (target: number, source: ArrayBufferView) =>
      data.set(bound.get(target)!, bytes(source).slice()),
    // WebGL2's form: from element `from` of `source`, `length` elements, or to its end where
    // `length` is 0 or missing.
    bufferSubData: (
      target: number,
      offset: number,
      source: Float32Array | Uint32Array,
      from = 0,
      length = 0,
    ) =>
      data
        .get(bound.get(target)!)!
        .set(bytes(source.subarray(from, length > 0 ? from + length : undefined)), offset),
    getBufferParameter: (target: number) => data.get(bound.get(target)!)!.byteLength,
    getBufferSubData: (target: number, _offset: number, into: Uint32Array) =>
      bytes(into).set(data.get(bound.get(target)!)!),
  };
}

describe("the edge mesh's uploads, as the WebGL context sees them", () => {
  /** A canvas of a fake WebGL context and a query's edge mesh, and the mesh's index array. */
  function canvas() {
    const gl = fakeGl();
    // The edges layer by its geometry alone: its shader needs a document, which the test lacks.
    const edges = Object.assign(Object.create(EdgesContainer.prototype) as EdgesContainer, {
      geometry: meshGeometry(),
    });
    edges.geometry.indexBuffer.data = new Uint32Array(8);
    edges.geometry.getAttribute("aPosition").buffer.data = new Float32Array(16);
    const pool = { created: 0 };
    const comb = {} as Comb;
    const scene = {
      app: { renderer: { name: "webgl", gl } },
      edges,
      nodes: pool,
      labels: pool,
      particles: pool,
      containerNodes: pool,
      containerParticles: pool,
    } as unknown as Scene;
    scenes.set(comb, inspected(scene));
    const indices = () => edges.geometry.indexBuffer.data as Uint32Array;
    return { comb, gl, edges, indices };
  }

  test("count the bytes uploaded from the mesh's arrays, and no others", () => {
    // Verifies: REN-moving-layer-follows-pinned-pixijs
    const { comb, gl, edges, indices } = canvas();
    const before = work(comb);
    const [index, vertex, other] = [gl.createBuffer(), gl.createBuffer(), gl.createBuffer()];
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, index);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, indices());
    gl.bindBuffer(gl.ARRAY_BUFFER, vertex);
    const positions = edges.geometry.getAttribute("aPosition").buffer.data as Float32Array;
    gl.bufferData(gl.ARRAY_BUFFER, positions);
    gl.bindBuffer(gl.ARRAY_BUFFER, other);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(10));
    // A range of the indices, as PixiJS uploads a mark on WebGL2: three indices from the second,
    // into bytes 8 to 20 of the GPU buffer.
    indices().set([5, 6, 7, 8], 0);
    gl.bindBuffer(gl.COPY_WRITE_BUFFER, index);
    gl.bufferSubData(gl.COPY_WRITE_BUFFER, 8, indices(), 1, 3);
    const did = work(comb);
    const whole = indices().byteLength + positions.byteLength;
    expect(did.meshBytesUploaded - before.meshBytesUploaded).toBe(whole + 3 * 4);
    expect(did.bytesUploaded - before.bytesUploaded).toBe(whole + 3 * 4 + 40);
    expect(Array.from(gpuEdgeIndices(comb).subarray(0, 5))).toEqual([0, 0, 6, 7, 8]);
  });

  test("read back the buffer the mesh's indices went into, through either target, none before", () => {
    // Verifies: REN-moving-layer-follows-pinned-pixijs
    const { comb, gl, indices } = canvas();
    // The first call wraps the context, and no upload of the mesh's indices was seen yet.
    expect(gpuEdgeIndices(comb)).toEqual(new Uint32Array(0));
    const buffer = gl.createBuffer();
    gl.bindBuffer(gl.COPY_WRITE_BUFFER, buffer);
    indices().set([3, 1, 2]);
    gl.bufferData(gl.COPY_WRITE_BUFFER, indices());
    gl.bindBuffer(gl.COPY_WRITE_BUFFER, null);
    expect(Array.from(gpuEdgeIndices(comb).subarray(0, 3))).toEqual([3, 1, 2]);
    // An upload through the vertex array's target names the buffer as well.
    const other = gl.createBuffer();
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, other);
    indices().set([7, 8, 9]);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, indices());
    expect(Array.from(gpuEdgeIndices(comb).subarray(0, 3))).toEqual([7, 8, 9]);
    // The read restores the copy target's binding.
    expect(gl.getParameter(gl.COPY_READ_BUFFER_BINDING)).toBeNull();
  });
});
