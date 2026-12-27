// The benchmark of Q-1 and Q-2 (DEV-toolchain-declared-to-nuc): the example at 50,000 nodes and
// 50,000
// edges, each node with the content of its type (G-9, G-10), served from its production build. It
// measures the time from handing the graph to Comb until its first frame is drawn, and the p95
// frame time of each gesture: a node on screen dragged, the viewport panned, the viewport zoomed in
// and out, and the graph edited one edit a frame, a node and an edge added and removed again
// (ARCH-engine-edits-nested-graph). It times them first at the view the example opens with, the
// whole graph fitted, as the baselines recorded before the levels were measured did, the zoom from
// there crossing every level, the edits from the fitted view again wherever the zoom stopped,
// recording their scale; then at each level of detail (REN-virtualized-nested-scene), centred in
// the graph, the pans first: near and middle at the scale where each begins, the least it draws at
// and so the most it binds. Where the fitted view draws the far level, as at 50,000 nodes, its
// drag, pan, and edits are far's and far adds only its zoom; otherwise every gesture is timed at
// far as well. The zoom at a level stays within it. Only frames in which Comb rendered count; each
// action is checked for its effect, so a gesture that missed fails the run instead of measuring
// idle frames. Before the gestures it times the reference workload of bench/reference.ts in the
// same page, by which bench/compare.ts tells whether the runner is in the state its kind's baseline
// was taken in; the CPU model it records names the runner's kind, the content the example counts
// names what was loaded, and each gesture records the steps it sent and the frames Comb rendered.
// It measures the graph BENCH_GRAPH names (PERF-benchmark-judges-q1-q2): the metric tree,
// or the shaped graph, the metric tree's nodes and edges in the same columns and order in the node
// shapes in turn, its rows spaced so that no two nodes overlap, docked on the outline, with a loop
// on one node in a hundred, which the example loads with `?graph=shaped`; it records the graph's
// name and checks that the example loaded it. Each gesture records too how its main-thread time
// divides among the engine, the layers, and PixiJS's draw (PERF-benchmark-splits-frame-time), which
// no baseline judges. The numbers go to bench-results/latest.json and are printed beside the
// targets.
//
//   bun run bench                   headless Chromium, software WebGL
//   BENCH_HEADED=1 bun run bench    a visible window, which uses the machine's GPU
//   BENCH_COPIES=100 bun run bench  another size
//   BENCH_ACTION_MS=60000           the time one action may take (default 30 s)
//   BENCH_CDP=http://host.docker.internal:9223
//                                   attach to a Chrome started outside the run, through its
//                                   debugging port, instead of launching Chromium
//                                   (PERF-benchmark-stands-in-on-host)
//   BENCH_CPU_THROTTLE=2            slow the measured page's CPU by that factor
//                                   (PERF-benchmark-stands-in-on-host)
//   BENCH_GRAPH=shaped              measure the shaped graph instead of the metric tree
//                                   (PERF-benchmark-judges-q1-q2)
import { chromium, type Page } from "@playwright/test";
import { mkdirSync, writeFileSync } from "node:fs";
import { lookup } from "node:dns/promises";
import { cpus } from "node:os";
import type { GraphName, LoadReport } from "../examples/metric-tree/src/main";
import { chromiumEnv } from "./chromium";
import { CANDIDATES, nodeToDrag } from "./grab";
import { loadRows } from "./load";
import { contentOf, gestures, type LEVELS, type Run } from "./compare";
import { addressed, browserFor, cpuThrottleFor, type Graph, graphFor, graphQuery } from "./options";
import { gesturesAtFitted, type View } from "./fitted";
import { PARTS, referenceWorkload } from "./reference";
import { type Split, splitLine, splitSince } from "./split";

