// The corpus of graph data that the shell's writer and the bridge crate's tests share
// (API-bridge-counts-index-builds, *Columns*): one case per field of a node and of an edge
// that the snapshot refuses by its type, a node that is no border node and gives `side` or
// `offset`, and a load the bridge accepts, each with the refusal the bridge throws; and the source
// of the file the bridge crate's tests include, the columns `columns.ts` writes of each case.
// `api/corpus.ts`, run as `bun run corpus`, hands it the shell's snapshot and writes the file, so
// that the bridge imports nothing of `api`; `corpus.test.ts` fails where the file is stale.
import { EdgeField, NodeField } from "../../wasm/engine.js";
import { createBridgeSync, type Bridge, type GraphSnapshot } from ".";
import type { EdgeColumns, NodeColumns } from "./columns";

/** A case: its name, its graph data, and the refusal of its load, none for one the bridge
 *  accepts. */
export interface Case {
  readonly name: string;
  readonly graph: { readonly nodes: readonly unknown[]; readonly edges: readonly unknown[] };
  readonly refusal: Readonly<Record<string, unknown>> | undefined;
}

// The numbers of the cases, each named, so that no entry of an object holds a number literal,
// which `codes.test.ts` reads as a table of codes.
const ORIGIN = 0;
const WIDTH = 40;
const HALF = 0.5;
const COLOR = 0x336699;
const DASH = 4;
const GAP = 2;
const SIZE = 30;
const FIRST = 0;
const SECOND = 1;

/** A node `id` at the origin, `WIDTH` wide, of no content, with `fields` over it. */
function node(id: unknown, fields: Record<string, unknown> = {}) {
  return { id, x: ORIGIN, y: ORIGIN, width: WIDTH, content: [], ...fields };
}

/** A border node `id` on `a`'s top at its middle, with `fields` over it. */
function border(id: string, fields: Record<string, unknown> = {}) {
  const at = { attachedTo: "a", side: "top", offset: HALF };
  return { id, width: WIDTH, content: [], ...at, ...fields };
}

/** An edge `id` from `a` to `b`, with `fields` over it. */
function edge(id: unknown, fields: Record<string, unknown> = {}) {
  return { id, source: "a", target: "b", ...fields };
}

/** The refusal of the field `field` of the item at `index` of `list`, `id` where it was read. */
function invalid(
  list: "nodes" | "edges",
  index: number,
  id: string | undefined,
  field: string,
  expected: string,
) {
  return {
    kind: "invalidField",
    list,
    index,
    ...(id === undefined ? {} : { id }),
    field,
    expected,
  };
}

/** The case of a node's field `field`: `nodes` and the refusal `refusal`. */
function nodeCase(field: keyof typeof NodeField, nodes: readonly unknown[], refusal: object) {
  return { name: `a node's ${field}`, graph: { nodes, edges: [] }, refusal } as Case;
}

/** The case of an edge's field `field`: `edges` between `a` and `b`, and the refusal `refusal`. */
function edgeCase(field: keyof typeof EdgeField, edges: readonly unknown[], refusal: object) {
  const graph = { nodes: [node("a"), node("b")], edges };
  return { name: `an edge's ${field}`, graph, refusal } as Case;
}

/** A progress bar of `segments`, alone in its node's one row. */
const progress = (segments: unknown) => [[{ kind: "progress", segments }]];

/** A load the bridge accepts, every column holding a value: a container of a dashed outline,
 *  divided into named regions, a node of content of every kind inside it, a border node, and an
 *  edge with labels, a dash, an arrowhead, and sides, beside one docked on it. Every label text is
 *  of `x`s alone: the tests' writer reads a label as the bridge does, which keeps the length of
 *  its text, and writes that many `x`s. */
