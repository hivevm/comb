// The spans of a frame's main-thread time (PERF-benchmark-splits-frame-time): the engine's calls of
// a render, the sync of each layer, and PixiJS's draw, each summed in milliseconds once the testing
// entry switches the timing on for a scene. Until then a span costs a branch on `on`.
import type { Renderer } from "pixi.js";

/** The spans of a frame, in the order the benchmark prints them. */
export const SPANS = [
  "engine",
  "moving",
  "nodes",
  "particles",
  "edges",
  "labels",
  "overlay",
  "pixi",
] as const;

export type SpanName = (typeof SPANS)[number];

/** What the spans summed: the milliseconds of each, the renders of the scene, and PixiJS's draws,
 *  each since the timing was switched on. */
export interface Split {
  ms: Record<SpanName, number>;
  renders: number;
  draws: number;
}

/** The sums of one scene's spans. */
export class Spans {
  /** Whether the spans are timed; switched on by the testing entry, never off. */
  on = false;
  private readonly ms: Record<SpanName, number> = Object.fromEntries(
    SPANS.map((name) => [name, 0]),
  ) as Record<SpanName, number>;
  private renders = 0;
  private draws = 0;

  /** The time a span begins at, read only while the spans are timed. */
  start(): number {
    return this.on ? performance.now() : 0;
  }

  /** Adds the time since `from`, which `start` gave, to the span `name`. */
  stop(name: SpanName, from: number): void {
    if (this.on) this.ms[name] += performance.now() - from;
  }

  /** Counts a render of the scene. */
  rendered(): void {
    if (this.on) this.renders += 1;
  }

  /** Times every draw of `renderer` as the span `pixi`, a draw within a draw as part of the
   *  outer one. */
  watch(renderer: Renderer): void {
    const render = renderer.render.bind(renderer);
    let depth = 0;
    renderer.render = ((...args: Parameters<typeof render>) => {
      if (!this.on || depth > 0) return render(...args);
      const from = performance.now();
      depth += 1;
      try {
        return render(...args);
      } finally {
        depth -= 1;
        this.ms.pixi += performance.now() - from;
        this.draws += 1;
      }
    }) as typeof renderer.render;
  }

  /** A copy of the sums. */
  read(): Split {
    return { ms: { ...this.ms }, renders: this.renders, draws: this.draws };
  }
}
