import { afterEach, describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  baselineFile,
  baselineName,
  compare,
  contentOf,
  gestures,
  MARGIN,
  median,
  usable,
  type Run,
} from "./compare";
import { PARTS, type Reference } from "./reference";

const SWIFTSHADER =
  "ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero)), SwiftShader driver)";

// The CPU models GitHub's runners recorded, as bench/run.ts reads them; each names a runner kind.
const EPYC_7763 = "AMD EPYC 7763 64-Core Processor";
const XEON_8370C = "Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz";
/** A CPU model for the Dev Container runs below, that of today's Dev Container; the runs share
 *  it, and only that they share it decides. */
const DEV_CONTAINER = "13th Gen Intel(R) Core(TM) i7-13700";

/** The file name of each kind's baseline, as DEV-bun-vite-wasm-pack derives it, written out. */
const FILE: Record<string, string> = {
  [EPYC_7763]: "amd-epyc-7763-64-core-processor.json",
  [XEON_8370C]: "intel-r-xeon-r-platinum-8370c-cpu-2-80ghz.json",
  [DEV_CONTAINER]: "13th-gen-intel-r-core-tm-i7-13700.json",
};

/** A reference of 80 ms in each part. */
const REFERENCE: Reference = { ms: 240, js: 80, wasm: 80, gpu: 80 };

// Every fixture names the CPU model of a 7763, since a run is compared only with a baseline of the
// same kind; the tests of the kind give it another.
function run(firstFrameMs: number, p95: number, copies = 3334, reference = REFERENCE): Run {
  return {
    copies,
    cpu: EPYC_7763,
    gpu: SWIFTSHADER,
    reference,
    load: { nodes: copies * 15, firstFrameMs },
    drag: { p95 },
    pan: { p95 },
    zoom: { p95 },
    levels: { near: { pan: { p95 } }, middle: { pan: { p95 } } },
  };
}

/** The run without a reference, as one recorded before the reference existed. */
function bare(full: Run): Run {
  const copy = { ...full };
  delete copy.reference;
  return copy;
}

/** A run with the given numbers, in the order bench/run.ts prints them. */
function measured(reference: Reference, [first, drag, pan, zoom, near, middle]: number[]): Run {
  return {
    ...run(first!, drag!, 3334, reference),
    cpu: DEV_CONTAINER,
    pan: { p95: pan! },
    zoom: { p95: zoom! },
    levels: { near: { pan: { p95: near! } }, middle: { pan: { p95: middle! } } },
  };
}

// Two runs of the benchmark in the Dev Container, copied as input: on all 24 cores, and limited
// to 4 cores, a GitHub runner's size, with taskset.
const ALL_CORES = measured(
  { ms: 216.5, js: 79.0, wasm: 79.1, gpu: 58.4 },
  [186.2, 116.7, 100.1, 100.0, 100.0, 116.7],
);
const FOUR_CORES = measured(
  { ms: 467.0, js: 80.7, wasm: 82.4, gpu: 303.9 },
  [232.5, 200.1, 183.5, 183.3, 166.6, 116.7],
);

describe("compare", () => {
  test("numbers within the margin pass", () => {
    const verdict = compare(run(200 * (1 + MARGIN), 100), run(200, 100));
    expect(verdict).toMatchObject({ kind: "compared", regressions: [] });
  });

  test("a number beyond the margin is a regression that names it", () => {
    const slow = run(200, 100);
    slow.pan.p95 = 126;
    const verdict = compare(slow, run(200, 100));
    expect(verdict.kind).toBe("compared");
    if (verdict.kind !== "compared") return;
    expect(verdict.regressions).toEqual(["pan p95 (ms): 126.0 against 100.0 (+26 %)"]);
  });

  test("faster numbers pass", () => {
    expect(compare(run(100, 50), run(200, 100))).toMatchObject({ regressions: [] });
  });

  test("a run of another size is not compared", () => {
    const verdict = compare(run(200, 100, 100), run(200, 100));
    expect(verdict).toEqual({
      kind: "incomparable",
      reason:
        `the run is 1500 nodes (100 copies), headless, on ${SWIFTSHADER}, ` +
        `the baseline 50010 nodes (3334 copies), headless, on ${SWIFTSHADER}`,
    });
  });

  test("a number the baseline lacks is reported, not compared", () => {
    const old = run(200, 100);
    delete old.levels;
    const verdict = compare(run(200, 1000), old);
    if (verdict.kind !== "compared") throw new Error("not compared");
    expect(verdict.regressions).toHaveLength(3);
    expect(verdict.lines).toContain("pan near p95 (ms): 1000.0, no baseline");
  });

  test("a number that is not finite is a regression", () => {
    const broken = run(200, 100);
    broken.drag.p95 = Number.NaN;
    const verdict = compare(broken, run(200, 100));
    if (verdict.kind !== "compared") throw new Error("not compared");
    expect(verdict.regressions).toEqual([expect.stringContaining("drag p95 (ms): NaN")]);
  });

  test("a headed run is not compared with a headless baseline", () => {
    const headed = { ...run(200, 100), headed: true };
    expect(compare(headed, run(200, 100)).kind).toBe("incomparable");
  });

  test("a gesture cut short by the time budget is reported", () => {
    const short = run(200, 100);
    short.drag.truncated = true;
    const verdict = compare(short, run(200, 100));
    if (verdict.kind !== "compared") throw new Error("not compared");
    expect(verdict.lines).toContain("truncated by the time budget: drag");
  });

  test("a level pan cut short by the time budget is reported by its name", () => {
    const short = run(200, 100);
    short.levels!.near.pan.truncated = true;
    const verdict = compare(short, run(200, 100));
    if (verdict.kind !== "compared") throw new Error("not compared");
    expect(verdict.lines).toContain("truncated by the time budget: pan near");
  });
});

