// The rows of a run's report for its load (PERF-load-time-counts-comb-creation).
import { expect, test } from "bun:test";
import { loadRows } from "./load";

test("the time from createComb is printed against Q-2's target, the first frame against none", () => {
  // Verifies: PERF-load-time-counts-comb-creation
  expect(loadRows({ firstFrameMs: 230, fromCreateMs: 1530 }, 1000)).toEqual([
    ["first frame (ms)", 230, null],
    ["from createComb (ms)", 1530, 1000],
  ]);
});