const PORT = 4173;
const COPIES = Number(process.env.BENCH_COPIES ?? 3334);
const HEADED = Boolean(process.env.BENCH_HEADED);
// Read before anything starts, so that a value the run cannot take refuses it at once.
const BROWSER = browserFor(process.env);
const CPU_THROTTLE = cpuThrottleFor(process.env);
// ARCH-one-workspace-per-example keeps the example from importing bench, so its GraphName names the
// graphs a second time: GRAPH's type compiles only while every graph of each list is one of the
// other.
const GRAPH: Within<Graph, GraphName> & Within<GraphName, Graph> = graphFor(process.env);
const STEPS = 120;
const ACTION_BUDGET_MS = Number(process.env.BENCH_ACTION_MS ?? 30_000);
const LOAD_TIMEOUT_MS = 300_000;
// Verifies: Q-1 — a frame each refresh of a 60 Hz display, which the browser times at 16.7 and
// 16.8 ms, for each gesture at 50,000 nodes and edges (PERF-benchmark-judges-q1-q2), judged as
// Q-2 is, by the report below.
const TARGET_FRAME_MS = 16.8;
// Verifies: Q-2 — 50,000 nodes and edges from the call of createComb to the first frame within 1 s
// (PERF-benchmark-judges-q1-q2), judged by the report below on the reference machine or
// its stand-in, the record naming the CPU's factor (PERF-benchmark-stands-in-on-host).
const TARGET_LOAD_MS = 1000;

/** `A`, which compiles only while every member of `A` is one of `B`. */
type Within<A extends B, B> = A;

type Point = { x: number; y: number };

interface Measure {
  /** Gesture steps sent, of STEPS. */
  steps: number;
  /** True when the action budget ran out before every step was sent. */
  truncated: boolean;
  /** Frame intervals in which Comb rendered. */
  frames: number;
  p50: number;
  p95: number;
  max: number;
  /** How often the engine built its spatial index during the timed frames, where the gesture
   *  edits the graph: the edit and the drags (ARCH-engine-edits-nested-graph). */
  indexBuilds?: number;
  /** The main-thread time of each span of the gesture's frames, its renders, and PixiJS's draws,
   *  reported and never judged (PERF-benchmark-splits-frame-time). */
  split: Split;
}

/** The engine's count of index builds in the page, read before and after a gesture. */
function indexBuilds(page: Page): Promise<number> {
  return page.evaluate(() => window.indexBuilds());
}

/** The builds between two reads of `indexBuilds`, which wraps at 2^32. */
function builtSince(before: number, after: number): number {
  return (after - before) >>> 0;
}

function percentile(sorted: number[], p: number): number {
  return sorted[Math.min(sorted.length - 1, Math.floor((sorted.length - 1) * p))] ?? NaN;
}

/** Runs `act` while the page records, for every frame, its interval and whether Comb rendered.
 *  Recording starts once every earlier change is drawn, so no render of an earlier gesture
 *  counts. */
