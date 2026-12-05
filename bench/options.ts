// The options of a benchmark run taken from its environment: which browser it measures in, one it
// launches or one started outside it whose debugging port it attaches to
// (PERF-benchmark-drives-host-chrome), by what factor it slows the measured page's CPU
// (PERF-benchmark-slows-page-cpu), and which graph it measures
// (PERF-benchmark-measures-named-graph). Each refuses a value it cannot take, before anything is
// measured.
import { isIP } from "node:net";

/** Where the run measures: in a Chromium it launches, or attached to the browser whose debugging
 *  port `endpoint` names. */
export type Browser = { kind: "launch" } | { kind: "attach"; endpoint: string };

/** The browser `BENCH_CDP` asks for: none set launches Chromium; an `http` or `https` address of a
 *  host and a port attaches there, its origin alone; anything else is refused. */
export function browserFor(env: Record<string, string | undefined>): Browser {
  const value = env.BENCH_CDP;
  if (value === undefined || value === "") return { kind: "launch" };
  let url: URL | undefined;
  try {
    url = new URL(value);
  } catch {
    url = undefined;
  }
  if (!url || !["http:", "https:"].includes(url.protocol) || !url.hostname || !url.port)
    throw new Error(
      `BENCH_CDP is ${JSON.stringify(value)}, not the http address of a host and port`,
    );
  return { kind: "attach", endpoint: url.origin };
}

/** Resolves a name to the address it stands for, as `node:dns`'s `lookup` does. */
export type Lookup = (hostname: string) => Promise<{ address: string; family: number }>;

/** `endpoint` with its host name resolved by `lookup` to an address: Chrome refuses a request to
 *  its debugging port whose Host header names neither an IP address nor `localhost`, so
 *  `http://host.docker.internal:9223` reaches it only by the address the name stands for. An
 *  address and `localhost` stay as they are. */
export async function addressed(endpoint: string, lookup: Lookup): Promise<string> {
  const url = new URL(endpoint);
  const host = url.hostname;
  if (host === "localhost" || isIP(host.replace(/^\[|\]$/g, "")) !== 0) return url.origin;
  const { address, family } = await lookup(host);
  url.hostname = family === 6 ? `[${address}]` : address;
  return url.origin;
}

/** The factor `BENCH_CPU_THROTTLE` slows the measured page's CPU by: 1, none slowed, where it is
 *  not set; a finite number of at least 1 as it is; anything else is refused. */
export function cpuThrottleFor(env: Record<string, string | undefined>): number {
  const value = env.BENCH_CPU_THROTTLE;
  if (value === undefined || value === "") return 1;
  const factor = Number(value);
  if (!Number.isFinite(factor) || factor < 1)
    throw new Error(`BENCH_CPU_THROTTLE is ${JSON.stringify(value)}, not a factor of at least 1`);
  return factor;
}

/** The graphs a run measures (PERF-benchmark-measures-named-graph): the metric tree, and the metric
 *  tree at the same size
 *  whose nodes take the node shapes in turn, whose edges dock on the outline, and of whose nodes
 *  one in a hundred has a loop. */
export const GRAPHS = ["metric-tree", "shaped"] as const;
export type Graph = (typeof GRAPHS)[number];

/** The graph a run measures where it names none: the metric tree. */
export const DEFAULT_GRAPH: Graph = "metric-tree";

/** `named` of a graph other than the default, `omitted` for the default graph: the one place that
 *  compares a graph with the default, which every derivation below omits. */
const unlessDefault = <T>(graph: Graph, named: (graph: Graph) => T, omitted: T): T =>
  graph === DEFAULT_GRAPH ? omitted : named(graph);

/** The graph a run measured, which it names; the default graph where it names none, as every run
 *  recorded before the graph was named. */
export const graphNamed = (graph: Graph | undefined): Graph => graph ?? DEFAULT_GRAPH;

/** What the file names of a graph's baseline and median add before `.json`: nothing for the
 *  default graph, `.shaped` for the shaped graph (PERF-benchmark-measures-named-graph). */
export const graphSuffix = (graph: Graph) => unlessDefault(graph, (g) => `.${g}`, "");

/** What a sentence naming a run's kind adds of its graph: nothing for the default graph,
 *  ` and the graph shaped` for the shaped graph. */
export const graphPhrase = (graph: Graph) => unlessDefault(graph, (g) => ` and the graph ${g}`, "");

/** A graph as a comparison names it: `of the graph shaped`. */
export const ofTheGraph = (graph: Graph) => `of the graph ${graph}`;

/** What a list of kinds adds after a kind of its graph: nothing for the default graph,
 *  ` (of the graph shaped)` for the shaped graph. */
export const graphNote = (graph: Graph) => unlessDefault(graph, (g) => ` (${ofTheGraph(g)})`, "");

/** The field a median keeps of its graph: none for the default graph, as the runs recorded before
 *  it, `{ graph: "shaped" }` for the shaped graph. */
export const graphKept = (graph: Graph) =>
  unlessDefault<{ graph?: Graph }>(graph, (g) => ({ graph: g }), {});

/** What the example's URL adds of the graph it loads: nothing for the default graph, which it
 *  loads without, `&graph=shaped` for the shaped graph. */
export const graphQuery = (graph: Graph) => unlessDefault(graph, (g) => `&graph=${g}`, "");

/** The graph `BENCH_GRAPH` names: the metric tree where it is not set, one of `GRAPHS` as it is;
 *  anything else is refused. */
export function graphFor(env: Record<string, string | undefined>): Graph {
  const value = env.BENCH_GRAPH;
  if (value === undefined || value === "") return DEFAULT_GRAPH;
  const graph = GRAPHS.find((name) => name === value);
  if (!graph)
    throw new Error(`BENCH_GRAPH is ${JSON.stringify(value)}, not one of ${GRAPHS.join(", ")}`);
  return graph;
}
