// The shell draws each node shape from the engine's numbers (REN-node-shapes-cover-uml,
// API-bridge-hands-node-shape-parts): no source of the drawing holds a number of a node shape
// the engine computes, so that no copy of one drifts from `crates/engine/src/shape.rs`.
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";

/** The names of the copies the shell once kept of the engine's numbers of a node shape. */
const COPIES = [
  "RECTANGLE_RADIUS",
  "ROUNDED_RADIUS",
  "RING_WIDTH",
  "NOTE_FOLD",
  "FRAME_CUT",
  "depthOf",
  "foldOf",
  "PROPORTIONS",
];

test("the drawing holds no number of a node shape, no depthOf, no foldOf, and no PROPORTIONS", () => {
  // Verifies: REN-node-shapes-cover-uml, API-bridge-hands-node-shape-parts
  const directory = new URL("./", import.meta.url);
  const sources = readdirSync(directory).filter(
    (name) => name.endsWith(".ts") && !name.endsWith(".test.ts"),
  );
  expect(sources).toContain("nodes.ts");
  const found = sources.flatMap((name) => {
    const source = readFileSync(new URL(name, directory), "utf8");
    return COPIES.filter((copy) => new RegExp(`\\b${copy}\\b`).test(source)).map(
      (copy) => `${name}: ${copy}`,
    );
  });
  expect(found).toEqual([]);
});