const accepted: Case = {
  name: "a load the bridge accepts",
  graph: {
    nodes: [
      node("a", {
        container: null,
        isContainer: true,
        outline: [DASH, GAP],
        height: WIDTH,
        resizable: true,
        divide: "across",
        regions: [
          { id: "r", name: "upper", size: SIZE, line: [DASH, GAP] },
          {
            id: "s",
            size: SIZE,
            line: "solid",
            divide: "down",
            regions: [{ id: "t", size: SIZE, line: "solid" }],
          },
        ],
      }),
      node("b", {
        container: "r",
        shape: "ellipse",
        content: [
          [{ kind: "text", role: "title", text: "Title \u{1F600}" }],
          "separator",
          [
            { kind: "badge", text: "Done", color: COLOR },
            { kind: "icon", name: "bet" },
            { kind: "action", text: "Open", id: "open" },
          ],
          [
            {
              kind: "metric",
              caption: "Rate",
              value: "9",
              trend: { direction: "up", text: "+1", color: COLOR },
            },
          ],
          ...progress([{ fraction: HALF, color: COLOR }]),
        ],
      }),
      border("p"),
    ],
    edges: [
      edge("e", {
        labels: [{ id: "m", text: "xxxxx", t: HALF, offset: SIZE, background: COLOR }],
        color: COLOR,
        dash: [DASH, GAP],
        arrow: "open",
        lightning: true,
        sourceSide: "bottom",
        targetSide: "top",
      }),
      edge("f", { source: undefined, sourceEdge: "e", sourceT: HALF }),
    ],
  },
  refusal: undefined,
};

