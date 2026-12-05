// The rows of a run's report for its load (PERF-benchmark-times-comb-creation).

/** A row of the report: its name, its value, and the target it is printed against, or none. */
export type LoadRow = [name: string, value: number, target: number | null];

/** The load's rows: the first frame against `firstFrameTarget`, Q-2's, and the time from the call
 *  of `createComb` to that frame against no target, since only the kind's baseline judges it. */
export function loadRows(
  load: { firstFrameMs: number; fromCreateMs: number },
  firstFrameTarget: number,
): LoadRow[] {
  return [
    ["first frame (ms)", load.firstFrameMs, firstFrameTarget],
    ["from createComb (ms)", load.fromCreateMs, null],
  ];
}
