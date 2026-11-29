// Writes the corpus of `bridge/corpus.ts` (API-bridge-hands-node-shape-parts, *Columns*): run as
// `bun run corpus`, it hands the corpus the shell's snapshot and writes the columns of each case
// into the file the bridge crate's tests include. `bridge/corpus.test.ts` reads that file and
// fails where it is stale; it never writes it.
import { CORPUS_FILE, builtBridge, corpusSource, type Snapshot } from "../bridge/corpus";
import { edgeSnapshotOf, listsOf, nodeSnapshotOf, snapshotOf } from "./snapshot";

/** The snapshot `api` writes of a load and of a single node or edge. */
export const SHELL: Snapshot = {
  columnsOf: (graph, limits) => snapshotOf(listsOf(graph as never), limits).snapshot,
  nodeOf: (item, limits) => nodeSnapshotOf(item, limits).snapshot,
  edgeOf: (item, limits) => edgeSnapshotOf(item, limits).snapshot,
};

if (import.meta.main) await Bun.write(CORPUS_FILE, corpusSource(await builtBridge(), SHELL));