// Verifies: DEV-bun-vite-wasm-pack — the runner gate: a run whose reference differs from the
// baseline's by more than the margin in any part is refused; the numbers are compared raw.
describe("the runner gate", () => {
  test("a runner within the margin in every part is compared, raw, with each part reported", () => {
    // Each part 20 % slower; the numbers themselves unchanged, so nothing regresses.
    const slower = { ms: 288, js: 96, wasm: 96, gpu: 96 };
    const verdict = compare(run(200, 100, 3334, slower), run(200, 100));
    expect(verdict).toMatchObject({ kind: "compared", regressions: [] });
    if (verdict.kind !== "compared") return;
    expect(verdict.lines).toContain("reference WebGL2 (ms): 96.0 against 80.0 (x1.20)");
    expect(verdict.lines).toContain("reference sum (ms): 288.0 against 240.0 (x1.20)");
  });

  test("a runner of four cores is refused against a baseline of 24, naming WebGL2", () => {
    // WebGL2 303.9 against 58.4 is x5.20; JavaScript x1.02 and WebAssembly x1.04 lie within.
    const verdict = compare(FOUR_CORES, ALL_CORES);
    expect(verdict.kind).toBe("incomparable");
    if (verdict.kind !== "incomparable") return;
    expect(verdict.reason).toBe(
      "runner not comparable, its reference differs by more than 25 %: " +
        "reference WebGL2 (ms): 303.9 against 58.4 (x5.20)",
    );
    expect(verdict.lines).toContain("reference JavaScript (ms): 80.7 against 79.0 (x1.02)");
  });

  test("a faster runner is refused as well", () => {
    const faster = { ms: 196, js: 80, wasm: 80, gpu: 36 };
    expect(compare(run(200, 100, 3334, faster), run(200, 100))).toMatchObject({
      kind: "incomparable",
    });
  });

  test("a part that moved alone is refused though the sum stays within the margin", () => {
    // JavaScript x1.375, WebGL2 x0.69; the sum 245 against 240 is x1.02.
    const skewed = { ms: 245, js: 110, wasm: 80, gpu: 55 };
    const verdict = compare(run(200, 100, 3334, skewed), run(200, 100));
    expect(verdict.kind).toBe("incomparable");
    if (verdict.kind !== "incomparable") return;
    expect(verdict.reason).toContain("reference JavaScript (ms): 110.0 against 80.0 (x1.38)");
    expect(verdict.reason).toContain("reference WebGL2 (ms): 55.0 against 80.0 (x0.69)");
  });
});

// Verifies: DEV-bun-vite-wasm-pack — a run without a reference is refused against a baseline
// with one; a baseline without one is compared raw, and the gate reported as not checked.
describe("without a usable reference", () => {
  test("a reference is usable only when its sum and parts are positive and finite", () => {
    expect(usable(REFERENCE)).toBe(true);
    expect(usable(undefined)).toBe(false);
    expect(usable({ ...REFERENCE, ms: 0 })).toBe(false);
    expect(usable({ ...REFERENCE, ms: Number.NaN })).toBe(false);
    expect(usable({ ...REFERENCE, ms: -240 })).toBe(false);
    expect(usable({ ...REFERENCE, js: Number.POSITIVE_INFINITY })).toBe(false);
    expect(usable({ ...REFERENCE, gpu: 0 })).toBe(false);
  });

  test("a run without a reference is refused against a baseline with one", () => {
    expect(compare(bare(run(200, 100)), run(200, 100))).toEqual({
      kind: "incomparable",
      reason: "the run carries no usable reference",
      lines: [],
    });
    const unusable = run(200, 100, 3334, { ...REFERENCE, wasm: -1 });
    expect(compare(run(200, 100), unusable)).toMatchObject({
      reason: "the baseline's reference is unusable",
    });
    const broken = run(200, 100, 3334, { ...REFERENCE, ms: Number.NaN });
    expect(compare(broken, run(200, 100))).toMatchObject({ kind: "incomparable" });
  });

  test("against a baseline without a reference the numbers are compared raw, with a notice", () => {
    const verdict = compare(run(200, 126), bare(run(200, 100)));
    expect(verdict).toMatchObject({
      kind: "compared",
      notice: "no reference in the baseline; the runner gate is not checked",
    });
    if (verdict.kind !== "compared") return;
    expect(verdict.regressions).toHaveLength(5);
    expect(compare(bare(run(200, 100)), bare(run(200, 100)))).toMatchObject({
      notice: "no reference in the run or the baseline; the runner gate is not checked",
    });
  });

  test("the median keeps every part of the reference, and runs with and without one differ", () => {
    // Each part has a median of its own: JavaScript 80, WebAssembly 20, WebGL2 200, sum 300.
    const middle = median([
      run(200, 100, 3334, { ms: 380, js: 70, wasm: 10, gpu: 300 }),
      run(200, 100, 3334, { ms: 220, js: 90, wasm: 30, gpu: 100 }),
      run(200, 100, 3334, { ms: 300, js: 80, wasm: 20, gpu: 200 }),
    ]);
    if (typeof middle === "string") throw new Error(middle);
    expect(middle.reference).toEqual({ ms: 300, js: 80, wasm: 20, gpu: 200 });
    expect(median([run(200, 100), bare(run(200, 100))])).toBe(
      "the runs differ: 1 of 2 carry a reference",
    );
  });
});