/** The cases of the corpus, in the order the file holds them. */
export const CORPUS: readonly Case[] = [
  accepted,
  {
    name: "a node that is no border node and gives side",
    graph: { nodes: [node("a"), node("b", { side: "top" })], edges: [] },
    refusal: { kind: "invalidAttachment", node: "b", field: "side" },
  },
  {
    name: "a node that is no border node and gives offset",
    graph: { nodes: [node("a"), node("b", { offset: HALF })], edges: [] },
    refusal: { kind: "invalidAttachment", node: "b", field: "offset" },
  },
  nodeCase("Item", [false], {
    kind: "malformed",
    message: "the value does not have the shape the bridge expects",
  }),
  nodeCase(
    "Id",
    [node(true)],
    invalid("nodes", FIRST, undefined, "id", "a well-formed string of at most 256 code units"),
  ),
  nodeCase("X", [node("a", { x: "left" })], invalid("nodes", FIRST, "a", "x", "a finite number")),
  nodeCase("Y", [node("a", { y: "top" })], invalid("nodes", FIRST, "a", "y", "a finite number")),
  nodeCase(
    "Width",
    [node("a", { width: "wide" })],
    invalid("nodes", FIRST, "a", "width", "a finite number of 0 or more"),
  ),
  nodeCase(
    "Height",
    [node("a", { height: "tall" })],
    invalid("nodes", FIRST, "a", "height", "a finite number above 0, or none"),
  ),
  nodeCase(
    "Shape",
    [node("a", { shape: true })],
    invalid(
      "nodes",
      FIRST,
      "a",
      "shape",
      '"rectangle", "rounded-rectangle", "ellipse", "circle", "ringed-circle", "diamond", "bar", "pentagon", "notched-rectangle", "note", "frame", "crossed-circle", "cross", "actor", or "hourglass"',
    ),
  ),
  nodeCase(
    "Outline",
    [node("a", { outline: true })],
    invalid("nodes", FIRST, "a", "outline", '"solid", "none", or a dash pattern, or none'),
  ),
  nodeCase(
    "Container",
    [node("a", { container: true })],
    invalid("nodes", FIRST, "a", "container", "the identifier of a container, or none"),
  ),
  nodeCase(
    "IsContainer",
    [node("a", { isContainer: "yes" })],
    invalid("nodes", FIRST, "a", "isContainer", "true or false, or none"),
  ),
  nodeCase(
    "Resizable",
    [node("a", { resizable: "yes" })],
    invalid("nodes", FIRST, "a", "resizable", "true or false, or none"),
  ),
  nodeCase(
    "Divide",
    [node("a", { divide: true })],
    invalid(
      "nodes",
      FIRST,
      "a",
      "divide",
      '"across" or "down", or none where the node has no regions',
    ),
  ),
  nodeCase(
    "Regions",
    [node("a", { regions: "r" })],
    invalid(
      "nodes",
      FIRST,
      "a",
      "regions",
      "a list of regions, each with a string id, a size, a line, and a name of at most 1,000 code units or none, or none",
    ),
  ),
  nodeCase(
    "AttachedTo",
    [node("a"), node("b", { attachedTo: true })],
    invalid("nodes", SECOND, "b", "attachedTo", "the identifier of a node, or none"),
  ),
  nodeCase(
    "Side",
    [node("a"), border("b", { side: true })],
    invalid("nodes", SECOND, "b", "side", '"top", "right", "bottom", or "left"'),
  ),
  nodeCase(
    "Offset",
    [node("a"), border("b", { offset: "middle" })],
    invalid("nodes", SECOND, "b", "offset", "a finite number"),
  ),
  nodeCase(
    "Rides",
    [node("a"), border("b", { rides: true })],
    invalid("nodes", SECOND, "b", "rides", "the identifier of a node, or none"),
  ),
  nodeCase(
    "Content",
    [node("a", { content: "c" })],
    invalid("nodes", FIRST, "a", "content", "a list of rows"),
  ),
  nodeCase("Row", [node("a", { content: [true] })], {
    kind: "invalidContentShape",
    index: FIRST,
    id: "a",
    row: FIRST,
    expected: "a list of elements",
  }),
  nodeCase("Element", [node("a", { content: [[true]] })], {
    kind: "invalidContentShape",
    index: FIRST,
    id: "a",
    row: FIRST,
    column: FIRST,
    expected: "an object",
  }),
  nodeCase("Segments", [node("a", { content: progress(true) })], {
    kind: "invalidContentShape",
    index: FIRST,
    id: "a",
    row: FIRST,
    column: FIRST,
    expected: "a list of segments",
  }),
  nodeCase("Segment", [node("a", { content: progress([true]) })], {
    kind: "invalidContentShape",
    index: FIRST,
    id: "a",
    row: FIRST,
    column: FIRST,
    expected: "an object",
  }),
  edgeCase("Item", [false], {
    kind: "malformed",
    message: "the value does not have the shape the bridge expects",
  }),
  edgeCase(
    "Id",
    [edge(true)],
    invalid("edges", FIRST, undefined, "id", "a well-formed string of at most 256 code units"),
  ),
  edgeCase(
    "Source",
    [edge("e", { source: true })],
    invalid("edges", FIRST, "e", "source", "a well-formed string of at most 256 code units"),
  ),
  edgeCase(
    "SourceEdge",
    [edge("e", { sourceEdge: true })],
    invalid(
      "edges",
      FIRST,
      "e",
      "sourceEdge",
      "a well-formed string of at most 256 code units, where the end names no node",
    ),
  ),
  edgeCase(
    "SourceT",
    [edge("d"), edge("e", { source: undefined, sourceEdge: "d", sourceT: "t" })],
    invalid("edges", SECOND, "e", "sourceT", "a number from 0 to 1"),
  ),
  edgeCase(
    "Target",
    [edge("e", { target: true })],
    invalid("edges", FIRST, "e", "target", "a well-formed string of at most 256 code units"),
  ),
  edgeCase(
    "TargetEdge",
    [edge("e", { targetEdge: true })],
    invalid(
      "edges",
      FIRST,
      "e",
      "targetEdge",
      "a well-formed string of at most 256 code units, where the end names no node",
    ),
  ),
  edgeCase(
    "TargetT",
    [edge("d"), edge("e", { target: undefined, targetEdge: "d", targetT: "t" })],
    invalid("edges", SECOND, "e", "targetT", "a number from 0 to 1"),
  ),
  edgeCase(
    "Label",
    [edge("e", { label: "old" })],
    invalid(
      "edges",
      FIRST,
      "e",
      "label",
      "nothing: an edge carries labels, a list of edge labels, in its stead",
    ),
  ),
  edgeCase(
    "Labels",
    [edge("e", { labels: "m" })],
    invalid("edges", FIRST, "e", "labels", "a list of edge labels, or none"),
  ),
  edgeCase(
    "LabelItem",
    [edge("e", { labels: [true] })],
    invalid("edges", FIRST, "e", "labels[0]", "an object"),
  ),
  edgeCase(
    "LabelId",
    [edge("e", { labels: [{ id: true, text: "x" }] })],
    invalid("edges", FIRST, "e", "labels[0].id", "a well-formed string of at most 256 code units"),
  ),
  edgeCase(
    "LabelT",
    [edge("e", { labels: [{ id: "m", text: "x", t: "t" }] })],
    invalid("edges", FIRST, "e", "labels[0].t", "a finite number, or none"),
  ),
  edgeCase(
    "LabelOffset",
    [edge("e", { labels: [{ id: "m", text: "x", offset: "o" }] })],
    invalid("edges", FIRST, "e", "labels[0].offset", "a finite number, or none"),
  ),
  edgeCase(
    "Color",
    [edge("e", { color: "red" })],
    invalid("edges", FIRST, "e", "color", "an integer from 0 to 0xFFFFFF"),
  ),
  edgeCase(
    "Dash",
    [edge("e", { dash: "d" })],
    invalid("edges", FIRST, "e", "dash", "a list of two finite numbers, or none"),
  ),
  edgeCase(
    "Arrow",
    [edge("e", { arrow: true })],
    invalid("edges", FIRST, "e", "arrow", '"end", "open", "hollow", or "none"'),
  ),
  edgeCase(
    "Lightning",
    [edge("e", { lightning: "yes" })],
    invalid("edges", FIRST, "e", "lightning", "true or false, or none"),
  ),
  edgeCase(
    "SourceSide",
    [edge("e", { sourceSide: true })],
    invalid(
      "edges",
      FIRST,
      "e",
      "sourceSide",
      '"top", "right", "bottom", "left", or "outline" where the end lies on a node, none where it lies on an edge',
    ),
  ),
  edgeCase(
    "TargetSide",
    [edge("e", { targetSide: true })],
    invalid(
      "edges",
      FIRST,
      "e",
      "targetSide",
      '"top", "right", "bottom", "left", or "outline" where the end lies on a node, none where it lies on an edge',
    ),
  ),
];