async function frameTimes(page: Page, act: () => Promise<number>): Promise<Measure> {
  await page.evaluate(() => window.comb.whenRendered());
  const before = await page.evaluate(() => {
    const w = window as unknown as { samples: [number, boolean][]; recording: boolean };
    w.samples = [];
    w.recording = true;
    let last = performance.now();
    let renders = window.renderCount();
    const tick = (now: number) => {
      const count = window.renderCount();
      w.samples.push([now - last, count > renders]);
      last = now;
      renders = count;
      if (w.recording) requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
    return window.frameSplit();
  });
  const sent = await act();
  const { samples, after } = await page.evaluate(() => {
    const w = window as unknown as { samples: [number, boolean][]; recording: boolean };
    w.recording = false;
    return { samples: w.samples.slice(1), after: window.frameSplit() };
  });
  const sorted = samples
    .filter(([, rendered]) => rendered)
    .map(([interval]) => interval)
    .sort((a, b) => a - b);
  return {
    steps: sent,
    truncated: sent < STEPS,
    frames: sorted.length,
    p50: percentile(sorted, 0.5),
    p95: percentile(sorted, 0.95),
    max: sorted.at(-1) ?? NaN,
    split: splitSince(before, after),
  };
}

/** Sends up to STEPS steps, a frame apart, within the action budget; returns how many it sent. */
async function steps(page: Page, step: (i: number) => Promise<void>): Promise<number> {
  const start = performance.now();
  let i = 0;
  while (i < STEPS && performance.now() - start < ACTION_BUDGET_MS) {
    await step(++i);
    await page.evaluate(() => new Promise(requestAnimationFrame));
  }
  return i;
}

async function drag(page: Page, from: Point, dx: number, dy: number): Promise<number> {
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  const sent = await steps(page, (i) =>
    page.mouse.move(from.x + (dx * i) / STEPS, from.y + (dy * i) / STEPS),
  );
  await page.mouse.up();
  return sent;
}

/** The wheel's turn of a step of the zoom at the view the example opens with. */
const WHEEL = 40;

/** Zooms in for the first half of the steps and out for the second, by `wheel` a step; `scales`
 *  collects the scale after each step, so the caller can tell that the gesture zoomed. */
async function zoom(page: Page, at: Point, scales: number[], wheel = WHEEL): Promise<number> {
  await page.mouse.move(at.x, at.y);
  return steps(page, async (i) => {
    await page.mouse.wheel(0, i <= STEPS / 2 ? -wheel : wheel);
    scales.push(await page.evaluate(() => window.viewport().scale));
  });
}

/** The node a drag takes (bench/grab.ts): of the drawn nodes whose centre lies on screen, the one
 *  nearest the canvas centre that a press at its centre grabs. */
async function nodeNearCentre(page: Page): Promise<{ id: string; at: Point }> {
  const candidates = await page.evaluate((count) => {
    const snapshot = window.inspect();
    const rect = document.querySelector("#canvas canvas")!.getBoundingClientRect();
    const centre = { x: rect.width / 2, y: rect.height / 2 };
    const onScreen = snapshot.nodes
      .map((node) => {
        const local = window.screenPoint(node.x + node.width / 2, node.y + node.height / 2);
        return { id: node.id, local, d: Math.hypot(local.x - centre.x, local.y - centre.y) };
      })
      .filter(({ local }) => local.x >= 0 && local.x <= rect.width)
      .filter(({ local }) => local.y >= 0 && local.y <= rect.height);
    return onScreen
      .sort((a, b) => a.d - b.d)
      .slice(0, count)
      .map(({ id, local, d }) => ({
        id,
        at: { x: rect.left + local.x, y: rect.top + local.y },
        d,
        grabbed: window.hitNode(local.x, local.y),
      }));
  }, CANDIDATES);
  return nodeToDrag(candidates);
}

async function drawnNode(page: Page, id: string) {
  return page.evaluate((wanted) => window.inspect().nodes.find((node) => node.id === wanted)!, id);
}

async function viewport(page: Page) {
  return page.evaluate(() => window.viewport());
}

function expectEffect(ok: boolean, what: string): void {
  if (!ok) throw new Error(`the ${what} had no effect; the measurement would be of idle frames`);
}

/** Installs `benchEdit(i)` in the page: edit `i` of the gesture, one of adding a node beside
 *  `near`, adding an edge from `near` to it, removing the edge, and removing the node, over and
 *  over (ARCH-engine-edits-nested-graph). Before it edits, it counts in `drawnEdits` whether the
 *  canvas drew the edit before it, by a probe cheap enough not to weigh on the frame it falls in,
 *  as `inspect` would at 50,000 nodes; `benchEdit(i + 1, false)` checks edit `i` alone. Every edit
 *  is counted in `told`
 *  once it is told. */
async function installEdits(page: Page, near: string): Promise<void> {
  const at = await drawnNode(page, near);
  await page.evaluate(
    ({ near: source, at: corner }) => {
      const w = window as unknown as BenchEdits;
      const ofStep = (i: number) => {
        const round = Math.floor((i - 1) / 4);
        return { kind: (i - 1) % 4, node: `bench-node-${round}`, edge: `bench-edge-${round}` };
      };
      // Whether the canvas shows what edit `i` made: its node or edge drawn, or no longer drawn.
      const shows = (i: number) => {
        const { kind, node, edge } = ofStep(i);
        const drawn = window.isDrawn(kind % 3 === 0 ? { node } : { edge });
        return kind < 2 ? drawn : !drawn;
      };
      [w.told, w.drawnEdits] = [0, 0];
      w.stopTelling = window.comb.onChange(() => (w.told += 1));
      w.benchEdit = (i, edit = true) => {
        if (i > 1 && shows(i - 1)) w.drawnEdits += 1;
        if (!edit) return;
        const { kind, node, edge } = ofStep(i);
        const { comb } = window;
        if (kind === 0)
          comb.addNode({
            id: node,
            x: corner.x + 40,
            y: corner.y + 90,
            width: 160,
            content: [[{ kind: "text", role: "title", text: "edit" }]],
          });
        else if (kind === 1) comb.addEdge({ id: edge, source, target: node });
        else if (kind === 2) comb.removeEdges([edge]);
        else comb.removeNodes([node]);
      };
    },
    { near, at: { x: at.x, y: at.y } },
  );
}

/** What `installEdits` keeps in the page. */
interface BenchEdits {
  told: number;
  drawnEdits: number;
  stopTelling: () => void;
  benchEdit: (i: number, edit?: boolean) => void;
}

/** The zoom gesture around `at`, by `wheel` a step, checked for having changed the scale and,
 *  where `within` is given, for having kept it within those bounds, the lower one included. */
async function zoomGesture(
  page: Page,
  at: Point,
  name = "zoom",
  wheel = WHEEL,
  within?: [number, number],
): Promise<Measure> {
  const zoomFrom = await viewport(page);
  const scales: number[] = [];
  const zoomed = await frameTimes(page, () => zoom(page, at, scales, wheel));
  expectEffect(
    scales.some((scale) => scale !== zoomFrom.scale),
    name,
  );
  if (within && !scales.every((scale) => scale >= within[0] && scale < within[1]))
    throw new Error(`the ${name} left its level, scales ${within[0]} to ${within[1]}`);
  console.log(`${name}: ${zoomed.frames} frames, p95 ${zoomed.p95.toFixed(1)} ms`);
  return zoomed;
}

/** The edit gesture, beside the node nearest the centre of the view: each edit is told and
 *  drawn. A gesture the time budget cuts short of a whole round leaves its node or edge, which is
 *  removed after the timed frames; then no edit is left drawn. */
async function editGesture(page: Page, name = "edit"): Promise<Measure> {
  const beside = await nodeNearCentre(page);
  await installEdits(page, beside.id);
  const builds = await indexBuilds(page);
  const edited = await frameTimes(page, () =>
    steps(page, (i) =>
      page.evaluate((edit) => (window as unknown as BenchEdits).benchEdit(edit), i),
    ),
  );
  edited.indexBuilds = builtSince(builds, await indexBuilds(page));
  const checked = await page.evaluate(async (made) => {
    await window.comb.whenRendered();
    const w = window as unknown as BenchEdits;
    w.benchEdit(made + 1, false);
    w.stopTelling();
    const { comb } = window;
    const ids = (prefix: string, of: { id: string }[]) =>
      of.map(({ id }) => id).filter((id) => id.startsWith(prefix));
    comb.removeNodes(ids("bench-node-", window.inspect().nodes));
    await comb.whenRendered();
    const { nodes, edges } = window.inspect();
    const left = ids("bench-node-", nodes).length + ids("bench-edge-", edges).length;
    return { told: w.told, drawnEdits: w.drawnEdits, left };
  }, edited.steps);
  expectEffect(
    checked.told === edited.steps && checked.drawnEdits === edited.steps && checked.left === 0,
    name,
  );
  console.log(
    `${name}: ${edited.frames} frames, p95 ${edited.p95.toFixed(1)} ms, ` +
      `${edited.indexBuilds} index builds in ${edited.steps} edits`,
  );
  return edited;
}

/** The middle of the graph, in world coordinates. */
async function graphMiddle(page: Page): Promise<Point> {
  return page.evaluate(() => {
    const nodes = window.inspect().nodes;
    const half = (of: number[]) => (Math.min(...of) + Math.max(...of)) / 2;
    return { x: half(nodes.map((node) => node.x)), y: half(nodes.map((node) => node.y)) };
  });
}

/** Shows `middle` in the middle of the canvas at `scale` and waits until it is drawn. */
async function centreAt(page: Page, middle: Point, scale: number): Promise<void> {
  const box = (await page.locator("#canvas canvas").boundingBox())!;
  await show(page, {
    x: box.width / 2 - middle.x * scale,
    y: box.height / 2 - middle.y * scale,
    scale,
  });
}

/** Shows `view` and waits until it is drawn. */
async function show(page: Page, view: View): Promise<void> {
  await page.evaluate(async (wanted) => {
    window.comb.setViewport(wanted);
    await window.comb.whenRendered();
  }, view);
}

/** A level of detail as the benchmark times it: the scale its gestures start at, and the bounds
 *  its zoom stays within, the lower one included. */
interface Level {
  name: (typeof LEVELS)[number];
  scale: number;
  within: [number, number];
}

/** The pan from `start` by `by` pixels, checked for having moved the viewport: by default from an
 *  empty point by 400 and 200, which leaves the culling margin, so the scene queries. */
async function panGesture(
  page: Page,
  name: string,
  start?: Point,
  by: Point = { x: 400, y: 200 },
): Promise<Measure> {
  const at = start ?? (await emptyPoint(page));
  const from = await viewport(page);
  const pan = await frameTimes(page, () => drag(page, at, by.x, by.y));
  const to = await viewport(page);
  expectEffect(to.x !== from.x || to.y !== from.y, name);
  console.log(`${name}: ${pan.frames} frames, p95 ${pan.p95.toFixed(1)} ms`);
  return pan;
}

/** The drag of `node`, by default the node nearest the centre of the view, by 120 pixels down,
 *  checked for having moved it. */
async function dragGesture(
  page: Page,
  name: string,
  node?: { id: string; at: Point },
): Promise<Measure> {
  const { id, at } = node ?? (await nodeNearCentre(page));
  const before = await drawnNode(page, id);
  const builds = await indexBuilds(page);
  const dragged = await frameTimes(page, () => drag(page, at, 0, 120));
  dragged.indexBuilds = builtSince(builds, await indexBuilds(page));
  const after = await drawnNode(page, id);
  expectEffect(after.y !== before.y, `${name} of node ${id}`);
  console.log(
    `${name}: ${dragged.frames} frames, p95 ${dragged.p95.toFixed(1)} ms, ` +
      `${dragged.indexBuilds} index builds`,
  );
  return dragged;
}

/** The wheel's turn a step that zooms by `factor` over half the steps, from the zoom of one
 *  wheel event by WHEEL, taken back before the gesture. */
async function wheelFor(page: Page, at: Point, factor: number): Promise<number> {
  const from = (await viewport(page)).scale;
  await page.mouse.move(at.x, at.y);
  await page.mouse.wheel(0, -WHEEL);
  await page.evaluate(() => window.comb.whenRendered());
  const by = (await viewport(page)).scale / from;
  await page.mouse.wheel(0, WHEEL);
  await page.evaluate(() => window.comb.whenRendered());
  return (WHEEL * Math.log(factor)) / Math.log(by) / (STEPS / 2);
}

/** Shows `middle` at `level`'s scale, checked for drawing that level. */
async function toLevel(page: Page, middle: Point, { name, scale }: Level): Promise<void> {
  await centreAt(page, middle, scale);
  const drawn = await page.evaluate(() => window.inspect().level);
  if (drawn !== name) throw new Error(`at scale ${scale} the scene draws ${drawn}, not ${name}`);
}

/** The pan at `level`, from the level's scale, centred on `middle`. */
async function panAtLevel(page: Page, middle: Point, level: Level): Promise<Measure> {
  await toLevel(page, middle, level);
  return panGesture(page, `pan ${level.name}`);
}

/** The zoom at `level`, in from just above the level's scale towards its upper bound and out
 *  again, around the centre of the canvas, centred on `middle`. */
async function zoomAtLevel(page: Page, middle: Point, level: Level): Promise<Measure> {
  const { name, scale, within } = level;
  await toLevel(page, middle, level);
  // Off the level's lower bound by a hundredth and short of its upper one by a twentieth, so that
  // the rounding of the way in and out again cannot leave the level.
  const from = Math.max(scale, within[0] * 1.01);
  await centreAt(page, middle, from);
  const box = (await page.locator("#canvas canvas").boundingBox())!;
  const centre = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  const wheel = await wheelFor(page, centre, (within[1] * 0.95) / from);
  return zoomGesture(page, centre, `zoom ${name}`, wheel, within);
}

/** The drag, the zoom, and the edits at `level`, each from the level's scale, centred on
 *  `middle`. */
async function restAtLevel(page: Page, middle: Point, level: Level) {
  await toLevel(page, middle, level);
  const dragged = await dragGesture(page, `drag ${level.name}`);
  const zoomed = await zoomAtLevel(page, middle, level);
  await toLevel(page, middle, level);
  const edited = await editGesture(page, `edit ${level.name}`);
  return { drag: dragged, zoom: zoomed, edit: edited };
}

/** A point on the canvas, near its top left, where a press hits nothing, no connector, label,
 *  node or edge, and so pans (REN-node-content-and-outline-hits). */
async function emptyPoint(page: Page): Promise<Point> {
  return page.evaluate(() => {
    const rect = document.querySelector("#canvas canvas")!.getBoundingClientRect();
    for (let py = 4; py < rect.height / 2; py += 3) {
      for (let px = 4; px < rect.width / 2; px += 3) {
        // The example lets the user connect, so the hit test finds connectors, as a press does.
        if (window.hitKind(px, py) === "none") return { x: rect.left + px, y: rect.top + py };
      }
    }
    throw new Error("no empty point to pan from");
  });
}

/** The gestures at the view the example opens with, `fitted`, as the baselines recorded before the
 *  levels timed them: the drag of the node nearest the centre, the pan from the canvas's top left,
 *  the zoom around its centre, and the edits, which begin at `fitted` again (bench/fitted.ts). */
async function atFittedView(page: Page, fitted: View) {
  const node = await nodeNearCentre(page);
  const box = (await page.locator("#canvas canvas").boundingBox())!;
  const shown = {
    read: () => viewport(page),
    show: (view: View) => show(page, view),
  };
  const measured = await gesturesAtFitted(shown, fitted, {
    drag: () => dragGesture(page, "drag", node),
    pan: () => panGesture(page, "pan", { x: box.x + 4, y: box.y + 4 }, { x: 200, y: 100 }),
    zoom: () => zoomGesture(page, { x: box.x + box.width / 2, y: box.y + box.height / 2 }),
    edit: () => editGesture(page),
  });
  return { node, ...measured };
}

/** The gestures at each level of detail, centred on `middle`, the pans first, so that the pans at
 *  near and middle follow the gestures at the fitted view, as when their baselines were taken.
 *  Near reaches up to the largest scale Comb zooms to, and four times where it begins stays below
 *  it. Where the fitted view, of scale `fitted`, draws the far level, the gestures at the fitted
 *  view are those of far, and far adds only its zoom, which stays within far; otherwise, for a
 *  graph whose fitted view is nearer, every gesture is timed at far at half where far begins. */
async function atEveryLevel(page: Page, middle: Point, fitted: number) {
  const begins = await page.evaluate(() => window.sceneNumbers());
  const fittedIsFar = fitted < begins.far;
  const farScale = fittedIsFar ? fitted : begins.far / 2;
  const near: Level = { name: "near", scale: begins.near, within: [begins.near, begins.near * 4] };
  const middleLevel: Level = {
    name: "middle",
    scale: begins.far,
    within: [begins.far, begins.near],
  };
  const far: Level = { name: "far", scale: farScale, within: [farScale, begins.far] };
  const pans = {
    near: await panAtLevel(page, middle, near),
    middle: await panAtLevel(page, middle, middleLevel),
    far: fittedIsFar ? undefined : await panAtLevel(page, middle, far),
  };
  const levels = {
    near: { scale: near.scale, pan: pans.near, ...(await restAtLevel(page, middle, near)) },
    middle: {
      scale: middleLevel.scale,
      pan: pans.middle,
      ...(await restAtLevel(page, middle, middleLevel)),
    },
    far: fittedIsFar
      ? { scale: far.scale, zoom: await zoomAtLevel(page, middle, far) }
      : { scale: far.scale, pan: pans.far, ...(await restAtLevel(page, middle, far)) },
  };
  return { fittedIsFar, levels };
}

async function measure(page: Page) {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto(`http://localhost:${PORT}/?copies=${COPIES}${graphQuery(GRAPH)}`, {
    timeout: LOAD_TIMEOUT_MS,
  });
  // The example sets loadReport after a top-level await, which the load event does not wait for.
  await page.waitForFunction(() => "loadReport" in window, null, { timeout: LOAD_TIMEOUT_MS });
  // A build in test mode grows the engine's memory before every call: no number of it holds.
  if (await page.evaluate(() => window.testMode()))
    throw new Error("the example runs the bridge in test mode; no number holds");
  const load: LoadReport = await page.evaluate(() => window.loadReport);
  if (errors.length) throw new Error(`the example failed: ${errors.join("; ")}`);
  if (load.graph !== GRAPH) throw new Error(`the example loaded ${load.graph}, not ${GRAPH}`);
  const { fromCreateMs } = load;
  if (fromCreateMs === undefined)
    throw new Error("the example reported no time from createComb; no number holds");
  console.log(
    `Loaded the ${load.graph} graph's ${load.nodes} nodes in ${fromCreateMs.toFixed(1)} ms from ` +
      `createComb, ${load.firstFrameMs.toFixed(1)} ms from the load, to the first frame.`,
  );
  const renderer = await page.evaluate(() => window.inspect().renderer);
  if (renderer !== "webgl")
    throw new Error(`Comb draws with ${renderer}, not WebGL; no number holds`);
  const gpu = await page.evaluate(() => {
    const gl = document.createElement("canvas").getContext("webgl2");
    const info = gl?.getExtension("WEBGL_debug_renderer_info");
    return info ? String(gl!.getParameter(info.UNMASKED_RENDERER_WEBGL)) : "unknown";
  });

  const reference = await referenceWorkload(page);
  // From here on every frame times its spans; the record names the timer's resolution, 5 µs on a
  // cross-origin isolated page and 100 µs otherwise (PERF-benchmark-splits-frame-time).
  const isolated = await page.evaluate(() => {
    window.timeFrames();
    return crossOriginIsolated;
  });
  const each = PARTS.filter(([, key]) => key !== "ms")
    .map(([name, key]) => `${name} ${reference[key].toFixed(1)}`)
    .join(", ");
  console.log(`reference: ${reference.ms.toFixed(1)} ms (${each})`);

  // The view the example opens with, the whole graph fitted, which draws the far level.
  const fitted = await viewport(page);
  const middle = await graphMiddle(page);
  const atFitted = await atFittedView(page, fitted);
  const { fittedIsFar, levels } = await atEveryLevel(page, middle, fitted.scale);
  if (errors.length) throw new Error(`the example failed: ${errors.join("; ")}`);
  return {
    load: { ...load, fromCreateMs },
    gpu,
    // The scale of the fitted view, and the level it draws: far, its drag, pan, and edits those
    // of the far level, or another, for a graph small enough.
    fitted: { scale: fitted.scale, level: fittedIsFar ? "far" : "nearer than far" },
    reference,
    crossOriginIsolated: isolated,
    node: atFitted.node.id,
    drag: atFitted.drag,
    pan: atFitted.pan,
    zoom: atFitted.zoom,
    levels,
    edit: atFitted.edit,
  };
}

/** Compared at the precision printed, so that a frame each refresh at 60 Hz meets the target. */
function verdict(value: number, target: number): string {
  const rounded = Math.round(value * 10) / 10;
  return rounded <= target ? "ok" : `misses by ${(rounded - target).toFixed(1)}`;
}

function report(result: Awaited<ReturnType<typeof measure>>): void {
  const rows: [string, number, number | null, Measure | null][] = [
    ...loadRows(result.load, TARGET_LOAD_MS).map(
      (row) => [...row, null] as [string, number, number | null, null],
    ),
    ...gestures(result).map(
      ([name, gesture]) =>
        [`${name} p95 (ms)`, gesture.p95, TARGET_FRAME_MS, gesture] as [
          string,
          number,
          number,
          Measure,
        ],
    ),
  ];
  console.log(
    `${GRAPH}: ${result.load.nodes} nodes, ${result.load.edges} edges — GPU: ${result.gpu}`,
  );
  console.log(`content: ${contentOf(result.load.content)}`);
  const { fitted, levels } = result;
  const draws =
    fitted.level === "far" ? "the far level: drag, pan, and edit are far's" : "nearer than far";
  console.log(
    `drag, pan, zoom, and edit at the fitted view, scale ${fitted.scale.toPrecision(3)}, ` +
      `which draws ${draws}; ` +
      `near at scale ${levels.near.scale}, middle at ${levels.middle.scale}, ` +
      `far at ${levels.far.scale.toPrecision(3)}`,
  );
  for (const [name, value, target, m] of rows) {
    const note = m?.truncated
      ? `  (truncated: ${m.steps} of ${STEPS} steps, ${m.frames} frames)`
      : "";
    const judged = target === null ? "no target" : `target ${target}  ${verdict(value, target)}`;
    console.log(`${name.padEnd(26)} ${value.toFixed(1).padStart(9)}  ${judged}${note}`);
    if (m) console.log(`${"".padEnd(26)} ${splitLine(m.split)}`);
  }
  console.log(
    `spans timed at ${result.crossOriginIsolated ? "5" : "100"} µs, reported and not judged`,
  );
}

async function serving(): Promise<boolean> {
  return fetch(`http://localhost:${PORT}/`).then(
    (response) => response.ok,
    () => false,
  );
}

if (await serving()) throw new Error(`port ${PORT} is in use; the benchmark would measure it`);
const server = Bun.spawn(
  ["bunx", "--bun", "vite", "preview", "--port", String(PORT), "--strictPort"],
  { cwd: "examples/metric-tree", stdout: "ignore", stderr: "inherit" },
);
try {
  for (let i = 0; i < 100 && !(await serving()); i++) await Bun.sleep(100);
  if (!(await serving())) throw new Error("the preview server did not start");
  // An attached browser is one started outside the run with a window of its own
  // (PERF-benchmark-stands-in-on-host).
  const attached = BROWSER.kind === "attach";
  const browser = attached
    ? await chromium.connectOverCDP(await addressed(BROWSER.endpoint, (host) => lookup(host)))
    : await chromium.launch({ headless: !HEADED, env: chromiumEnv(HEADED) });
  // A context of the run's own, so that it closes only what it opened, of an attached browser too.
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage();
    if (CPU_THROTTLE !== 1) {
      const session = await context.newCDPSession(page);
      await session.send("Emulation.setCPUThrottlingRate", { rate: CPU_THROTTLE });
    }
    const result = await measure(page);
    const commit = (await Bun.$`git describe --always --dirty`.nothrow().text()).trim();
    const record = {
      graph: GRAPH,
      date: new Date().toISOString(),
      commit,
      headed: HEADED || attached,
      attached,
      browser: browser.version(),
      cpuThrottle: CPU_THROTTLE,
      cpu: cpus()[0]?.model,
      copies: COPIES,
      steps: STEPS,
      ...result,
      // Every field of `Run` present, an optional one too, so that one misnamed is refused rather
      // than read as missing, as a run of an older shape would be.
    } satisfies Run & { [K in keyof Run]-?: unknown } & {
      date: string;
      commit: string;
      steps: number;
    };
    mkdirSync("bench-results", { recursive: true });
    writeFileSync("bench-results/latest.json", JSON.stringify(record, null, 2) + "\n");
    report(result);
    console.log("Written to bench-results/latest.json.");
  } finally {
    await context.close();
    // Of an attached browser, this disconnects and leaves it running.
    await browser.close();
  }
} finally {
  server.kill();
}
