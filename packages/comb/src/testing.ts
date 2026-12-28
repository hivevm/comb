// The testing entry, `comb/testing`: what the canvas draws, for tests, benchmarks, and tooling,
// which of its layers it shows, for reference images, and the transform between world and screen.
// Its shape follows the scene and changes with it, outside the stable interface of `comb`.
import type { Buffer, Matrix, WebGLRenderer } from "pixi.js";
import type { Comb } from "./api";
import { scenes } from "./api/scenes";
import { bridgeCalls, TEST_MODE, trapNextCall, type Hit, type Rect } from "./bridge";
import { EdgesContainer } from "./render/edges";
import { LABEL_REACH } from "./render/labels";
import { CULLING_MARGIN, RESCALE, type SceneSnapshot } from "./render/scene";
import type { Split } from "./render/spans";
import { FAR_SCALE, NEAR_SCALE, toScreen, worldRect } from "./store/viewport";

export type { SceneSnapshot, Split };

function inspectedOf(comb: Comb) {
  const inspected = scenes.get(comb);
  if (!inspected) throw new Error("comb/testing: not a Comb created by createComb");
  return inspected;
}

function sceneOf(comb: Comb) {
  return inspectedOf(comb).scene;
}

/** What the canvas of `comb` draws right now, in world coordinates. */
export function inspect(comb: Comb): SceneSnapshot {
  return sceneOf(comb).inspect();
}

/** The viewport the canvas of `comb` draws with; cheap enough to read on every frame. */
export function viewport(comb: Comb): SceneSnapshot["viewport"] {
  return sceneOf(comb).drawnViewport();
}

/** The screen point, relative to the canvas, at which the canvas of `comb` shows world point
 *  (x, y): the transform interaction and the scene use, for tests and the benchmark. */
export function screenPoint(comb: Comb, x: number, y: number): { x: number; y: number } {
  return toScreen(viewport(comb), x, y);
}

/** Whether the canvas of `comb` drew the node or the edge of `id` at its last render; cheap
 *  enough to ask on every frame, as `inspect` is not at 50,000 nodes. */
export function isDrawn(comb: Comb, what: { node: string } | { edge: string }): boolean {
  return sceneOf(comb).draws(what);
}

/** What a press at the screen point `(x, y)`, relative to the canvas of `comb`, hits now: a
 *  connector where `comb` lets the user connect, a label, a node, an edge, a dividing line, a
 *  resize handle, or nothing. It asks the hit test a press asks, from the viewport a press reads,
 *  which is the drawn one once `whenRendered` resolves (REN-node-content-and-outline-hits);
 *  nothing where that viewport puts the point beyond any finite world point. */
export function hitKind(comb: Comb, x: number, y: number): Hit["kind"] {
  return inspectedOf(comb).hitAt(x, y).kind;
}

/** The identifier of the node a press at the screen point `(x, y)`, relative to the canvas of
 *  `comb`, grabs now, the one on top there, as `hitKind` asks the hit test; none where the press
 *  hits no node. */
export function hitNode(comb: Comb, x: number, y: number): string | undefined {
  const inspected = inspectedOf(comb);
  const hit = inspected.hitAt(x, y);
  return hit.kind === "node" ? inspected.nodeId(hit.slot) : undefined;
}

/** The world rectangle the canvas of `comb` shows, grown by `margin` screen pixels. */
export function visibleRect(comb: Comb, margin = 0): Rect {
  const { screen } = sceneOf(comb).app;
  return worldRect(viewport(comb), screen.width, screen.height, margin);
}

/** How many times the canvas of `comb` has rendered; cheap enough to read on every frame. */
export function renderCount(comb: Comb): number {
  return sceneOf(comb).renders;
}

/** How often the engine of `comb` built its spatial index since its graph was made, the load's
 *  build included, wrapping at 2^32: the benchmark reads it before and after a gesture to count
 *  the rebuilds its edits cost (ARCH-engine-edits-nested-graph). */
export function indexBuilds(comb: Comb): number {
  return inspectedOf(comb).indexBuilds();
}

/** Switches on the timing of the spans of every frame of `comb`, from now on and for good: the
 *  engine's calls of a render, the sync of each layer, and PixiJS's draws, which `frameSplit`
 *  reads (PERF-benchmark-splits-frame-time). */
export function timeFrames(comb: Comb): void {
  sceneOf(comb).spans.on = true;
}

/** The main-thread milliseconds of each span of the frames of `comb`, its renders, and PixiJS's
 *  draws, summed since `timeFrames` switched the timing on; all 0 before. The benchmark reads it
 *  before and after a gesture (PERF-benchmark-splits-frame-time). */
