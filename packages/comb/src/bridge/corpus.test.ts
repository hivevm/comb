// The corpus the shell's writer and the bridge crate's tests share
// (API-bridge-hands-node-shape-parts, *Columns*): the file the bridge crate's tests include holds
// what `columns.ts` writes now of each case, and each case's load is refused through the bridge
// as the case says. The test only reads the file; `bun run corpus` writes it (`api/corpus.ts`).
import { beforeAll, expect, test } from "bun:test";
import type { Bridge } from ".";
import { SHELL } from "../api/corpus";
import { CORPUS, CORPUS_FILE, builtBridge, corpusSource, limitsOf } from "./corpus";

let bridge: Bridge;

beforeAll(async () => {
  bridge = await builtBridge();
});

test("the file the bridge crate's tests include holds the columns the shell writes of each case", async () => {
  // Verifies: API-bridge-hands-node-shape-parts
  const held = await Bun.file(CORPUS_FILE).text();
  const lines = { held: held.split("\n"), now: corpusSource(bridge, SHELL).split("\n") };
  const at = lines.now.findIndex((line, index) => line !== lines.held[index]);
  // The first line that differs, and the command that writes the file anew.
  const stale =
    at === -1 && lines.held.length === lines.now.length
      ? ""
      : `corpus.rs.in is stale at line ${at + 1}; run \`bun run corpus\`: it holds ` +
        `${JSON.stringify(lines.held[at])}, the shell writes ${JSON.stringify(lines.now[at])}`;
  expect(stale).toBe("");
});

test("every comment the file holds fits in 100 columns, as the crate's own comments do", () => {
  // Verifies: API-bridge-hands-node-shape-parts
  const comments = corpusSource(bridge, SHELL)
    .split("\n")
    .filter((line) => line.trimStart().startsWith("//"));
  expect(comments.length).toBeGreaterThan(CORPUS.length);
  expect(comments.filter((line) => line.length > 100)).toEqual([]);
});

test("a load of each case of the corpus is refused through the bridge as the case says", () => {
  // Verifies: API-bridge-hands-node-shape-parts
  const limits = limitsOf(bridge);
  const refused = CORPUS.map(({ name, graph }) => {
    try {
      bridge.loadGraph(SHELL.columnsOf(graph, limits));
      return { name, refusal: undefined };
    } catch (error) {
      return { name, refusal: { ...(error as object) } };
    }
  });
  expect(refused).toEqual(CORPUS.map(({ name, refusal }) => ({ name, refusal })));
});
