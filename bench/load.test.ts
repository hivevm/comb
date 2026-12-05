// The rows of a run's report for its load (PERF-benchmark-times-comb-creation).
import { expect, test } from "bun:test";
import { loadRows } from "./load";

test("the first frame is printed against Q-2's target, the time from createComb against none", () => {
  // Verifies: PERF-benchmark-times-comb-creation
  expect(loadRows({ firstFrameMs: 230, fromCreateMs: 1530 }, 1000)).toEqual([
    ["first frame (ms)", 230, 1000],
    ["from createComb (ms)", 1530, null],
  ]);
});
