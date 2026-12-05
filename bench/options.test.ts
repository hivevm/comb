// The options a benchmark run takes from its environment (PERF-benchmark-drives-host-chrome,
// PERF-benchmark-slows-page-cpu, PERF-benchmark-measures-named-graph).
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript";
import {
  addressed,
  browserFor,
  cpuThrottleFor,
  graphFor,
  graphKept,
  graphNamed,
  graphNote,
  graphPhrase,
  graphQuery,
  graphSuffix,
  ofTheGraph,
} from "./options";

test("without BENCH_CDP the run launches Chromium, and with it attaches to the address it gives", () => {
  // Verifies: PERF-benchmark-drives-host-chrome
  expect(browserFor({})).toEqual({ kind: "launch" });
  expect(browserFor({ BENCH_CDP: "" })).toEqual({ kind: "launch" });
  expect(browserFor({ BENCH_CDP: "http://host.docker.internal:9223/" })).toEqual({
    kind: "attach",
    endpoint: "http://host.docker.internal:9223",
  });
});

test("the address attached to names the host by its IP address, which Chrome's debugging port requires", async () => {
  // Verifies: PERF-benchmark-drives-host-chrome
  const asked: string[] = [];
  const lookup = async (host: string) => {
    asked.push(host);
    return host === "v6.example"
      ? { address: "fd00::1", family: 6 }
      : { address: "172.17.0.1", family: 4 };
  };
  expect(await addressed("http://host.docker.internal:9223", lookup)).toBe(
    "http://172.17.0.1:9223",
  );
  expect(await addressed("http://v6.example:9223", lookup)).toBe("http://[fd00::1]:9223");
  expect(asked).toEqual(["host.docker.internal", "v6.example"]);
  // An address, and localhost, which Chrome takes as it is, are not looked up.
  for (const as of ["http://172.17.0.1:9223", "http://[::1]:9223", "http://localhost:9222"])
    expect(await addressed(as, lookup)).toBe(as);
  expect(asked).toHaveLength(2);
});

test("BENCH_CDP that is not the http address of a host and port is refused", () => {
  // Verifies: PERF-benchmark-drives-host-chrome
  for (const value of ["host.docker.internal:9223", "ws://localhost:9222", "http://localhost", "x"])
    expect(() => browserFor({ BENCH_CDP: value })).toThrow("BENCH_CDP");
});

test("BENCH_CPU_THROTTLE slows by its factor, 1 without it, and refuses one below 1 or not finite", () => {
  // Verifies: PERF-benchmark-slows-page-cpu
  expect(cpuThrottleFor({})).toBe(1);
  expect(cpuThrottleFor({ BENCH_CPU_THROTTLE: "2" })).toBe(2);
  expect(cpuThrottleFor({ BENCH_CPU_THROTTLE: "1.5" })).toBe(1.5);
  for (const value of ["0.5", "0", "-2", "Infinity", "NaN", "fast"])
    expect(() => cpuThrottleFor({ BENCH_CPU_THROTTLE: value })).toThrow("BENCH_CPU_THROTTLE");
});

test("BENCH_GRAPH names the graph the run measures, the metric tree without it, and refuses another", () => {
  // Verifies: PERF-benchmark-measures-named-graph
  expect(graphFor({})).toBe("metric-tree");
  expect(graphFor({ BENCH_GRAPH: "" })).toBe("metric-tree");
  expect(graphFor({ BENCH_GRAPH: "metric-tree" })).toBe("metric-tree");
  expect(graphFor({ BENCH_GRAPH: "shaped" })).toBe("shaped");
  for (const value of ["Shaped", "uml", "shaped ", "metric"])
    expect(() => graphFor({ BENCH_GRAPH: value })).toThrow("BENCH_GRAPH");
});

test("the default graph is named in bench/options.ts alone, of the benchmark's sources", () => {
  // Verifies: PERF-benchmark-measures-named-graph
  const naming = readdirSync(import.meta.dir)
    .filter((file) => file.endsWith(".ts") && !file.endsWith(".test.ts"))
    .filter((file) => readFileSync(join(import.meta.dir, file), "utf8").includes('"metric-tree"'));
  expect(naming).toEqual(["options.ts"]);
});

