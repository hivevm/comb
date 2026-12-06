// The rows of a run's report for its load (PERF-load-time-counts-comb-creation).

/** A row of the report: its name, its value, and the target it is printed against, or none. */
export type LoadRow = [name: string, value: number, target: number | null];

/** The load's rows: the first frame against no target, since only the kind's baseline judges it,
 *  and the time from the call of `createComb` to that frame against `target`, Q-2's. */
export function loadRows(
  load: { firstFrameMs: number; fromCreateMs: number },
  target: number,
): LoadRow[] {
  return [
    ["first frame (ms)", load.firstFrameMs, null],
    ["from createComb (ms)", load.fromCreateMs, target],
  ];
}