describe("a number that is not finite in one run", () => {
  test("makes that part of the median reference unusable, and the run is refused", () => {
    const broken = run(200, 100, 3334, { ...REFERENCE, gpu: Number.NaN });
    const middle = median([broken, run(200, 100), run(200, 100)]);
    if (typeof middle === "string") throw new Error(middle);
    expect(middle.reference!.gpu).toBeNaN();
    expect(compare(middle, run(200, 100))).toMatchObject({
      kind: "incomparable",
      reason: "the run carries no usable reference",
    });
  });

  test("makes that number of the median a regression", () => {
    const broken = run(200, 100);
    broken.zoom.p95 = Number.NaN;
    const middle = median([broken, run(200, 100), run(200, 100)]);
    if (typeof middle === "string") throw new Error(middle);
    const verdict = compare(middle, run(200, 100));
    if (verdict.kind !== "compared") throw new Error("not compared");
    expect(verdict.regressions).toEqual([expect.stringContaining("zoom p95 (ms): NaN")]);
  });
});

let dir = "";

/** Runs bench/compare.ts in a directory of its own, on `runs` against `args`, with each of
 *  `baselines` saved under `baselines/` by its kind's file name, and `raw` files saved there as
 *  they are. */
async function command(
  baselines: Run[],
  runs: Run[],
  args = ["baselines"],
  raw: Record<string, string> = {},
) {
  dir = mkdtempSync(join(tmpdir(), "compare-"));
  mkdirSync(join(dir, "baselines"));
  for (const b of baselines) {
    writeFileSync(join(dir, "baselines", FILE[b.cpu!]!), JSON.stringify(b));
  }
  for (const [name, text] of Object.entries(raw)) writeFileSync(join(dir, "baselines", name), text);
  const paths = runs.map((r, i) => {
    writeFileSync(join(dir, `run-${i}.json`), JSON.stringify(r));
    return `run-${i}.json`;
  });
  const child = Bun.spawn(["bun", join(import.meta.dir, "compare.ts"), ...args, ...paths], {
    cwd: dir,
    stdout: "pipe",
    stderr: "pipe",
    env: { ...process.env, GITHUB_ACTIONS: "" },
  });
  const [out, err] = await Promise.all([
    new Response(child.stdout).text(),
    new Response(child.stderr).text(),
  ]);
  return { code: await child.exited, out, err };
}

afterEach(() => rmSync(dir, { recursive: true, force: true }));

describe("the command", () => {
  test("exits 0 with a notice against a baseline without a reference", async () => {
    const { code, out } = await command([bare(run(200, 100))], [run(210, 110)]);
    expect(code).toBe(0);
    expect(out).toContain("No reference in the baseline; the runner gate is not checked.");
  });

  test("exits 1 on a comparable runner when a number regressed, naming it", async () => {
    const slow = run(200, 100);
    slow.zoom.p95 = 130;
    const { code, err } = await command([run(200, 100)], [slow]);
    expect(code).toBe(1);
    expect(err).toContain(
      "Regressed by more than 25 %: zoom p95 (ms): 130.0 against 100.0 (+30 %)",
    );
  });

  test("exits 2 on a runner not comparable, with every part's ratio in the log", async () => {
    const { code, out, err } = await command([ALL_CORES], [FOUR_CORES]);
    expect(code).toBe(2);
    expect(err).toContain("Not compared: runner not comparable");
    expect(out).toContain("reference WebAssembly (ms): 82.4 against 79.1 (x1.04)");
  });

  test("writes the median with the CPU model and each gesture's p95, steps, and frames", async () => {
    const counted = (steps: number, frames: number) => {
      const r = run(200, 100);
      for (const [, gesture] of gestures(r)) Object.assign(gesture, { steps, frames });
      return r;
    };
    await command([run(200, 100)], [counted(35, 36), counted(40, 41), counted(37, 38)]);
    const written = JSON.parse(readFileSync(join(dir, "bench-results", "median.json"), "utf8"));
    expect(written.cpu).toBe(EPYC_7763);
    expect(written.drag).toEqual({ p95: 100, steps: 37, frames: 38, truncated: false });
    expect(written.levels.near.pan).toEqual({ p95: 100, steps: 37, frames: 38, truncated: false });
  });
});