test("each derivation of the default graph omits it, and names another graph", () => {
  // Verifies: PERF-benchmark-measures-named-graph
  expect(graphNamed(undefined)).toBe("metric-tree");
  expect(graphNamed("metric-tree")).toBe("metric-tree");
  expect(graphNamed("shaped")).toBe("shaped");
  expect(graphSuffix("metric-tree")).toBe("");
  expect(graphSuffix("shaped")).toBe(".shaped");
  expect(graphPhrase("metric-tree")).toBe("");
  expect(graphPhrase("shaped")).toBe(" and the graph shaped");
  expect(ofTheGraph("metric-tree")).toBe("of the graph metric-tree");
  expect(graphNote("metric-tree")).toBe("");
  expect(graphNote("shaped")).toBe(" (of the graph shaped)");
  expect(graphKept("metric-tree")).toEqual({});
  expect(graphKept("shaped")).toEqual({ graph: "shaped" });
  expect(graphQuery("metric-tree")).toBe("");
  expect(graphQuery("shaped")).toBe("&graph=shaped");
});

test("the default graph is compared with a graph in bench/options.ts alone", () => {
  // Verifies: PERF-benchmark-measures-named-graph
  const comparing = readdirSync(import.meta.dir)
    .filter((file) => file.endsWith(".ts") && !file.endsWith(".test.ts"))
    .filter((file) => readFileSync(join(import.meta.dir, file), "utf8").includes("DEFAULT_GRAPH"));
  expect(comparing).toEqual(["options.ts"]);
});

test("the header of bench/run.ts lists each variable in one column, its ADR on a line beneath", () => {
  // Verifies: PERF-benchmark-measures-named-graph
  const header = readFileSync(join(import.meta.dir, "run.ts"), "utf8").split("\n");
  const list = header.slice(
    header.findIndex((line) => line.startsWith("//   bun run bench")),
    header.findIndex((line) => !line.startsWith("//")),
  );
  const column = list[0]!.search(/(?<=bench\s+)\S/);
  const indent = `//${" ".repeat(column - 2)}`;
  for (const variable of ["BENCH_CDP", "BENCH_CPU_THROTTLE", "BENCH_GRAPH"]) {
    const at = list.findIndex((line) => line.startsWith(`//   ${variable}=`));
    expect(at).toBeGreaterThan(0);
    // A description on the variable's own line begins in the column of the others.
    const text = list[at]!.search(/(?<=^\/\/ {3}\S+ +)\S/);
    if (text !== -1) expect(text).toBe(column);
    const lines = list.slice(at + 1);
    const end = lines.findIndex((line) => !line.startsWith(indent));
    const described = end === -1 ? lines : lines.slice(0, end);
    // Its ADR stands alone on the last line beneath it, in the same column.
    expect(described.at(-1)).toMatch(new RegExp(`^${indent}\\([A-Z]+-[a-z-]+\\)$`));
  }
  // No line of the list carries a variable after the text of another.
  for (const line of list) expect(line.indexOf("BENCH_", 6)).toBe(-1);
});

/** The errors `tsc` reports in bench/run.ts, bench/options.ts read as `edit` changes it. */
function runErrors(edit: (options: string) => string): string[] {
  const root = join(import.meta.dir, "..");
  const config = ts.readConfigFile(join(root, "tsconfig.json"), ts.sys.readFile);
  const { options } = ts.parseJsonConfigFileContent(config.config, ts.sys, root);
  const optionsFile = join(import.meta.dir, "options.ts");
  const host = ts.createCompilerHost(options);
  const getSourceFile = host.getSourceFile.bind(host);
  host.getSourceFile = (file, language, ...rest) =>
    file === optionsFile
      ? ts.createSourceFile(file, edit(readFileSync(file, "utf8")), language)
      : getSourceFile(file, language, ...rest);
  const run = join(import.meta.dir, "run.ts");
  const program = ts.createProgram([run], options, host);
  return ts
    .getPreEmitDiagnostics(program, program.getSourceFile(run))
    .map((diagnostic) => ts.flattenDiagnosticMessageText(diagnostic.messageText, "\n"));
}

test("a graph added to GRAPHS alone fails the type checker, naming it and the example's GraphName", () => {
  // Verifies: PERF-benchmark-measures-named-graph
  expect(runErrors((options) => options)).toEqual([]);
  const added = (options: string) => {
    const edited = options.replace('"shaped"] as const', '"shaped", "added"] as const');
    expect(edited).not.toBe(options);
    return edited;
  };
  expect(runErrors(added)).toContainEqual(expect.stringMatching(/"added".*GraphName/s));
}, 60_000);