/** The bridge's limits the snapshot cuts strings and content by, as `api` reads them. */
export function limitsOf(bridge: Bridge) {
  return {
    text: bridge.textLimit(),
    id: bridge.idLimit(),
    idBudget: bridge.idBudget(),
    contentBudget: bridge.contentBudget(),
    rows: bridge.rowLimit(),
    columns: bridge.columnLimit(),
    segments: bridge.segmentLimit(),
    labels: bridge.labelLimit(),
  };
}

/** The limits of `limitsOf`. */
export type Limits = ReturnType<typeof limitsOf>;

/** The shell's snapshot, as `api/snapshot.ts` writes it: the columns of a load of `graph`, as
 *  `api` hands them to `loadGraph`, and an item as `api` hands it to `addNode` or `addEdge`. */
export interface Snapshot {
  columnsOf(graph: Case["graph"], limits: Limits): GraphSnapshot;
  nodeOf(item: unknown, limits: Limits): unknown;
  edgeOf(item: unknown, limits: Limits): unknown;
}

/** A lone surrogate, which no Rust string holds. */
const LONE = /[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/;

/** `text` as a Rust string literal: a backslash and a quote escaped, and a control character as
 *  its code point. */
function stringOf(text: string): string {
  if (LONE.test(text)) throw new Error(`comb: the corpus writes no lone surrogate: ${text}`);
  const escaped = [...text].map((c) => {
    if (c === "\\" || c === '"') return `\\${c}`;
    const code = c.codePointAt(0)!;
    return code < 0x20 || code === 0x7f ? `\\u{${code.toString(16)}}` : c;
  });
  return `"${escaped.join("")}"`;
}

/** `value` as a Rust literal of an `f64`, which reads back to the same bits but for NaN's. */
function f64Of(value: number): string {
  if (Number.isNaN(value)) return "f64::NAN";
  if (value === Infinity) return "f64::INFINITY";
  if (value === -Infinity) return "f64::NEG_INFINITY";
  if (Object.is(value, -0)) return "-0.0";
  const text = String(value);
  return /[.e]/.test(text) ? text : `${text}.0`;
}

/** `value`, graph data, as a `Data` of the bridge crate's tests. */
function dataOf(value: unknown): string {
  if (value === null) throw new Error("comb: the snapshot hands the engine no null");
  if (typeof value === "boolean") return `Data::Bool(${value})`;
  if (typeof value === "number") return `Data::Number(${f64Of(value)})`;
  if (typeof value === "string") return `Data::Text(${stringOf(value)})`;
  if (Array.isArray(value)) return `Data::List(&[${value.map(dataOf).join(", ")}])`;
  const fields = Object.entries(value as object).filter(([, field]) => field !== undefined);
  const entries = fields.map(([name, field]) => `(${stringOf(name)}, ${dataOf(field)})`);
  return `Data::Object(&[${entries.join(", ")}])`;
}

/** The lists `items` as a `Data` of the bridge crate's tests, each item on a line of its own. */
function itemsOf(items: { nodes: readonly unknown[]; edges: readonly unknown[] }): string[] {
  const list = (name: string, values: readonly unknown[]) =>
    values.length === 0
      ? [`            (${stringOf(name)}, Data::List(&[])),`]
      : [
          `            (${stringOf(name)}, Data::List(&[`,
          ...values.map((value) => `                ${dataOf(value)},`),
          "            ])),",
        ];
  return [
    "        items: Data::Object(&[",
    ...list("nodes", items.nodes),
    ...list("edges", items.edges),
    "        ]),",
  ];
}

/** `name` as the field of a Rust struct. */
const snake = (name: string) => name.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);