// Verifies: DEV-bun-vite-wasm-pack — a run is compared only with the baseline of its runner
// kind, the CPU model it records; a run on a kind without a baseline, or naming no CPU model, is
// refused.
describe("the runner kind", () => {
  test("a run on another CPU model than the baseline's is refused, naming both", () => {
    const verdict = compare({ ...run(200, 100), cpu: XEON_8370C }, run(200, 100));
    expect(verdict).toEqual({
      kind: "incomparable",
      reason: `the run is on ${XEON_8370C}, the baseline on ${EPYC_7763}`,
    });
  });

  test("a run on the baseline's CPU model is compared by its numbers and the reference", () => {
    expect(compare(run(200, 100), run(200, 100))).toMatchObject({ kind: "compared" });
    const slower = { ms: 312, js: 104, wasm: 104, gpu: 104 };
    expect(compare(run(200, 100, 3334, slower), run(200, 100))).toMatchObject({
      kind: "incomparable",
      reason: expect.stringContaining("runner not comparable"),
    });
  });

  test("a run or a baseline that names no CPU model is refused", () => {
    const none = { ...run(200, 100), cpu: undefined };
    expect(compare(none, run(200, 100))).toMatchObject({
      reason: "the run names no CPU model",
    });
    expect(compare(run(200, 100), none)).toMatchObject({
      reason: "the baseline names no CPU model",
    });
  });

  test("runs on different CPU models have no median, and the median keeps the model", () => {
    expect(median([run(200, 100), { ...run(200, 100), cpu: XEON_8370C }])).toBe(
      `the runs differ: on ${EPYC_7763} and on ${XEON_8370C}`,
    );
    expect(median([run(200, 100), { ...run(200, 100), cpu: undefined }])).toBe(
      `the runs differ: on ${EPYC_7763} and on no CPU model`,
    );
    expect(median([run(200, 100), run(200, 100)])).toMatchObject({ cpu: EPYC_7763 });
  });

  test("a kind's file name is its CPU model in lower case, hyphens for the rest", () => {
    expect(baselineName(EPYC_7763)).toBe("amd-epyc-7763-64-core-processor");
    expect(baselineName(XEON_8370C)).toBe("intel-r-xeon-r-platinum-8370c-cpu-2-80ghz");
  });

  test("a CPU model that starts and ends with a character other than a letter or digit names a file of none at either end", () => {
    // Verifies: DEV-bun-vite-wasm-pack
    expect(baselineName(" (Intel) Core i7 @ 3.6GHz ")).toBe("intel-core-i7-3-6ghz");
    expect(baselineName("--AMD Ryzen 9--")).toBe("amd-ryzen-9");
  });

  test("two CPU models of one file name are told apart by the name the baseline records", () => {
    const lookalike = "AMD EPYC 7763 64 Core Processor";
    expect(baselineName(lookalike)).toBe(baselineName(EPYC_7763));
    expect(compare({ ...run(200, 100), cpu: lookalike }, run(200, 100))).toMatchObject({
      kind: "incomparable",
      reason: `the run is on ${lookalike}, the baseline on ${EPYC_7763}`,
    });
  });
});

// Verifies: DEV-bun-vite-wasm-pack — the command picks the baseline of the runs' kind from
// bench/baselines and refuses a kind without one, or runs that name no CPU model, naming the kinds
// with a baseline.
describe("the command, by runner kind", () => {
  test("picks the baseline of the runs' kind from the directory", async () => {
    const xeon = { ...run(400, 200), cpu: XEON_8370C };
    const { code, out } = await command(
      [run(200, 100), xeon],
      [{ ...run(400, 200), cpu: XEON_8370C }],
    );
    expect(code).toBe(0);
    expect(out).toContain("against baselines/intel-r-xeon-r-platinum-8370c-cpu-2-80ghz.json");
  });

  test("exits 3 on a kind without a baseline, naming it, the kinds with one, and its file", async () => {
    const { code, err } = await command([run(200, 100)], [{ ...run(200, 100), cpu: XEON_8370C }]);
    expect(code).toBe(3);
    expect(err).toContain(`no baseline of the kind ${XEON_8370C}`);
    expect(err).toContain(`kinds with a baseline: ${EPYC_7763}`);
    expect(err).toContain("saved as baselines/intel-r-xeon-r-platinum-8370c-cpu-2-80ghz.json");
  });

  test("exits 2 on runs that name no CPU model, naming the kinds with a baseline", async () => {
    const { code, err } = await command([run(200, 100)], [{ ...run(200, 100), cpu: undefined }]);
    expect(code).toBe(2);
    expect(err).toContain("the runs name no CPU model");
    expect(err).toContain(`kinds with a baseline: ${EPYC_7763}`);
  });

  test("exits 2 when no baseline is at the path given", async () => {
    const { code, err } = await command([], [run(200, 100)], ["missing"]);
    expect(code).toBe(2);
    expect(err).toContain("Not compared: no baseline at missing");
  });

  test("given one baseline file, compares only a run of the CPU model it names", async () => {
    const file = ["baselines/amd-epyc-7763-64-core-processor.json"];
    expect((await command([run(200, 100)], [run(200, 100)], file)).code).toBe(0);
    rmSync(dir, { recursive: true, force: true });
    const other = await command([run(200, 100)], [{ ...run(200, 100), cpu: XEON_8370C }], file);
    expect(other.code).toBe(2);
    expect(other.err).toContain(`the run is on ${XEON_8370C}, the baseline on ${EPYC_7763}`);
  });

  test("exits 2 on a baseline in the directory not JSON or not under its kind's name", async () => {
    const broken = await command([run(200, 100)], [run(200, 100)], ["baselines"], {
      "x.json": "{",
    });
    expect(broken.code).toBe(2);
    expect(broken.err).toContain("the baseline baselines/x.json is not JSON");
    const misnamed = await command([], [run(200, 100)], ["baselines"], {
      "x.json": JSON.stringify(run(200, 100)),
    });
    expect(misnamed.code).toBe(2);
    expect(misnamed.err).toContain(
      `the baseline baselines/x.json names ${EPYC_7763}, ` +
        "whose file is amd-epyc-7763-64-core-processor.json",
    );
  });
});

