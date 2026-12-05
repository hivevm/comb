// The split of a gesture's main-thread time (PERF-benchmark-splits-frame-time).
import { expect, test } from "bun:test";
import { compare, type Run } from "./compare";
import { type Split, splitLine, splitSince } from "./split";

const split = (scale: number, renders: number, draws: number): Split => ({
  ms: {
    engine: 1 * scale,
    moving: 2 * scale,
    nodes: 3 * scale,
    particles: 4 * scale,
    edges: 5 * scale,
    labels: 6 * scale,
    overlay: 7 * scale,
    pixi: 8 * scale,
  },
  renders,
  draws,
});

test("a gesture's split is what each span, the renders, and the draws summed between two reads", () => {
  // Verifies: PERF-benchmark-splits-frame-time
  expect(splitSince(split(1, 10, 12), split(3, 30, 32))).toEqual(split(2, 20, 20));
});

test("the printed line gives each span's mean per frame, the scene's per render, PixiJS's per draw", () => {
  // Verifies: PERF-benchmark-splits-frame-time
  expect(splitLine(split(10, 10, 20))).toBe(
    "engine 1.00, moving 2.00, nodes 3.00, particles 4.00, edges 5.00, labels 6.00, " +
      "overlay 7.00 ms per render of 10; pixi 4.00 ms per draw of 20",
  );
  expect(splitLine(split(0, 0, 0))).toContain("engine –,");
  expect(splitLine(split(0, 0, 0))).toContain("pixi – ms per draw of 0");
});

test("a run is judged alike with and without the split of its gestures", () => {
  // Verifies: PERF-benchmark-splits-frame-time
  const plain = (p95: number): Run => ({
    copies: 3334,
    cpu: "AMD EPYC 7763 64-Core Processor",
    gpu: "ANGLE",
    load: { nodes: 50_010, firstFrameMs: 400 },
    drag: { p95 },
    pan: { p95 },
    zoom: { p95 },
  });
  const withSplit = (p95: number) => {
    const run = plain(p95);
    const gesture = (g: { p95: number }) => ({ ...g, split: split(p95, 100, 100) });
    return {
      ...run,
      crossOriginIsolated: false,
      drag: gesture(run.drag),
      pan: gesture(run.pan),
      zoom: gesture(run.zoom),
    };
  };
  for (const p95 of [10, 16, 30]) {
    expect(compare(withSplit(p95), plain(12))).toEqual(compare(plain(p95), plain(12)));
    expect(compare(plain(p95), withSplit(12))).toEqual(compare(plain(p95), plain(12)));
  }
});