/** What the Rust struct of a nested group of columns is called. */
const NESTED: Readonly<Record<string, string>> = {
  regions: "OwnedRegions",
  content: "ContentData",
};

/** A column of strings or numbers as the value of a Rust field, with its length; none for any
 *  other value. */
function leafOf(column: unknown): readonly [string, number] | undefined {
  if (typeof column === "string") return [`Some(${stringOf(column)}.to_owned())`, 1];
  if (Array.isArray(column))
    return [`strings(&[${column.map(stringOf).join(", ")}])`, column.length];
  if (column instanceof Float64Array)
    return [`vec![${[...column].map(f64Of).join(", ")}]`, column.length];
  if (column instanceof Uint8Array || column instanceof Uint32Array)
    return [`vec![${[...column].join(", ")}]`, column.length];
  return undefined;
}

/** The fields of a struct literal of the columns `columns`, each with `indent`, an empty column
 *  and no refusal left to the struct's default. */
function fieldsOf(columns: object, indent: string, refused: (value: object) => string): string[] {
  const lines: string[] = [];
  for (const [name, column] of Object.entries(columns)) {
    if (column === undefined) continue;
    const field = snake(name);
    const leaf: readonly [string, number] | undefined =
      name === "refused" ? [`Some(${refused(column as object)})`, 1] : leafOf(column);
    if (leaf) {
      if (leaf[1] > 0) lines.push(`${indent}${field}: ${leaf[0]},`);
      continue;
    }
    const type = NESTED[name];
    if (!type) throw new Error(`comb: the corpus writes no column ${name}`);
    lines.push(`${indent}${field}: ${type} {`);
    lines.push(...fieldsOf(column as object, `${indent}    `, refused));
    lines.push(`${indent}    ..${type}::default()`, `${indent}},`);
  }
  return lines;
}

