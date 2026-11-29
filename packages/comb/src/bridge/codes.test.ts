// Every code and every answer crosses the bridge as a generated type
// (API-bridge-hands-node-shape-parts, *Codes* and *Exports*): the bridge holds no table of numbers
// of its own, which a reordered enumeration of the bridge crate would leave behind unnoticed, and
// no table of names it decodes by an index the engine hands back.
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";

/** A number literal as TypeScript writes one: decimal, hexadecimal, or binary, with separators. */
const NUMBER = String.raw`-?(?:0x[0-9a-fA-F_]+|0b[01_]+|\d[\d_]*(?:\.\d+)?)`;

/** What makes a table of numbers or of names by index: an entry of an object literal whose value
 *  is a number literal, an array literal of two numbers or more, and an array literal of two
 *  strings or more. */
const TABLES = [
  new RegExp(String.raw`[{,]\s*["']?[\w-]+["']?\s*:\s*${NUMBER}\s*[,}]`),
  new RegExp(String.raw`\[\s*${NUMBER}\s*,\s*${NUMBER}\s*[,\]]`),
  /\[\s*"[^"]*"\s*,\s*"[^"]*"\s*[,\]]/,
];

/** The lines of `source` that hold a table, with their numbers, comments left out. */
function tablesIn(source: string): string[] {
  return source.split("\n").flatMap((line, index) => {
    const code = line.replace(/\/\/.*$/, "");
    if (/^\s*(\/\*\*|\*)/.test(code)) return [];
    return TABLES.some((table) => table.test(code)) ? [`${index + 1}: ${line.trim()}`] : [];
  });
}

test("the reader finds a table of numbers and one of names by index", () => {
  expect(tablesIn(`const GIVEN = { x: 1, y: 2 } as const;`)).toHaveLength(1);
  expect(tablesIn(`const DIVIDES = { across: 1, down: 0x2 };`)).toHaveLength(1);
  expect(tablesIn(`const SIDES: readonly Side[] = ["top", "right"];`)).toHaveLength(1);
  expect(tablesIn(`const AT = [0, 1];`)).toHaveLength(1);
  expect(tablesIn(`const KINDS = { text: KindCode.Text, icon: KindCode.Icon };`)).toEqual([]);
  expect(tablesIn(`const NO_SLOT = 0xffff_ffff;`)).toEqual([]);
  expect(tablesIn(`  // { x: 1, y: 2 }`)).toEqual([]);
});

test("the bridge holds no table of numeric codes other than generated enums", () => {
  // Verifies: API-bridge-hands-node-shape-parts
  const directory = new URL("./", import.meta.url);
  const sources = readdirSync(directory).filter(
    (name) => name.endsWith(".ts") && !name.endsWith(".test.ts"),
  );
  expect(sources).toContain("index.ts");
  expect(sources).toContain("columns.ts");
  const found = sources.flatMap((name) =>
    tablesIn(readFileSync(new URL(name, directory), "utf8")).map((line) => `${name}:${line}`),
  );
  expect(found).toEqual([]);
});