// Verifies: DEV-bun-vite-wasm-pack — each kind's baseline is a file of its own, named by its
// CPU model.
describe("bench/baselines", () => {
  test("each recorded baseline names the CPU model its file name derives from", () => {
    const recorded = join(import.meta.dir, "baselines");
    const files = readdirSync(recorded).filter((f) => f.endsWith(".json"));
    expect(files).toContain("amd-epyc-7763-64-core-processor.json");
    for (const f of files) {
      const baseline = JSON.parse(readFileSync(join(recorded, f), "utf8")) as Run;
      expect(baselineFile(baseline)).toBe(f);
    }
  });
});

describe("median", () => {
  test("every number is the median over the runs, so one slow run does not regress", () => {
    const runs = [run(200, 100), run(900, 150), run(210, 116.7)];
    const middle = median(runs);
    if (typeof middle === "string") throw new Error(middle);
    expect(middle.load.firstFrameMs).toBe(210);
    expect(middle.pan.p95).toBe(116.7);
    expect(compare(middle, run(200, 100))).toMatchObject({ regressions: [] });
  });

  test("runs of different sizes have no median", () => {
    expect(median([run(200, 100), run(200, 100, 100)])).toContain("the runs differ");
    expect(median([])).toBe("no run");
  });

  test("runs and baselines of different GPUs are not compared, and both are named", () => {
    const laptop = { ...run(200, 100), gpu: "ANGLE (Intel, Iris Xe)" };
    const verdict = compare(laptop, run(200, 100));
    expect(verdict.kind).toBe("incomparable");
    if (verdict.kind !== "incomparable") return;
    expect(verdict.reason).toContain("Iris Xe");
    expect(verdict.reason).toContain("SwiftShader");
  });

  test("a run or a baseline that names no GPU is refused", () => {
    const unknown = { ...run(200, 100), gpu: "unknown" };
    const none = { ...run(200, 100), gpu: undefined };
    expect(compare(unknown, run(200, 100))).toMatchObject({ kind: "incomparable" });
    expect(compare(run(200, 100), none)).toMatchObject({ kind: "incomparable" });
    expect(median([run(200, 100), unknown])).toBe("a run names no GPU (unknown)");
  });
});

describe("the parts of the reference", () => {
  test("usable and the median take every part the reference lists", () => {
    // Verifies: DEV-bun-vite-wasm-pack
    for (const [, key] of PARTS) {
      expect(usable({ ...REFERENCE, [key]: Number.NaN })).toBe(false);
      expect(usable({ ...REFERENCE, [key]: 0 })).toBe(false);
    }
    expect(usable(REFERENCE)).toBe(true);
    // Three runs whose parts differ part by part: the median holds each part's middle value.
    const parts = (n: number) =>
      Object.fromEntries(PARTS.map(([, key], i) => [key, n * 10 + i])) as unknown as Reference;
    const result = median([
      run(300, 100, 3334, parts(1)),
      run(300, 100, 3334, parts(3)),
      run(300, 100, 3334, parts(2)),
    ]);
    expect(typeof result).not.toBe("string");
    expect((result as Run).reference).toEqual(parts(2));
  });
});

describe("the edit gesture", () => {
  test("a baseline without it reports the run's edits unjudged, and judges the others", () => {
    // Verifies: DEV-bun-vite-wasm-pack, ARCH-engine-edits-nested-graph
    const verdict = compare({ ...run(200, 100), edit: { p95: 900 } }, run(200, 100));
    expect(verdict).toMatchObject({ kind: "compared", regressions: [] });
    expect((verdict as { lines: string[] }).lines).toContain("edit p95 (ms): 900.0, no baseline");
    const slower = compare({ ...run(200, 200), edit: { p95: 900 } }, run(200, 100));
    expect((slower as { regressions: string[] }).regressions).toContain(
      "drag p95 (ms): 200.0 against 100.0 (+100 %)",
    );
  });

  test("a baseline with it judges the run's edits as the other gestures", () => {
    // Verifies: DEV-bun-vite-wasm-pack, ARCH-engine-edits-nested-graph
    const verdict = compare(
      { ...run(200, 100), edit: { p95: 200 } },
      { ...run(200, 100), edit: { p95: 100 } },
    );
    expect((verdict as { regressions: string[] }).regressions).toEqual([
      "edit p95 (ms): 200.0 against 100.0 (+100 %)",
    ]);
    // The median keeps the gesture only where every run has it.
    expect(median([{ ...run(200, 100), edit: { p95: 50 } }, run(200, 100)])).not.toHaveProperty(
      "edit",
    );
    expect(
      median([
        { ...run(200, 100), edit: { p95: 50 } },
        { ...run(200, 100), edit: { p95: 70 } },
      ]),
    ).toMatchObject({ edit: { p95: 60 } });
  });
});

/** `run` with every gesture timed at every level of detail, each at `p95`, as at 50,010 nodes,
 *  whose fitted view draws far: its gestures are far's, and far adds the zoom alone; or, where
 *  `small`, as a graph whose fitted view is nearer, every gesture at far as well. */
function everyLevel(base: Run, p95: number, small = false): Run {
  const at = () => ({ drag: { p95 }, pan: { p95 }, zoom: { p95 }, edit: { p95 } });
  const far = small ? at() : { zoom: { p95 } };
  return { ...base, edit: { p95 }, levels: { near: at(), middle: at(), far } };
}

/** The content of the example's metric tree at 3,334 copies, as it counts it. */
const CONTENT = {
  nodes: { bet: 6668, epic: 16670, "input-metric": 13336, "north-star": 3334, kpi: 10002 },
  elements: {
    action: 50010,
    badge: 23338,
    icon: 50010,
    metric: 53344,
    progress: 16670,
    text: 100020,
  },
};