/** The refusal the snapshot names among the nodes, as a Rust `Refused`. */
function nodeRefused(value: object): string {
  const { index, field, row, column } = value as NonNullable<NodeColumns["refused"]>;
  const at = (n: number | undefined) => (n === undefined ? "None" : `Some(${n})`);
  const variant = NodeField[field];
  return `Refused { index: ${index}, field: NodeField::${variant}, row: ${at(row)}, column: ${at(column)} }`;
}

/** The refusal the snapshot names among the edges, as the tuple of `OwnedEdgeColumns`. */
function edgeRefused(value: object): string {
  const { index, field, label } = value as NonNullable<EdgeColumns["refused"]>;
  return `(${index}, EdgeField::${EdgeField[field]}, ${label === undefined ? "None" : `Some(${label})`})`;
}

/** The source of `corpus.rs.in`: the cases, and per case a function of its node columns and one
 *  of its edge columns, as the snapshot writes them with the limits of `bridge`. */
export function corpusSource(bridge: Bridge, snapshot: Snapshot): string {
  const limits = limitsOf(bridge);
  const head = [
    "// Written by `bun run corpus` from `packages/comb/src/bridge/corpus.ts`; not edited by hand.",
    "// The bridge crate's tests include it in `corpus.rs` (API-bridge-counts-index-builds).",
    "",
    "/// The cases of the corpus.",
    "const CASES: &[Case] = &[",
  ];
  const cases: string[] = [];
  const builders: string[] = [];
  CORPUS.forEach((testCase, at) => {
    const { nodes, edges } = snapshot.columnsOf(testCase.graph, limits);
    // The edge columns hold no nested group; where every one is written, no default is left.
    const edgeFields = fieldsOf(edges, "        ", edgeRefused);
    const rest = edgeFields.length < Object.keys(edges).length;
    // What the tests' writer reads: each item as `api` hands it to `addNode` or `addEdge`.
    const items = {
      nodes: testCase.graph.nodes.map((item) => snapshot.nodeOf(item, limits)),
      edges: testCase.graph.edges.map((item) => snapshot.edgeOf(item, limits)),
    };
    const refusal = testCase.refusal === undefined ? "None" : `Some(${dataOf(testCase.refusal)})`;
    cases.push(
      "    Case {",
      `        name: ${stringOf(testCase.name)},`,
      ...itemsOf(items),
      `        nodes: nodes_${at},`,
      `        edges: edges_${at},`,
      `        refusal: ${refusal},`,
      "    },",
    );
    builders.push(
      "",
      `/// The node columns of ${stringOf(testCase.name)}.`,
      `fn nodes_${at}() -> OwnedColumns {`,
      "    OwnedColumns {",
      ...fieldsOf(nodes, "        ", nodeRefused),
      "        ..OwnedColumns::default()",
      "    }",
      "}",
      "",
      `/// The edge columns of ${stringOf(testCase.name)}.`,
      `fn edges_${at}() -> OwnedEdgeColumns {`,
      "    OwnedEdgeColumns {",
      ...edgeFields,
      ...(rest ? ["        ..OwnedEdgeColumns::default()"] : []),
      "    }",
      "}",
    );
  });
  return [...head, ...cases, "];", ...builders, ""].join("\n");
}

/** Where `bun run corpus` writes the source. */
export const CORPUS_FILE = new URL(
  "../../../../crates/engine-wasm/src/graph_data/corpus.rs.in",
  import.meta.url,
);

/** The bridge of the engine `bun run build:engine` built. */
export async function builtBridge(): Promise<Bridge> {
  const engine = new URL("../../wasm/engine_bg.wasm", import.meta.url);
  return createBridgeSync(await Bun.file(engine).arrayBuffer());
}