export function frameSplit(comb: Comb): Split {
  return sceneOf(comb).spans.read();
}

/** What the canvas of `comb` has done. The GPU numbers count from the first call of `work` for
 *  that canvas, since they are counted by wrapping its WebGL context then; the views count from
 *  its first render, since the pools count them. A test reads `work` twice and compares.
 *
 *  The GPU numbers are counted at the WebGL context, so that they hold whatever PixiJS does: GPU
 *  buffers created, buffer storage allocated (a buffer created or grown), bytes uploaded into
 *  buffers, and texture uploads. The bytes of the edge mesh are those of the uploads whose source
 *  data is an array of the query's edge mesh, told at each call by the arrays its buffers hold
 *  (REN-moving-layer-follows-pinned-pixijs). A resize is a buffer of the edge mesh given data of
 *  another length, which PixiJS reports so that a renderer replaces the GPU buffer. */
export interface Work {
  buffersCreated: number;
  bufferAllocations: number;
  bufferResizes: number;
  bytesUploaded: number;
  meshBytesUploaded: number;
  textureUploads: number;
  viewsCreated: number;
}

/** `work` was asked of a canvas that draws without WebGL, where it counts nothing: it refuses
 *  rather than report counts it did not take. */
export class UncountedRendererError extends Error {
  override name = "UncountedRendererError";
  constructor(readonly renderer: string) {
    super(`comb/testing: work counts WebGL calls, and this canvas draws with ${renderer}`);
  }
}

interface Counts {
  /** What `work` reports of the GPU. */
  gpu: Omit<Work, "viewsCreated">;
  /** The GPU buffer into which the context last saw the edge mesh's indices uploaded, through
   *  `ELEMENT_ARRAY_BUFFER` or `COPY_WRITE_BUFFER`; none before. */
  indexBuffer: WebGLBuffer | null;
}

const counted = new WeakMap<Comb, Counts>();

/** The bytes a `bufferData` or `bufferSubData` call uploads from `data`: from element `offset`,
 *  `length` elements, or to its end where `length` is 0 or missing; none for a size alone. */
function bytesOf(data: unknown, offset = 0, length = 0): number {
  if (data instanceof ArrayBuffer) return data.byteLength;
  if (!ArrayBuffer.isView(data)) return 0;
  const element = "BYTES_PER_ELEMENT" in data ? (data.BYTES_PER_ELEMENT as number) : 1;
  return length > 0 ? length * element : data.byteLength - offset * element;
}

/** Counts the calls of `renderer`'s WebGL context into `counts`, from now on, those uploading
 *  from an array of `edges` into its counts of the mesh too. Both buffer upload calls take the
 *  offset and the length of their data, in elements, fourth and fifth. */
function countCalls(renderer: WebGLRenderer, edges: EdgesContainer, counts: Counts): void {
  const { gl } = renderer;
  const { createBuffer, bufferData, bufferSubData } = gl;
  const { attributes, indexBuffer } = edges.geometry;
  const holds = (buffer: Buffer, data: ArrayBufferView) => buffer.data?.buffer === data.buffer;
  /** Counts an upload of `bytes` from `data` through `target`: the mesh's, where `data` views
   *  an array a buffer of the mesh holds now, and its indices', where that is the index buffer. */
  const uploaded = (target: unknown, data: unknown, bytes: number) => {
    counts.gpu.bytesUploaded += bytes;
    if (!ArrayBuffer.isView(data)) return;
    if (holds(indexBuffer, data)) {
      counts.gpu.meshBytesUploaded += bytes;
      const binding =
        target === gl.ELEMENT_ARRAY_BUFFER
          ? gl.ELEMENT_ARRAY_BUFFER_BINDING
          : target === gl.COPY_WRITE_BUFFER
            ? gl.COPY_WRITE_BUFFER_BINDING
            : undefined;
      if (binding !== undefined) counts.indexBuffer = gl.getParameter(binding) as WebGLBuffer;
    } else if (Object.values(attributes).some((attribute) => holds(attribute.buffer, data))) {
      counts.gpu.meshBytesUploaded += bytes;
    }
  };
  type Args = [unknown, unknown, unknown, number?, number?];
  gl.createBuffer = function (this: WebGL2RenderingContext) {
    counts.gpu.buffersCreated += 1;
    return createBuffer.call(this);
  };
  gl.bufferData = function (this: WebGL2RenderingContext, ...args: Args) {
    counts.gpu.bufferAllocations += 1;
    uploaded(args[0], args[1], bytesOf(args[1], args[3], args[4]));
    return Reflect.apply(bufferData, this, args);
  } as typeof bufferData;
  gl.bufferSubData = function (this: WebGL2RenderingContext, ...args: Args) {
    uploaded(args[0], args[2], bytesOf(args[2], args[3], args[4]));
    return Reflect.apply(bufferSubData, this, args);
  } as typeof bufferSubData;
  for (const name of [
    "texImage2D",
    "texSubImage2D",
    "texImage3D",
    "texSubImage3D",
    "compressedTexImage2D",
    "compressedTexSubImage2D",
  ] as const) {
    const upload = gl[name] as (...args: unknown[]) => void;
    (gl as unknown as Record<string, unknown>)[name] = function (
      this: WebGL2RenderingContext,
      ...args: unknown[]
    ) {
      counts.gpu.textureUploads += 1;
      return Reflect.apply(upload, this, args);
    };
  }
}