describe("the gestures at each level of detail", () => {
  test("are named by gesture and level, after those at the view the example opens with", () => {
    // Verifies: DEV-bun-vite-wasm-pack, REN-virtualized-nested-scene
    const each = (level: string) =>
      ["drag", "pan", "zoom", "edit"].map((gesture) => `${gesture} ${level}`);
    expect(gestures(everyLevel(run(200, 100), 100)).map(([name]) => name)).toEqual([
      "drag",
      "pan",
      "zoom",
      "edit",
      ...each("near"),
      ...each("middle"),
      "zoom far",
    ]);
    expect(gestures(everyLevel(run(200, 100), 100, true)).map(([name]) => name)).toEqual([
      "drag",
      "pan",
      "zoom",
      "edit",
      ...each("near"),
      ...each("middle"),
      ...each("far"),
    ]);
  });

  test("a gesture the baseline lacks is reported as new, never as a regression", () => {
    // Verifies: DEV-bun-vite-wasm-pack
    const verdict = compare(everyLevel(run(200, 100), 1000), run(200, 1000));
    expect(verdict).toMatchObject({ kind: "compared", regressions: [] });
    const { lines } = verdict as { lines: string[] };
    expect(lines).toContain("zoom far p95 (ms): 1000.0, no baseline");
    expect(lines).toContain(
      "new, not in the baseline: edit, drag near, zoom near, edit near, drag middle, " +
        "zoom middle, edit middle, zoom far",
    );
    // The gestures the baseline has are judged as before.
    const slower = compare(everyLevel(run(200, 1300), 1300), run(200, 1000));
    expect((slower as { regressions: string[] }).regressions).toHaveLength(5);
    // Against a baseline that has them, none is new and each is judged.
    const judged = compare(everyLevel(run(200, 100), 130), everyLevel(run(200, 100), 100));
    // The edits, four gestures at near and at middle each, and the zoom at far.
    expect((judged as { regressions: string[] }).regressions).toHaveLength(10);
    expect((judged as { lines: string[] }).lines.join("\n")).not.toContain("new, not in");
  });

  test("a run of the full content compares with each kind's baseline as recorded", async () => {
    // Verifies: DEV-bun-vite-wasm-pack — a baseline recorded with the gestures at each level
    // judges them all, and one recorded before them reports them as new.
    const baselines = join(import.meta.dir, "baselines");
    for (const name of readdirSync(baselines)) {
      const baseline = (await Bun.file(join(baselines, name)).json()) as Run;
      const current = everyLevel({ ...baseline, load: { ...baseline.load, content: CONTENT } }, 1);
      // Every gesture of the baseline is timed again, under its own name.
      const names = gestures(current).map(([gesture]) => gesture);
      for (const [gesture] of gestures(baseline)) expect(names).toContain(gesture);
      const verdict = compare(current, baseline);
      expect({ name, kind: verdict.kind }).toEqual({ name, kind: "compared" });
      const { lines } = verdict as { lines: string[] };
      const isNew = lines.find((line) => line.startsWith("new, not in the baseline:"));
      if (baseline.levels?.near?.drag) expect({ name, isNew }).toEqual({ name, isNew: undefined });
      else expect(isNew).toContain("drag near");
    }
  });
});

describe("the median of the gestures at each level", () => {
  test("the median keeps a level and a gesture at it only where every run timed it", () => {
    // Verifies: DEV-bun-vite-wasm-pack
    const full = everyLevel(run(200, 100), 50);
    const other = everyLevel(run(200, 100), 70);
    const result = median([full, other]) as Run;
    expect(result.levels!.far!.zoom).toMatchObject({ p95: 60 });
    expect(result.levels!.near.drag).toMatchObject({ p95: 60 });
    const lacking = everyLevel(run(200, 100), 70);
    delete lacking.levels!.far;
    delete lacking.levels!.near.drag;
    const kept = median([full, lacking]) as Run;
    expect(kept.levels!.far).toBeUndefined();
    expect(kept.levels!.near.drag).toBeUndefined();
    expect(kept.levels!.near.pan).toMatchObject({ p95: 60 });
  });
});

describe("the content a run loaded", () => {
  test("is named, kept in the median, and decides no comparison", () => {
    // Verifies: DEV-bun-vite-wasm-pack
    const loaded = (content = CONTENT): Run => {
      const r = run(200, 100);
      return { ...r, load: { ...r.load, content } };
    };
    expect(contentOf(CONTENT)).toBe(
      "6668 bet, 16670 epic, 13336 input-metric, 3334 north-star, 10002 kpi; " +
        "50010 action, 23338 badge, 50010 icon, 53344 metric, 16670 progress, 100020 text",
    );
    expect((median([loaded(), loaded()]) as Run).load.content).toEqual(CONTENT);
    expect(compare(loaded(), loaded())).toMatchObject({ kind: "compared", regressions: [] });
    // A baseline recorded before the content was named is compared as before.
    expect(compare(loaded(), run(200, 100))).toMatchObject({ kind: "compared", regressions: [] });
  });
});

