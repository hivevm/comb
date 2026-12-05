// The split of a gesture's main-thread time (PERF-benchmark-splits-frame-time): the sums of the
// spans the page's `frameSplit` reads before and after the gesture, and the line the run prints of
// them. No baseline judges it; bench/compare.ts reads none of it.
import type {} from "../examples/metric-tree/src/main";

/** The sums of the spans, in milliseconds, the renders of the scene, and PixiJS's draws, as the
 *  page's `frameSplit` reads them from `comb/testing`. */
export type Split = ReturnType<Window["frameSplit"]>;

type Span = keyof Split["ms"];

/** The spans of the scene, timed once a render, in the order the run prints them; the type checker
 *  refuses the list while it misses a span of `comb/testing` other than `pixi`, which is timed once
 *  a draw of PixiJS. */
export const SCENE_SPANS = [
  "engine",
  "moving",
  "nodes",
  "particles",
  "edges",
  "labels",
  "overlay",
] as const satisfies readonly Span[];

const LISTED: Exclude<Span, "pixi"> extends (typeof SCENE_SPANS)[number] ? true : never = true;
void LISTED;

/** What the spans summed between the reads `before` and `after`. */
export function splitSince(before: Split, after: Split): Split {
  const ms = Object.fromEntries(
    (Object.keys(after.ms) as Span[]).map((span) => [span, after.ms[span] - before.ms[span]]),
  ) as Record<Span, number>;
  return { ms, renders: after.renders - before.renders, draws: after.draws - before.draws };
}

/** The mean of each span per frame, those of the scene per render and PixiJS's per draw, in
 *  milliseconds; a dash where no frame counted. */
export function splitLine(split: Split): string {
  const mean = (ms: number, count: number) => (count > 0 ? (ms / count).toFixed(2) : "–");
  const scene = SCENE_SPANS.map((span) => `${span} ${mean(split.ms[span], split.renders)}`);
  return (
    `${scene.join(", ")} ms per render of ${split.renders}; ` +
    `pixi ${mean(split.ms.pixi, split.draws)} ms per draw of ${split.draws}`
  );
}