/** The counts of the canvas of `comb`, its WebGL context wrapped at the first call for it.
 *  Throws `UncountedRendererError` where it draws without WebGL. */
function countsOf(comb: Comb): Counts {
  const scene = sceneOf(comb);
  const counts = counted.get(comb);
  if (counts) return counts;
  const { renderer } = scene.app;
  const { edges } = scene;
  if (renderer.name !== "webgl" || !(edges instanceof EdgesContainer)) {
    throw new UncountedRendererError(renderer.name);
  }
  const fresh: Counts = {
    gpu: {
      buffersCreated: 0,
      bufferAllocations: 0,
      bufferResizes: 0,
      bytesUploaded: 0,
      meshBytesUploaded: 0,
      textureUploads: 0,
    },
    indexBuffer: null,
  };
  const { attributes, indexBuffer } = edges.geometry;
  const mesh = new Set([...Object.values(attributes).map((a) => a.buffer), indexBuffer]);
  countCalls(renderer as WebGLRenderer, edges, fresh);
  for (const buffer of mesh) buffer.on("change", () => (fresh.gpu.bufferResizes += 1));
  counted.set(comb, fresh);
  return fresh;
}

/** What the canvas of `comb` has done so far; see `Work`. Throws `UncountedRendererError` where
 *  it draws without WebGL. */
export function work(comb: Comb): Work {
  const scene = sceneOf(comb);
  const { gpu } = countsOf(comb);
  const { nodes, labels, particles, containerNodes, containerParticles } = scene;
  const viewsCreated =
    nodes.created +
    labels.created +
    particles.created +
    containerNodes.created +
    containerParticles.created;
  return { ...gpu, viewsCreated };
}

/** The screen point, relative to the canvas, of every vertex the edge mesh of `comb` draws, `x, y`
 *  each, as its shader computes it: in `f32`, from the positions PixiJS uploads and the two
 *  transforms it hands the shader as `f32` uniforms, the world's and the mesh's within the world
 *  (API-bridge-counts-index-builds). The shader multiplies the projection into clip space
 *  first, a scale and a shift by the canvas's size, which rounds by about 2^-24 of the canvas's
 *  size more; it is left out, since that cannot move a vertex by a quarter pixel. WebGL only: the
 *  Canvas 2D fallback has no
 *  such mesh. */
export function edgeVertices(comb: Comb): Float64Array {
  const { app, edges, world } = sceneOf(comb);
  if (!(edges instanceof EdgesContainer)) {
    throw new Error(`comb/testing: edgeVertices reads the WebGL mesh, not ${app.renderer.name}`);
  }
  const f = Math.fround;
  const sum = (...terms: number[]) => terms.reduce((total, term) => f(total + term));
  const uniform = (m: Matrix) => [m.a, m.b, m.c, m.d, m.tx, m.ty].map(f) as Six;
  const [wa, wb, wc, wd, wx, wy] = uniform(world.worldTransform);
  const [ta, tb, tc, td, tx, ty] = uniform(edges.mesh.groupTransform);
  // The shader's product of the world's matrix and the mesh's, each entry rounded as f32 is.
  const a = sum(f(wa * ta), f(wc * tb));
  const b = sum(f(wb * ta), f(wd * tb));
  const c = sum(f(wa * tc), f(wc * td));
  const d = sum(f(wb * tc), f(wd * td));
  const x = sum(f(wa * tx), f(wc * ty), wx);
  const y = sum(f(wb * tx), f(wd * ty), wy);
  const positions = edges.geometry.getAttribute("aPosition").buffer.data as Float32Array;
  const out = new Float64Array(edges.size().vertices * 2);
  for (let i = 0; i < out.length; i += 2) {
    const [px, py] = [positions[i]!, positions[i + 1]!];
    out[i] = sum(f(a * px), f(c * py), x);
    out[i + 1] = sum(f(b * px), f(d * py), y);
  }
  return out;
}