describe("benchmark comparison of the browser and the CPU a run measured with", () => {
  test("the median of attached, slowed runs keeps both, so that a baseline taken from it compares", () => {
    // Verifies: PERF-benchmark-drives-host-chrome, PERF-benchmark-slows-page-cpu
    const slowed = {
      ...run(200, 100),
      headed: true,
      attached: true,
      browser: "156",
      cpuThrottle: 2,
    };
    const middle = median([slowed, { ...slowed }, { ...slowed }]);
    if (typeof middle === "string") throw new Error(middle);
    expect(middle).toMatchObject({ attached: true, browser: "156", cpuThrottle: 2 });
    expect(compare(slowed, middle).kind).toBe("compared");
  });

  test("a run of an attached browser is not compared with a baseline of a launched one", () => {
    // Verifies: PERF-benchmark-drives-host-chrome
    const attached = { ...run(200, 100), headed: true, attached: true };
    const verdict = compare(attached, { ...run(200, 100), headed: true });
    expect(verdict).toMatchObject({
      kind: "incomparable",
      reason: expect.stringContaining(`on ${SWIFTSHADER}, attached, the baseline`),
    });
    expect(compare(attached, { ...attached }).kind).toBe("compared");
  });

  test("runs of an attached browser that differ only in its version compare and median together", () => {
    // Verifies: PERF-benchmark-drives-host-chrome — the version is recorded, and decides neither a
    // comparison nor a median.
    const older = { ...run(200, 100), headed: true, attached: true, browser: "155" };
    const newer = { ...older, browser: "156" };
    expect(compare(newer, older)).toMatchObject({ kind: "compared", regressions: [] });
    const middle = median([older, newer, { ...newer }]);
    if (typeof middle === "string") throw new Error(middle);
    expect(middle).toMatchObject({ attached: true });
    expect(compare(newer, middle).kind).toBe("compared");
  });

  test("a run of a CPU slowed by another factor than the baseline's is not compared", () => {
    // Verifies: PERF-benchmark-slows-page-cpu
    const slowed = { ...run(200, 100), cpuThrottle: 2 };
    const verdict = compare(slowed, run(200, 100));
    expect(verdict).toMatchObject({
      kind: "incomparable",
      reason: expect.stringContaining("the CPU slowed 2 times, the baseline"),
    });
    // A factor of 1 is no factor: a run recorded before the option compares with it.
    expect(compare({ ...run(200, 100), cpuThrottle: 1 }, run(200, 100)).kind).toBe("compared");
    expect(compare(slowed, { ...run(200, 100), cpuThrottle: 2 }).kind).toBe("compared");
  });
});

/** The file of the shaped graph's baseline on the kind of the fixtures. */
const SHAPED_FILE = "amd-epyc-7763-64-core-processor.shaped.json";

/** A run of the shaped graph, slower than the metric tree's `run`, so that a comparison with the
 *  metric tree's baseline would regress. */
const shaped = (firstFrameMs = 400, p95 = 200): Run => ({
  ...run(firstFrameMs, p95),
  graph: "shaped",
});

// Verifies: PERF-benchmark-measures-named-graph — a run names the graph it measured, the metric
// tree where it names none, and is compared only with the baseline of its kind and graph:
// bench/baselines/<kind>.json for the metric tree, bench/baselines/<kind>.shaped.json for the
// shaped graph.
describe("the graph a run measured", () => {
  test("names a baseline's file by its kind and graph", () => {
    expect(baselineFile(run(200, 100))).toBe("amd-epyc-7763-64-core-processor.json");
    expect(baselineFile({ ...run(200, 100), graph: "metric-tree" })).toBe(
      "amd-epyc-7763-64-core-processor.json",
    );
    expect(baselineFile(shaped())).toBe(SHAPED_FILE);
  });

  test("a run of another graph than the baseline's is refused, naming both", () => {
    expect(compare(shaped(), run(400, 200))).toEqual({
      kind: "incomparable",
      reason: "the run is of the graph shaped, the baseline of the graph metric-tree",
    });
    expect(compare(run(400, 200), shaped())).toEqual({
      kind: "incomparable",
      reason: "the run is of the graph metric-tree, the baseline of the graph shaped",
    });
    // A run that names no graph is of the metric tree, as every run recorded before.
    expect(compare(run(200, 100), { ...run(200, 100), graph: "metric-tree" }).kind).toBe(
      "compared",
    );
    expect(compare(shaped(), shaped())).toMatchObject({ kind: "compared", regressions: [] });
  });

  test("runs of different graphs have no median, and the median keeps the graph", () => {
    expect(median([run(200, 100), shaped(), run(200, 100)])).toBe(
      "the runs differ: of the graph metric-tree and of the graph shaped",
    );
    const middle = median([shaped(), shaped(), shaped()]);
    if (typeof middle === "string") throw new Error(middle);
    expect(middle.graph).toBe("shaped");
    expect(compare(shaped(), middle).kind).toBe("compared");
  });
});

// Verifies: PERF-benchmark-measures-named-graph — the command picks the baseline of the runs' kind
// and graph, and refuses a graph without one on the kind, naming the file it would be saved as.
describe("the command, by graph", () => {
  test("the command compares each graph's runs with the baseline of their kind and graph", async () => {
    const both = { [SHAPED_FILE]: JSON.stringify(shaped()) };
    const ofShaped = await command([run(200, 100)], [shaped(), shaped()], ["baselines"], both);
    expect(ofShaped.code).toBe(0);
    expect(ofShaped.out).toContain(`against baselines/${SHAPED_FILE}`);
    const written = JSON.parse(
      readFileSync(join(dir, "bench-results", "median.shaped.json"), "utf8"),
    ) as Run;
    expect(written.graph).toBe("shaped");
    rmSync(dir, { recursive: true, force: true });
    const ofTree = await command([run(200, 100)], [run(200, 100)], ["baselines"], both);
    expect(ofTree.code).toBe(0);
    expect(ofTree.out).toContain("against baselines/amd-epyc-7763-64-core-processor.json");
  });

  test("exits 3 on a graph without a baseline on its kind, naming the file it would be saved as", async () => {
    // Verifies: PERF-benchmark-measures-named-graph — a code of its own, by which the workflow
    // tells a missing baseline of the shaped graph from a refusal or a regression.
    const { code, err } = await command([run(200, 100)], [shaped()]);
    expect(code).toBe(3);
    expect(err).toContain(`no baseline of the kind ${EPYC_7763} and the graph shaped`);
    expect(err).toContain(`saved as baselines/${SHAPED_FILE}`);
    const other = { ...shaped(), cpu: XEON_8370C };
    rmSync(dir, { recursive: true, force: true });
    const elsewhere = await command([run(200, 100)], [other], ["baselines"], {
      [SHAPED_FILE]: JSON.stringify(shaped()),
    });
    expect(elsewhere.code).toBe(3);
    expect(elsewhere.err).toContain(
      `kinds with a baseline: ${EPYC_7763}; ${EPYC_7763} (of the graph shaped)`,
    );
  });

  test("exits 2 on runs of different graphs", async () => {
    const { code, err } = await command([run(200, 100)], [run(200, 100), shaped()]);
    expect(code).toBe(2);
    expect(err).toContain("Not compared: the runs differ: of the graph metric-tree and of the");
  });

  test("exits 2 on a baseline in the directory under another graph's file name", async () => {
    const misnamed = await command([], [run(200, 100)], ["baselines"], {
      "amd-epyc-7763-64-core-processor.json": JSON.stringify(shaped()),
    });
    expect(misnamed.code).toBe(2);
    expect(misnamed.err).toContain(
      `the baseline baselines/amd-epyc-7763-64-core-processor.json names ${EPYC_7763} ` +
        `and the graph shaped, whose file is ${SHAPED_FILE}`,
    );
  });
});

// Verifies: PERF-benchmark-measures-named-graph — the default graph is omitted where a run recorded
// before it names none: in the median and its file, and in a refusal.
describe("the command, of the default graph", () => {
  test("the metric tree's median names no graph and is median.json, its refusal no graph", async () => {
    const named = { ...run(200, 100), graph: "metric-tree" as const };
    const { code, err } = await command([], [named, run(200, 100)]);
    expect(code).toBe(3);
    expect(err).toContain(
      `Not compared: no baseline of the kind ${EPYC_7763} in baselines; kinds with a baseline: ` +
        `none. A baseline of this kind is saved as baselines/${FILE[EPYC_7763]}.`,
    );
    expect(readdirSync(join(dir, "bench-results"))).toEqual(["median.json"]);
    const written = JSON.parse(readFileSync(join(dir, "bench-results", "median.json"), "utf8"));
    expect(Object.keys(written)[0]).toBe("copies");
    expect(written).not.toHaveProperty("graph");
    rmSync(dir, { recursive: true, force: true });
    const listed = await command([run(200, 100)], [{ ...shaped(), cpu: XEON_8370C }]);
    expect(listed.err).toContain(`kinds with a baseline: ${EPYC_7763}. A baseline`);
  });
});

describe("the time from createComb", () => {
  /** `full` with the time from `createComb` to its first frame. */
  const created = (full: Run, fromCreateMs: number): Run => ({
    ...full,
    load: { ...full.load, fromCreateMs },
  });

  test("beyond the margin of its baseline it is a regression that names it", () => {
    // Verifies: PERF-benchmark-times-comb-creation, PERF-load-time-counts-comb-creation
    const verdict = compare(created(run(200, 100), 1260), created(run(200, 100), 1000));
    expect(verdict).toMatchObject({
      kind: "compared",
      regressions: ["from createComb (ms): 1260.0 against 1000.0 (+26 %)"],
    });
  });

  test("it is judged by the margin of its baseline alone, whatever its size", () => {
    // Verifies: PERF-benchmark-times-comb-creation, PERF-load-time-counts-comb-creation
    // 5 s, five times Q-2's target, within the margin of a baseline of 4.5 s.
    const verdict = compare(created(run(200, 100), 5000), created(run(200, 100), 4500));
    expect(verdict).toMatchObject({ kind: "compared", regressions: [] });
  });

  test("a baseline taken before it was timed reports it unjudged", () => {
    // Verifies: PERF-benchmark-times-comb-creation, PERF-load-time-counts-comb-creation
    const verdict = compare(created(run(200, 100), 9000), run(200, 100));
    expect(verdict.kind).toBe("compared");
    if (verdict.kind !== "compared") return;
    expect(verdict.regressions).toEqual([]);
    expect(verdict.lines).toContain("from createComb (ms): 9000.0, no baseline");
  });

  test("the median keeps it only where every run has it", () => {
    // Verifies: PERF-benchmark-times-comb-creation, PERF-load-time-counts-comb-creation
    const timed = [900, 1000, 1100].map((ms) => created(run(200, 100), ms));
    const all = median(timed);
    const some = median([...timed.slice(1), run(200, 100)]);
    if (typeof all === "string" || typeof some === "string") throw new Error("no median");
    expect(all.load.fromCreateMs).toBe(1000);
    expect(some.load.fromCreateMs).toBeUndefined();
  });
});