type Six = [number, number, number, number, number, number];

/** The indices the GPU buffer of the edge mesh of `comb` holds, read back from it: what the mesh
 *  draws, whatever was marked for upload. The buffer is the one into which the WebGL context,
 *  wrapped as `work` wraps it, last saw the mesh's indices uploaded, through either target
 *  PixiJS uploads them by (REN-moving-layer-follows-pinned-pixijs). The first call for a canvas
 *  starts the wrap, and none is read before the context saw such an upload. Read through the copy
 *  target, so that the binding of the vertex array PixiJS keeps stays as it is, and the copy
 *  target's binding is restored. Throws `UncountedRendererError` without WebGL2. */
export function gpuEdgeIndices(comb: Comb): Uint32Array {
  const { app, edges } = sceneOf(comb);
  const renderer = app.renderer as WebGLRenderer;
  const gl = renderer.gl as WebGL2RenderingContext | undefined;
  if (
    renderer.name !== "webgl" ||
    !(edges instanceof EdgesContainer) ||
    typeof gl?.getBufferSubData !== "function"
  ) {
    throw new UncountedRendererError(renderer.name);
  }
  const made = countsOf(comb).indexBuffer;
  if (!made || !gl.isBuffer(made)) return new Uint32Array(0);
  const bound = gl.getParameter(gl.COPY_READ_BUFFER_BINDING) as WebGLBuffer | null;
  gl.bindBuffer(gl.COPY_READ_BUFFER, made);
  const bytes = gl.getBufferParameter(gl.COPY_READ_BUFFER, gl.BUFFER_SIZE) as number;
  const indices = new Uint32Array(bytes / Uint32Array.BYTES_PER_ELEMENT);
  gl.getBufferSubData(gl.COPY_READ_BUFFER, 0, indices);
  gl.bindBuffer(gl.COPY_READ_BUFFER, bound);
  return indices;
}

/** The indices the edge mesh of `comb` drew last, a copy of those Comb handed its index buffer:
 *  what `gpuEdgeIndices` holds where the GPU buffer took every mark. WebGL only: it throws
 *  `UncountedRendererError` on the Canvas 2D fallback, which has no such mesh. */
export function edgeIndices(comb: Comb): Uint32Array {
  const { app, edges } = sceneOf(comb);
  if (!(edges instanceof EdgesContainer)) {
    throw new UncountedRendererError(app.renderer.name);
  }
  const data = edges.geometry.indexBuffer.data as Uint32Array;
  return data.slice(0, edges.size().indices);
}

/** Shows or hides layers of the canvas of `comb`, so that a reference image can hold one layer
 *  alone, without the text of the others, whose fonts differ between machines. */
export function showLayers(comb: Comb, layers: { nodes?: boolean; edgeLabels?: boolean }): void {
  const scene = sceneOf(comb);
  if (layers.nodes !== undefined)
    scene.nodes.visible = scene.particles.visible = scene.containers.visible = layers.nodes;
  if (layers.edgeLabels !== undefined) scene.labels.visible = layers.edgeLabels;
}

/** The numbers the scene draws by, so that a test or the benchmark reads them instead of
 *  repeating them: the scales at which the levels of detail begin, near from `near`, middle from
 *  `far`, far below it; the culling margin in screen pixels; the least reach of an edge label's
 *  pill in world units; and how far the scale may move before the scene queries again. */
export function sceneNumbers(): {
  near: number;
  far: number;
  cullingMargin: number;
  labelReach: number;
  rescale: number;
} {
  return {
    near: NEAR_SCALE,
    far: FAR_SCALE,
    cullingMargin: CULLING_MARGIN,
    labelReach: LABEL_REACH,
    rescale: RESCALE,
  };
}

/** Whether the bridge runs in test mode, in which every view kept across an engine call reads
 *  empty (API-bridge-counts-index-builds): what the browser tests assert before they trust that
 *  a stale view fails. */
export function testMode(): boolean {
  return TEST_MODE;
}

/** Test mode only: the next call of the engine traps, as a trap that slipped past the bridge's
 *  checks would, so that a test sees the engine lost for the page (API-trapped-engine-is-lost).
 *  Throws outside test
 *  mode, and where the engine was built without its trap. */
export { trapNextCall };

/** Test mode only: how often the bridge's call `name` was made on the page, such as `loadGraph`,
 *  so that a test sees what crossed into the engine (ARCH-one-workspace-per-example). Throws
 *  outside test mode. */
export { bridgeCalls };
