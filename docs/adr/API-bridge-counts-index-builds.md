# API-bridge-counts-index-builds: Structured data crosses the bridge as generated serde types, a load as columns, and coordinate streams as views on engine-owned buffers

- **Status:** 🟢 accepted
- **Date:** 2026-12-03
- **Deciders:** Markus Brigl
- **Applies to:** `crates/engine-wasm/`, `packages/comb/src/bridge/`, the snapshot of a load in `packages/comb/src/api/snapshot.ts`, the script that writes the corpus of its columns in `packages/comb/src/api/corpus.ts`, every value that crosses between them, the node views of `packages/comb/src/store/`, and the readers of a node's size in `packages/comb/src/render/connectors.ts`, `packages/comb/src/render/particles.ts`, `packages/comb/src/render/nodes.ts`, `packages/comb/src/api/index.ts`, and `packages/comb/src/api/changes.ts`; and the parts of a node shape the engine computes in `crates/engine/src/shape.rs` and the shell asks for in `packages/comb/src/render/scene.ts`; and the height a resize gives back in `packages/comb/src/interaction/resize.ts`; and the count of index builds `packages/comb/src/testing.ts` hands the benchmark in `bench/run.ts`

## Context

The specification fixes the bridge: structured data crosses it through serde-wasm-bindgen and never
as JSON strings, except the graph data of a load, which crosses as typed-array and string columns;
bulk coordinate streams cross it as typed-array views on WebAssembly memory
([Constraints](../SPECIFICATION.md#constraints)).
[ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md) puts the crossing in
`crates/engine-wasm` and `packages/comb/src/bridge`, and has every field the host application hands
over cross the bridge and be checked there. Q-7 asks for malformed graph data to be refused with a
typed error and never to cause a WebAssembly panic. What this ADR decides is how the TypeScript
side knows the types that cross, how each kind of data crosses, how errors cross, and how the views
on memory stay valid.

- **Types.** serde-wasm-bindgen converts Rust values into JavaScript values and back without a
  JSON string, but generates no TypeScript types. tsify generates them from the same `serde`
  derives. Its default feature serializes through `serde_json`, which the constraint forbids; its
  `js` feature uses serde-wasm-bindgen. Its `into_wasm_abi` and `from_wasm_abi` attributes are
  deprecated, since a failed conversion at the ABI boundary can only throw and leaks memory; the
  `Ts<T>` wrapper converts inside the function and returns the error as a `Result`.
- **Views.** A typed-array view on WebAssembly memory detaches when the memory grows. A view kept
  across an engine call that allocates silently reads nothing.
- **Precision.** An `f32` holds 24 significant bits, so a coordinate near ±5e7 rounds by up to 2
  world units, 8 px at a scale of 4; Q-4 asks for 0.5 px. The engine computes edge paths and label
  points in `f64`, and keeps node positions as `f32` itself. The GPU computes in `f32` too: WebGL2
  has no `double` attribute or uniform, and PixiJS hands the shader a render group's transform as a
  `mat3x3<f32>` uniform. Only coordinates small before they reach `f32` keep the precision.
- **The cost per field.** serde-wasm-bindgen pays for each field it reads, of the order of 100 ns:
  a `Reflect.get`, an `in` check, and for a string a copy into WebAssembly memory. On the AMD EPYC
  7763 runner, the benchmark's first frame of 50,010 nodes and edges took a median 378 ms with only
  the fields the engine keeps crossing, and 480 ms with every field crossing through
  serde-wasm-bindgen for its check; the conversion alone took 55 to 79 ms of the load's CPU path.
  Columns cross in one copy each, whatever the number of nodes and edges. Q-2 bounds the first
  frame, and the Benchmark workflow judges it against each runner kind's baseline
  ([DEV-bun-vite-wasm-pack](DEV-bun-vite-wasm-pack.md)).
- **Node content.** A node is its identifier, its position, its width, an optional height, and its
  content ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)): rows of
  weighted columns, each holding one content element of six kinds with two to five fields each. A
  node of G-9's metric tree holds several elements, so a load of content holds several times the
  fields of a load of one title per node.
- **String length.** Each JavaScript engine caps a string's length: V8 at about 2^29 UTF-16 code
  units, SpiderMonkey at about 2^30, JavaScriptCore at about 2^31.
  [ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md) allows 1,000,000 edges with
  label texts of up to 1,000 code units, and the budget of content admits at least 1,000 code units
  per node, so one string per column would reach 10^9 code units and throw a `RangeError`. In
  headless Chromium, 600,000 nodes with titles of 1,000 code units, or 600,000 edges with label
  texts of 1,000 code units, were refused as malformed with each column as one string.
- **Nesting.** G-14 to G-19 add graph data: a node's container, its mark as a container, its
  regions, a border node's attachment, side, and offset, whether a node is resizable, its outline,
  its height, the node shapes of G-18, an edge's end on another edge, its lightning bolt, and a list
  of edge labels ([API-edits-report-companion-moves](API-edits-report-companion-moves.md),
  [REN-node-shapes-cover-uml](REN-node-shapes-cover-uml.md),
  [API-edges-dock-nodes-or-edges](API-edges-dock-nodes-or-edges.md)).
- **One copy of a size.** A resize changes a node's width and height in the engine in every frame.
  A copy of either in the store follows only at the release, so a reader that mixes the two copies
  draws a node's connectors off its box during a resize.
  [ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md) keeps every coordinate out of the
  store.
- **One copy of a node shape.** [REN-node-shapes-cover-uml](REN-node-shapes-cover-uml.md) has the
  engine compute each node shape's outline, its hit test, and its crossing. A number of a node shape
  the shell computes again, a corner radius or a note's fold, drifts from the engine's unnoticed,
  and the shell then draws the node shape where its hit test does not lie.
- **Answers by name.** An answer read by index, or a code written as a number in both languages,
  breaks unnoticed when a field or a variant is reordered in the bridge crate. An export no list
  names departs from this ADR unseen.
- **The given height.** Each move of a resize sets the node's given height, the height its data
  gives, to the height of its box (`resizeNode`,
  [API-edits-report-companion-moves](API-edits-report-companion-moves.md)). A release on the box the
  resize began at, with no region's size changed, records no change, so the host application is
  told nothing. For a node given no height, or one below what its content needs, the engine would
  keep a given height that the store and the host's copy
  ([API-export-apply-change](API-export-apply-change.md)) do not hold. A later `updateNode` whose
  content needs less would leave the node at the kept height, while a load of the host's copy lays
  it out lower. A height the shell hands over that the engine cannot take is the shell's mistake
  ([API-shell-mistake-refused-as-shells](API-shell-mistake-refused-as-shells.md)).
- **The index's builds.** The engine builds its spatial index again where the rule of
  [ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md) asks for it. Edge paths
  that lie beyond the extent of the nodes' boxes can make it build at every edit. The tests count
  the builds, but the benchmark cannot: it runs the release build of the example, outside test
  mode, and sees the engine only through the bridge. A run that misses its margin needs the count
  to tell a rebuild from other cost.

## Decision

We will pass structured data as `serde` types converted by serde-wasm-bindgen through tsify's
`Ts<T>`, with tsify's `js` feature and without its default features, pass the graph data of a load,
its nodes' content among it, as columns, each a typed array or a string in pieces, and pass every
bulk coordinate stream through buffers that `crates/engine-wasm` owns and `packages/comb/src/bridge`
reads and writes as typed-array views created anew after every engine call.

- **Structured data:** node content outside a load, edge appearance, selection, errors,
  and the graph data of every export but `loadGraph`: the node of `addNode`, the edge of
  `addEdge`, the patch of `updateNode(slot, id, patch, kept)`, which checks a node's new content
  as a load checks it and lays the node out anew, and the patch of `updateEdge`; and the content
  `content(slot)` builds of a node when inspection or a change Comb tells asks for it, since the
  shell keeps none, each weight as the engine keeps it; and the parts `shapeOf(slot)` hands back of
  a node's node shape. Every answer of an export that holds more than one value is such a type.
  So is the box `resizeNode` takes. *Exports* names each of them. No export hands back an array
  of numbers that the bridge reads by index. Each type derives `Tsify`, `Serialize` where the
  engine hands it back, and `Deserialize` where the engine takes it; its TypeScript
  definition is the generated one, never written by hand. The metrics of a role's font cross
  once, before the first load, through `setFont(role, codes, advances, fallback, lineHeight)`,
  the role's code, a `Uint32Array` of code points, a `Float64Array` of their advances, and two
  numbers; `textLimit`, `rowLimit`, `columnLimit`, and
  `segmentLimit` hand the snapshot the limits it cuts a load by, and `badgePaddingX` and
  `badgePaddingY` hand the shell the padding of a badge's pill, by which it places the badge's
  text ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)).
- **Graph data of a load:** `loadGraph` takes its nodes and edges as columns, one per field, each in
  slot order, which `api`'s snapshot builds while it reads the host application's graph data once
  ([ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md)). A node crosses as its
  identifier, `x`, `y`, `width`, the height its data may give, and its content
  ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)); a load has no title
  column. The fields G-14 to G-19 add cross as columns of their own in slot order, as the other
  fields do: a node's container as a slot, its mark as a container, its outline, its node shape as a
  code, and whether it is resizable; a border node's attached node as a slot, with its side and
  offset; the regions of a node as node slots of their own
  ([ARCH-regions-are-container-slots](ARCH-regions-are-container-slots.md)), each with the slot it
  divides, its direction, its size, its line, and its name; and an edge's end on another edge as
  that edge's slot with its path parameter, and its lightning bolt. An optional field crosses with
  the byte that says whether it is present, as the others do. The snapshot writes a node's content
  straight into its columns and keeps no copy of it: the store keeps a node's identifier, and the
  engine owns the content's columns as they crossed, taken as `Vec`s without a second copy, mapping
  its texts onto the strings Rust holds only where a piece is not ASCII. The store keeps no width
  and no height of a node. Every reader takes a node's size from the engine's buffers
  ([ARCH-graph-in-zustand-store](ARCH-graph-in-zustand-store.md)). A load checks in two passes, and
  the columns keep both:
  - **The first pass** names the first value, nodes before edges and each item's fields in their
    order, that a load refuses before any rule: a field read as `Field<T>` that is missing or of
    another type, the identifier, the source, and the target, which hold `false` for a lone
    surrogate ([ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md)), `x`, `y`,
    `width`, the content as a list, the labels as a list, each label as an object, its identifier,
    its `t` and `offset`, the colour, the dash as a list of two numbers, the arrowhead, and the two
    sides, each refused as `invalidField`; an item that is no object, refused as malformed; and, at
    the place of a node's content and in the order of its rows and elements, a form of content the
    snapshot cannot flatten: a row that is no list, an element that is no object, a progress bar's
    segments that are no list, and a segment that is no object. The snapshot hands over the position
    of the first such value it reads, its list, its index, and its field, the field a plain `u32`
    code, never a parameter of a wasm-bindgen enumeration, and for a form of content also the row
    and, below a row, the column, for a progress bar's segments and a segment of them the progress
    bar's; or none. A form it cannot flatten crosses as empty in its place, a row as a row of no
    elements, an element as one of the code of no kind, segments as none, and a segment as one whose
    fraction and colour are NaN. The bridge crate refuses a form of content as
    `invalidContentShape`, naming the node by its index and, where its identifier was read, by it,
    the row, the column, and in words what the value has to be; a position that names no row or
    column of the columns, or segments or a segment at an element that is no progress bar, is
    refused as malformed. An arrowhead or a side that is a string naming no value crosses as its
    code, and the bridge crate finds it in its first pass at its place in that order.
  - **The rules** follow, in the same order: the identifiers' lengths and their budget, then each
    node's and each edge's checks, a node's content and an edge's label text among them, which are
    no `Field<T>`. A label text missing, of another type, or holding a lone surrogate is refused at
    its rule as `invalidLabelText`, and a background of another type as `invalidBackground`. A
    node's content is checked after its other checks, row by row and element by element, each
    element's fields in their order:
    - the number of rows (`tooManyRows`) and of a row's columns (`tooManyColumns`) against the
      limits [REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md) names;
    - the element's kind (`invalidElementKind`), a kind code naming no kind;
    - its weight (`invalidWeight`), which is a positive finite number;
    - a text's role (`invalidRole`) and a trend's direction (`invalidDirection`), a code naming no
      role or direction; a trend that is no object holds none of its fields, its direction
      crossing as the code that names none, so that it is refused here and not as a form;
    - each of its strings (`invalidContentText`), refused where it is missing, of another type, or
      holds a lone surrogate, and its length (`contentTextTooLong`) against the limit of code
      units per text, the field named as the element's type names it, a metric's as `caption`,
      `value`, and `trend.text`;
    - the code units of the strings of all content in the load (`contentBudgetExceeded`), counted
      in slot order and refused at the node whose string passes the limit; the node of `addNode`
      and the content of a patch of `updateNode` are counted the same way, on from the code units
      of content the graph holds besides the node, every text and name alike;
    - a badge's, a trend's, and a segment's colour (`invalidContentColor`), which is an integer
      from 0 to 0xFFFFFF, as an edge's colour is;
    - a progress bar's number of segments (`tooManySegments`) against its limit, each segment's
      fraction (`invalidFraction`), which is finite and not negative, and their sum
      (`fractionsPastOne`), which is at most 1 and 1e-9 beyond it
      ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)). A progress bar's
      fields are checked as its number of segments, then each segment's fraction and colour in the
      order of its segments, then their sum. A metric's fields are checked as its trend's direction,
      then its caption, its value, and its trend's text, then its trend's colour. An icon's one
      field is its name, checked as a string of content as the field `name`.

    Each names the node by its identifier, and the row and column of the element where it has them;
    a segment's refusal names the segment too. The limits' numbers are the bridge crate's to state
    ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)). The budget of a
    load's strings of content admits at
    least 1,000 code units for each of 1,000,000 nodes, a title of full length on every node a load
    may hold, and stays below 2^32, so that every boundary fits a `Uint32Array`. A load hands over
    no title: `invalidTitle` and `titleTooLong` are no refusals of a load, since the first pass and
    the rules read none. A load reads a node's optional `height`: the first pass refuses one of
    another type as `invalidField`, and its rule one that is not finite or not above zero as
    `invalidSize`; a height below the one its content lays out to is raised to it. A node's far
    side past the world's limit is refused as `beyondWorld` naming `height`
    ([ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md)), by the height the node
    has.
  - A string field, an identifier, a source, a target, a label's text, or a string of content,
    crosses as the field's values concatenated in slot order and cut into pieces, each one
    JavaScript string of at most 2^28 UTF-16 code units that ends where a value ends, so that no
    value is split between two pieces, and a `Uint32Array` of the values' boundaries in UTF-16
    code units across all pieces, one more than there are values, an absent value empty. A column
    whose values fit in one piece crosses as one piece; a column of no code units, as none. The
    bridge crate refuses as malformed a piece that ends inside a value, or pieces whose lengths do
    not sum to the last boundary. A label text and a string of content cross with a `Uint8Array`
    that says, per value, whether it is a text, so that one missing, of another type, or with a
    lone surrogate is refused at its rule and not read as an empty text.
  - A number field crosses as a `Float64Array` of the values as the host application handed them,
    so that the bridge crate checks each as it is, as `f32` where the engine keeps `f32`;
    a background, a weight, a colour of content, or a fraction of another type crosses as NaN,
    which its rule refuses.
  - An enumeration, an arrowhead, a side, an element's kind, a text's role, or a trend's
    direction, crosses as a `Uint8Array` of codes, with one code for a value that names none;
    whether an optional field is present, a label, its background, or a dash, as a `Uint8Array`.
    A presence or validity byte above 1, and a code byte that is no code, are refused as
    malformed.
  - **Node content** crosses as these columns, the nodes' elements in slot order, each
    node's rows in their order and each row's elements in theirs:
    - per node, the boundaries of its rows, a `Uint32Array` of one more than there are nodes;
    - per row, the boundaries of its elements, a `Uint32Array` of one more than there are rows;
    - per row, whether it is a separator, a `Uint8Array`, a separator holding no element;
    - per element, its kind's code, a `Uint8Array`; its weight, a `Float64Array`; a text's role's
      code and a trend's direction's code, each a `Uint8Array`; and a badge's or a trend's colour,
      a `Float64Array`;
    - per element, the boundaries of a progress bar's segments, a `Uint32Array` of one more than
      there are elements, and per segment its fraction and its colour, each a `Float64Array`;
    - the *texts*, one string column with its validity bytes, which holds every string an element
      shows: a text's text, a badge's text, an action's text, and a metric's caption, value,
      and trend's text, in that order within the element;
    - the *names*, one string column with its validity bytes, which holds every string an element
      names and does not show: an icon's registered name and an action's identifier.

    Each kind fills only its own: a `text` its role and one text; an `icon` one name; a
    `progress` its segments; a `badge` its colour and one text; a `metric` its direction, its
    colour, and three texts; an `action` one text and one name. An element of another kind holds
    no segments and no string there, 0 for a code and NaN for a number, which the bridge crate
    does not read; an element of no kind holds none of them. The bridge crate refuses as
    malformed columns whose lengths do not follow from the boundaries and the kinds: a
    boundaries column that does not start at 0 and never fall, or whose last boundary is not the
    length of what it bounds; segments of an element that is no progress bar; or a number of
    texts or names other than the elements' kinds fill.

  The bridge crate checks the columns by every rule, limit, and kind of `GraphDataProblem` by
  which it checks a load, in the order above, and every refusal names the list, the node or
  edge, and the field as *Errors* requires. It reads every length off the boundaries, and maps no
  boundary onto the string Rust holds before every value of that column has been checked for its
  length: the snapshot cuts a string one code unit beyond its limit, which may split a surrogate
  pair, and two cut values side by side then make one character of the Rust string across their
  boundary; a boundary that still falls inside a character is refused as malformed. A label text
  is never mapped, since the bridge keeps none. The columns cross as wasm-bindgen's own
  parameter types, a `Vec<String>` of pieces, `Uint32Array`, `Float64Array`, and `Uint8Array`,
  which its generated definitions type; serde-wasm-bindgen converts nothing of a load. An export
  added later that hands the engine many nodes or edges at once takes them as columns too.
- **Codes:** each code of a column is a variant of an enumeration that the bridge crate exports
  through wasm-bindgen. The shell writes each code by its variant's name and holds no number of a
  code of its own. The enumerations are these:
  - a node shape `NodeShapeCode`, an outline `OutlineCode`, a side `SideCode`, and an arrowhead
    `ArrowCode`;
  - an element's kind `KindCode`, a text's role `RoleCode`, and a trend's direction
    `DirectionCode`;
  - a region's division `DivideCode`: `None` 0, `Across` 1, and `Down` 2;
  - the bits of the column `given`, one byte per node: `GivenBit` `X` 1, `Y` 2, `Container` 4,
    `Side` 8, and `Offset` 16, each set where the node gives that field
    ([ARCH-border-nodes-and-companions](ARCH-border-nodes-and-companions.md));
  - the field of the first value the shell refused by its type, `NodeField` and `EdgeField`.
- **Errors:** every export that receives graph data returns `Result<_, _>` with a typed error that
  names the offending node, edge, or field; no export panics on malformed input.
- **Streams:** every buffer the shell reads is one of these:
  - node positions as `Float32Array`, with `x, y` per node slot, and node sizes, the sizes buffer,
    as `Float32Array`, with `width, height` per node slot, the height the node has
    ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)), the greater of its
    content's and its data's;
  - the results of a viewport query: the found node slots as two lists, the containers and the other
    nodes, each in the order [ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md)
    gives, and the found edge labels as pairs of their edge's slot and their place in that edge's
    list of labels, as `Uint32Array`, and the point of each found label as `Float32Array`;
  - at the near and the middle level, where the content of the found nodes lies: per found node, in
    their order, the boundaries of its placed elements as `Uint32Array`; per placed element its
    rectangle relative to its node as `Float32Array` and its role's code as `Uint8Array`; and what
    is drawn of each text, the text or as much of it as fits followed by an ellipsis, as one string
    `contentTexts` returns in one copy per query, with the boundaries of the texts in it as
    `Uint32Array`; and per placed element its kind's code as `Uint8Array`, which says how the shell
    draws it, an action's and a badge's role's code that of body, whose font draws it, and its
    colour as `0xRRGGBB` in `Uint32Array`, a badge's pill's, 0 for an element of no colour; and per
    placed element the boundaries of the pieces of its bar as `Uint32Array`, a progress bar's
    segments and then its track and no piece of another kind, each piece's rectangle relative to its
    node as `Float32Array`, and its colour as `0xRRGGBB` in `Uint32Array`, a segment's, and 0 for
    the track, whose colour the shell states
    ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)); a metric's
    colour, its trend's, among the colours, its role's code that of body, and its drawn text its
    caption's, its value's, and its trend's text's, each as much of it as fits followed by an
    ellipsis, one after another, which its parts cut: per placed element the boundaries of its parts
    as `Uint32Array`, a metric's three in that order and no part of another kind, each part's
    rectangle relative to its node as `Float32Array`, and where its text ends in `contentTexts` as
    `Uint32Array`, in UTF-16 code units, each starting where the part before it in its element ends,
    the first where its element's text starts; and per placed element the boundaries of its arrows
    as `Uint32Array`, a metric's one where its column holds it and none of another kind, each
    arrow's triangle as three points `x, y` relative to its node as `Float32Array`, drawn in its
    element's colour, so that the engine alone holds the arrow's geometry
    ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)); an icon's rectangle
    is its square, its role's code
    that of body, its colour 0, and its text in `contentTexts` its registered name, whole, which the
    shell draws as the image registered under it and never as text;
  - at the near and the middle level, the dashes of the found nodes' dashed outlines: per found
    node, in their order, the boundaries of its dash segments as `Uint32Array`, and each segment's
    two ends relative to its node as `Float32Array`, laid by the engine along the outline; a
    separator's line crosses as a placed piece of its row, its rectangle relative to its node;
  - the edge mesh of that query: vertex positions, distances along the path, and dash patterns as
    `Float32Array`, colours as RGBA bytes in `Uint32Array`, and triangle indices as `Uint32Array`;
  - for inspection, the slots of the edges the query found as `Uint32Array`, with the ends of each
    as `Float32Array`, computed as they lie when inspection asks.
- **A query** takes its rectangle as structured data, its level of detail as an enumeration, and
  how far an edge label's pill reaches from its point, which the shell measures from the text it
  draws and the engine cannot. The engine derives the stroke from the level and the size of a
  screen pixel, places labels only at the near level, and finds a label whose point lies within
  that reach of the rectangle. Beside its buffers, a query hands back the detail of its mesh as an
  enumeration, complete or coarsened
  ([REN-virtualized-nested-scene](REN-virtualized-nested-scene.md)), and its origin.
- **A node's inner rectangle:** `innerOf(slot)` hands back the rectangle a node lays its content
  out in, a frame's tab for a frame, as the generated `InnerRect`. Inspection reports it. The shell
  draws no node shape by it.
- **A node shape's parts:** `shapeOf(slot)` hands back the parts of the node shape of the node in
  `slot` as a list of the generated type `ShapePart`
  ([REN-node-shapes-cover-uml](REN-node-shapes-cover-uml.md)). The parts hold the size the engine
  holds, in the node's own coordinates. A slot that holds no node throws a `SlotError`.
  - Each part is one primitive and how it is painted. A primitive is a rounded rectangle with its
    radius, a rectangle, an ellipse, a circle, or a polygon's points, closed or open. The shell
    draws each primitive as the PixiJS primitive of that kind.
  - A part is painted in one of four ways:
    - `outline`: a content node shape's outline, which the shell fills and borders, or dashes by
      the query's dashes;
    - `inside`: an open line within the outline, a note's fold and a frame's tab, which the shell
      strokes in the border where it draws the outline;
    - `fill`: a primitive the shell fills in the near-black of a node's texts;
    - `stroke`: a primitive the shell strokes in that near-black, with the width the part names.
  - The engine computes every number of a part. These are the radii, the ring and its width, the
    fold, the depth of a point and of a notch, a frame's tab and its cut, and the strokes of an
    actor's and an hourglass's drawing.
  - The engine lays a frame's tab out from its content and the fonts, as `innerOf` lays it out.
  - The colours, the border's width, and how a selected node is outlined stay the shell's.
  - The shell asks `shapeOf` once no view of the engine's buffers is read any more in the frame.
    It asks for each view it binds to another node, draws anew, or resizes. A pan within the
    query asks none.
- **A node's given height:** `givenHeight(slot)` answers the height the node in `slot` is given,
  by its data, a patch, or a resize, or none where it is given none; a slot that holds no node
  answers none. `giveHeight(slot, given)` gives the node that height, or none, as the height its
  data gives, and leaves its box, the buffers, and whether it is resizable as they are.
  - A slot that holds no node, freed or beyond the graph, throws a `SlotError`.
  - A height that is NaN, infinite, or not above 0 throws a `NumberError` of the kind
    `invalidHeight`, as a load refuses such a height as `invalidSize`.
  - A height that puts the node's far side, its `y` plus the height, past the world's limit,
    `WORLD_LIMIT` ([ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md), *World*),
    throws a `NumberError` of the kind `heightBeyondWorld`, naming the slot. A load refuses that
    far side as `beyondWorld` naming `height`, by the same check, and `setFont` a font that lays
    a node out past the limit as `fontBeyondWorld`. A height past the limit is taken where the
    node's far side stays within it, as for a node near `-WORLD_LIMIT`.
  - Each refusal changes nothing.
  - The gesture of a resize in `packages/comb/src/interaction/resize.ts` reads `givenHeight` at
    its press. A release on the box it began at, with no region's size changed, records no change
    ([API-edits-report-companion-moves](API-edits-report-companion-moves.md)). That release calls
    `giveHeight` with what the press read, so the engine holds the given height the store and the
    host's copy hold.
  - A patch of `updateNode` that sets the node's height during the resize takes the gesture, as
    a load or a removal of the node does: the gesture ends without a word and without a give-back,
    and the patched height stands.
- **Exports:** the bridge crate exports these and no others. Each line names the parameters, the
  answer, what the export throws, and the ADR that decides what it does. "Throws" names the
  generated type of the error. A slot crosses as a number, and a list of slots as a `Uint32Array`.
  Beyond what its line names, every export whose answer is a generated type throws a
  `GraphDataProblem` where serde cannot hand the answer back.
  - Limits, each answering a number and throwing nothing: `textLimit()`, `idLimit()`,
    `idBudget()`, `contentBudget()`, `labelLimit()`, `rowLimit()`, `columnLimit()`, and
    `segmentLimit()` ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md),
    [ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md)).
  - Checks before a load, each answering nothing and throwing a `GraphDataProblem`:
    `checkIdBudget(units)`, `checkGraphSize(nodes, edges)`, and `checkContentBudget(units, node)`
    (this ADR).
  - Measures of the engine, each a number in world units: `badgePaddingX()` and `badgePaddingY()`
    ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)), and
    `bandThickness()` ([ARCH-regions-are-container-slots](ARCH-regions-are-container-slots.md)).
  - `new Engine()`: an engine with no graph.
  - `loadGraph(columns…)`: the columns of *Graph data of a load*; answers the number of node slots;
    throws a `GraphDataProblem` (this ADR).
  - `setFont(role, codes, advances, fallback, lineHeight)`: `role` the code of a `RoleCode`;
    answers nothing; throws a `NumberError`
    ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)).
  - `addNode(node, container?, attached?)`: a `NodeInput` and two slots or none; answers the slot
    it chose; throws a `GraphDataProblem`
    ([ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md),
    [ARCH-border-nodes-and-companions](ARCH-border-nodes-and-companions.md)).
  - `heightOf(node)`: a `NodeInput`; answers its height; throws a `GraphDataProblem`
    ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)).
  - `updateNode(slot, id, patch, kept)`: `patch` a `NodePatch`. `kept` is a `Uint32Array` with one
    slot per region of the patch, depth first: the slot of the node's region of that identifier, or
    `NO_SLOT`, `u32::MAX`, for none. It answers a `Removal`, the lists empty for a patch that sets
    no regions, and throws a `GraphDataProblem` or a `SlotError`
    ([ARCH-regions-are-container-slots](ARCH-regions-are-container-slots.md)).
  - `addEdge(edge, source, target, allowLoops)`: an `EdgeInput`; answers the slot it chose;
    `updateEdge(slot, id, patch)`: an `EdgePatch`; answers nothing. Both throw a
    `GraphDataProblem` or a `SlotError`
    ([API-edges-dock-nodes-or-edges](API-edges-dock-nodes-or-edges.md)).
  - `content(slot)`: answers a `NodeContent`; `innerOf(slot)`: answers an `InnerRect`, `x`, `y`,
    `width`, and `height`; `shapeOf(slot)`: answers a `NodeShapeParts`. Each throws a `SlotError`
    (this ADR, [REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)).
  - `contentTexts()`: answers the string of the texts the last query placed (this ADR).
  - `setLabelSize(slot, label, halfWidth, halfHeight)`: answers nothing; throws a `SlotError`.
    `labelPoint(slot, label)`: answers a `WorldPoint`, `x` and `y`, or none, and throws no other
    error.
    `moveLabel(slot, label, x, y)`: answers a `LabelPlace`, `t` and `offset`; throws a `SlotError`
    or a `NumberError` ([API-edges-dock-nodes-or-edges](API-edges-dock-nodes-or-edges.md)).
  - `removalOf(slots)` and `removeNodes(slots)`: answer a `Removal`, its `nodes` and its `edges`,
    each a list of slots; `edgesAt(slots)`, `edgeRemovalOf(slots)`, and `removeEdges(slots)`:
    answer a `Uint32Array` of edge slots. Each throws a `SlotError`
    ([ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md),
    [API-edges-dock-nodes-or-edges](API-edges-dock-nodes-or-edges.md)).
  - `translate(slots, dx, dy)` and `place(slot, x, y)`: answer nothing; throw a `SlotError` or a
    `NumberError` ([API-edits-report-companion-moves](API-edits-report-companion-moves.md)).
  - `resizeNode(slot, handle, from, dx, dy)`: `handle` a `ResizeHandle`, `from` a `NodeBox`, `x`,
    `y`, `width`, and `height`; answers nothing; throws a `SlotError`, a `NumberError`, or a
    `GraphDataProblem` for a `from` that is no `NodeBox`
    ([API-edits-report-companion-moves](API-edits-report-companion-moves.md)).
  - `givenHeight(slot)`: answers a number or none, and throws nothing. `giveHeight(slot, given)`:
    `given` a number or none; answers nothing; throws a `SlotError` or a `NumberError`
    `invalidHeight` or `heightBeyondWorld` (this ADR, *A node's given height*).
  - `regionsOf(slot)`: answers a `Uint32Array`; `regionSize(slot)`: answers a number or none;
    `containerOf(slot)`: answers a slot or none; `moveLine(slot, to)`: answers a number and
    throws a `LineRefusal`; `bandName(name, length)`: answers a string
    ([ARCH-regions-are-container-slots](ARCH-regions-are-container-slots.md)).
  - `borderOf(slot)`: answers a `BorderPlace`, `on`, `side`, and `offset`, or none, and throws no
    other error.
    `slide(slot, x, y)`: answers a `SidePlace`, `side` and `offset`; throws a `SlotError` or a
    `NumberError`. A side is the generated `Side`, by name
    ([ARCH-border-nodes-and-companions](ARCH-border-nodes-and-companions.md)).
  - `containerAt(x, y, dragged)`: answers a slot or none; throws a `SlotError` or a
    `NumberError`. `moveInto(slot, container?)`: answers nothing; throws a `SlotError` or a
    `ContainerError` ([ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md)).
  - `query(rect, level, pixel, labelReach)`: `rect` a `RectInput`, `level` a `DetailLevel`;
    answers a `MeshDetail`; throws a `NumberError`. `meshAt(slots, also, rect, level, pixel)`:
    answers a `MeshDetail`; throws a `SlotError` or a `NumberError`. `drawnEdges()`: answers
    nothing ([REN-virtualized-nested-scene](REN-virtualized-nested-scene.md),
    [REN-moving-layer-uploads-each-change](REN-moving-layer-uploads-each-change.md)).
  - `hit(x, y, pixel, level, connectors, selected?)`: answers a `Hit`; throws a `NumberError`
    ([REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md)).
  - `originX()` and `originY()`: answer a number each (this ADR, *Origin*).
  - `indexBuilds()`: answers how often the engine built its spatial index since the graph was
    made, the load's build included. The number wraps at 2^32, and the export throws nothing.
    The benchmark reads it before and after a gesture through `indexBuilds` of `comb/testing`
    ([ARCH-engine-edits-nested-graph](ARCH-engine-edits-nested-graph.md)).
  - The buffers of *Streams*, each read through `<name>Ptr` and `<name>Len`: `positions`, `sizes`,
    `visibleContainers`, `visibleNodes`, `visibleEdges`, `visibleLabels`, `labelPoints`,
    `edgeEnds`, `drawnEdges`, `movingEdges`, `meshEdgeStarts`, `contentBounds`, `contentRects`,
    `contentKinds`, `contentRoles`, `contentColors`, `contentBarBounds`, `contentBars`,
    `contentBarColors`, `contentPartBounds`, `contentParts`, `contentPartEnds`,
    `contentArrowBounds`, `contentArrows`, `contentTextBounds`, `dashBounds`, and `dashes`; and
    `mesh`, whose `meshPtr(of, buffer)` and `meshLen(of, buffer)` take a `MeshOf` and a
    `MeshBuffer`.
- **Origin:** each query chooses a world point near its rectangle. The vertex positions and label
  points it writes are their `f64` values less that point, rounded to `f32` only then, so their
  rounding is that of their distance from the rectangle. The origin is the rectangle's centre
  snapped to a grid whose side is the smallest power of two at least the rectangle's larger side,
  then taken to the nearest `f32`, so that it holds exactly in both; the origin of a rectangle that
  is not finite is (0, 0). It crosses as two `f64`, read through `originX` and `originY` after the
  query as its buffers are. Node positions and the ends of inspection cross as the engine keeps
  them, without an origin. The shell draws the relative streams at the origin, as
  [REN-virtualized-nested-scene](REN-virtualized-nested-scene.md) (*The world at the query's
  origin*) places the world.
- **Slots:** the engine knows nodes and edges by slot only. The TypeScript side keeps the map
  from identifiers to slots; `loadGraph` resolves edge ends from identifiers once, while it loads,
  and keeps no map. Every later call into the engine names slots.
- **Views:** `bridge` never keeps a typed-array view across a call into the engine; it creates
  each view from the engine's pointer and length after the call.

**Out of scope:** the content of the types, which the goals they serve decide; when slots are
compacted after deletions; moving the engine into a worker; where a lone surrogate is detected,
which [ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md) decides; columns for a
single edit; the elements, their fields, the default of a field, and the numbers of the limits,
which [REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md) decides. A field a
later decision adds to a kind of node content crosses in the column this clause gives a field of
its type: a string it shows among the texts, one it names among the names, a number or a code in a
column per element.

## Latitude

None.

## Alternatives considered

Structured data:

- **TypeScript types written by hand with a round-trip test** — no dependency, but two
  definitions of every type, and the test catches a drift only for the examples it sends.
- **tsify-next** — a fork of tsify; its last release is from 2025-04, while tsify itself released
  in 2026-08.
- **tsify's `from_wasm_abi` attributes** — less code at each export, but deprecated, and a failed
  conversion throws and leaks memory, against Q-7.
- **Every type deriving `Serialize`, `Deserialize`, and `Tsify`** — one rule for every type, but a
  type the engine only takes needs no `Serialize`, and one it only hands back no `Deserialize`.
- **FlatBuffers built in a reused builder in WebAssembly memory** — read without a copy, one schema
  for both languages, and a verifier for untrusted buffers; but the constraint names
  serde-wasm-bindgen, graph data from the host application would be rebuilt into buffers in
  TypeScript at about the cost it saves, the hot paths already cross as typed arrays, and `flatc`
  would join the toolchain with its version tied to two runtime libraries.

Graph data of a load:

- **Every field through serde-wasm-bindgen** — one form for every crossing; but the cost per
  field raised the 7763's median first frame from 378 to 480 ms, past its baseline's margin.
- **Keeping serde-wasm-bindgen with cheaper checks** — checking each field while it is read,
  building the store's maps in one loop each, and a cheap test before the search for lone
  surrogates. They save some 5 to 7 ms of the 57 ms on the CPU path; the conversion's cost per
  field stays.
- **Accepting the cost** — Q-2's 1 s holds with room on the runners; but the gate of the 7763
  stays red, or its baseline is retaken at the slower load and forgets a cost the load does not
  need.
- **A side left out read as the default in the bridge crate** — two strings fewer per edge, but
  [API-edges-dock-nodes-or-edges](API-edges-dock-nodes-or-edges.md) and
  [ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md) have `api` fill in the
  defaults before the bridge, so that the store keeps what the bridge checked.
- **Strings through serde-wasm-bindgen, numbers and enumerations as columns** — less to change,
  but identifiers, texts of content, and label texts are the costly fields; most of the cost
  stays.
- **Columns for all graph data, single edits and patches too** — one path for every crossing, but
  a single edit crosses one item, where the conversion costs microseconds; a patch has keys a
  column cannot mark absent without a mask of its own.
- **UTF-8 bytes and byte offsets** — what Rust reads natively, but the shell would encode each
  column and count bytes per value, while a JavaScript string has its boundaries in each value's
  `length` and crosses in one copy; the limits are in UTF-16 code units, which the boundaries then
  carry without a count in Rust.
- **Lone surrogates detected in the bridge crate** — cheap with one string per column, but
  [ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md) assigns that refusal to
  `api`.
- **Only the lengths of label texts** — the engine keeps none, but
  [ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md) has every field cross the
  bridge and be checked there.
- **A `Vec<String>` per column** — no boundaries to compute or map, but wasm-bindgen hands each
  element over as a string of its own, one copy and one allocation per value.
- **One packed buffer for all columns** — one copy instead of one per column, but a layout of
  offsets written by hand on both sides that no generated type checks, for a handful of copies.
- **Every value refused by its type moved into the first pass** — one mechanism for every field,
  but it would change which refusal a load names for a label text, a string of content, or a
  background.
- **A load with no height column, a node's height from its content alone** — one field fewer; but
  G-14 to G-19 give a node a height of its own, which a resize leaves and a load of the host's copy
  has to restore.
- **One edge label per edge, found by its edge's slot** — one column per field of a label; but
  G-19 gives an edge a list of edge labels, so a found label is its edge's slot and its place in
  that list.
- **The found nodes as one list** — one buffer; but
  [REN-virtualized-nested-scene](REN-virtualized-nested-scene.md) draws containers in a layer of
  their own, so a query hands back the containers and the other nodes as two lists.

Node content of a load:

- **Content through serde-wasm-bindgen beside the columns** — the nested shape crosses as written,
  but every field of every element pays the cost per field, several times that of a load of
  titles.
- **Content as one JSON string** — one copy, but the specification forbids JSON strings across the
  bridge, and the string would itself need pieces.
- **Columns for `text` only, the other kinds through serde-wasm-bindgen** — fewer columns, but every
  node of G-9 holds badges, progress bars, or metrics, and a load would cross in two forms at once.
- **One string column per field of every kind** — each column says what it holds, but most values
  are empty, every column needs its boundaries and validity bytes, and a load crosses in many more
  copies. Two columns, split by whether a string is shown, keep one limit and one layout path for
  every string drawn.
- **Every string of an element in one column** — one column fewer, but a name is never laid out,
  and the engine's layout would skip names inside the column it reads.
- **A decision of the columns per kind, as each kind is built** — but each kind would wait on an
  ADR of its own, and the shape of the columns could drift kind by kind.
- **The snapshot refusing a form it cannot flatten itself** — no position to hand over; but
  [ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md) puts the checking of graph
  data in the bridge crate, and `api` refuses only what its map of identifiers knows and what the
  bridge cannot see.

The pieces of a string column:

- **One string per column** — one copy and no piece boundaries, but a column within the limits
  exceeds V8's maximum string length, and the load is refused as malformed.
- **Lower limits** — a bound on a load's code units so that each column fits one string; but it
  refuses loads that cross as a string per value, and the bound would follow the smallest engine's
  string length, which no specification names.
- **Pieces only for texts of content and label texts** — but two forms of string column, and a
  rule tying the form of a column to a budget that a later ADR may raise.
- **Pieces of at most a number of values** — simpler to cut, but the length that matters is the
  string's, which a number of values bounds only through the longest value.
- **Pieces at the engine's own limit** — fewer pieces, but the limit differs between engines and
  versions and no interface reports it; 2^28 lies at half of V8's, the smallest of the three.
- **UTF-8 bytes in a `Uint8Array`** — no string length at all, but the shell would encode each
  column with `TextEncoder`, and the boundaries would be needed in bytes and in UTF-16 code units
  at once.

The columns of the corpus:

- **The shell's columns as fixtures alone** — but the tests' own writer, which the property tests
  keep, drifts from the shell's unnoticed.
- **Equal columns alone** — but the refusals stay decided on the tests' writer, not on what the
  shell hands over.
- **No writer in the bridge crate's tests** — some 940 lines fewer, but the property tests of
  *Malformed data* write random graph data as columns, which no fixed corpus replaces.
- **The fixtures as JSON** — but the bridge crate reads JSON only through `serde_json`, which
  `scripts/check-dependencies.sh` refuses in the crate.
- **A text format of the crate's own** — no dependency, but a reader of some 60 to 80 lines and an
  escape of strings kept in step in both languages.

The store's copy of a node's size:

- **The store keeps the width and follows each change of the engine** — a width read without a
  call into the engine; but `api` copied it back after a load, an addition, a patch, and a resize,
  and a resize changes it in every frame before its release, so each reader had to know which of
  the two copies was current.

A node shape's parts:

- **The shell keeps its copy of the numbers, `innerOf` drawing a frame's tab** — no export beyond
  `innerOf`, but two copies of each radius, fold, depth, and proportion, which drift apart
  unnoticed; a test that read both sources caught one constant only.
- **The parts in buffers the query writes** — no call per node, but four or more exports, every
  found node's parts computed on every query whether its view changed or not, and the moving layer
  drawing node shapes.
- **A flat `Float64Array` of coded parts** — no objects built per part, but a decoder written by
  hand in `packages/comb/src/bridge`, and a TypeScript type that is not the generated one.
- **The outline as a polyline, as the dashes are laid** — one form for every node shape, but the
  shell would draw a flattened curve where PixiJS draws an ellipse and a rounded corner exactly, and
  the filled and captioned node shapes have no outline.

Answers and codes:

- **Answers as arrays of numbers, removals led by their count of nodes** — no object per drag
  frame, one copy per removal; but a decoder by index in the bridge, which a reordered field breaks
  unnoticed. `hit` already builds one object per pointer move, and a removal is one edit, not a
  frame.
- **Codes as numbers written in both languages, a side decoded by a table written by hand** — no
  export of an enumeration; but a reordered `SideCode` changed what the shell drew, and no build
  or test failed.
- **Codes as tsify string enumerations** — names on both sides, but a string cannot be written into
  a `Uint8Array` column.
- **`kept` as a list of slots or none, through serde** — no sentinel, but serde for a parameter
  whose sentinel the column of a node's container already uses.
- **Exports named only in the doc comments of `lib.rs`** — no list to keep, but an export the ADR
  does not name departs from it unseen, as `updateNode`'s `kept` did.

A node's given height:

- **Nothing given back** — no export; but a release on the box the resize began at leaves the
  engine holding a given height the store and the host's copy do not, and a later edit or a load
  of the host's copy lays the node out differently.
- **The engine remembers the given height itself** — no new export; but it is hidden gesture state
  in the engine that a load, an `updateNode` of the height, or a removal whose slot is reused can
  make stale, and a stale record can still restore a wrong height.
- **A release on the box it began at tells `nodeResized`** — no export; but the user changed
  nothing, and the host would keep a height the user never chose, a node given none among them.
- **`giveHeight` takes 0** — but a load refuses a height not above zero as `invalidSize`, and
  `givenHeight` never answers one, so the two rules would differ for nothing.
- **The height alone held to the world's limit** — but a load takes a node at `y = -WORLD_LIMIT`
  with a height up to twice the limit, since it checks the far side, and a resize can leave such a
  height, so the release would throw on a height the engine holds.
- **A height patch during a resize left to the release** — but the release would give back the
  height read at the press over the height the host set, which the host's copy then holds and the
  engine does not.

Streams:

- **serde-wasm-bindgen for the streams too** — it builds a JavaScript array element by element on
  every crossing.
- **`js_sys::Float32Array::view`** — a view created on the Rust side; it is `unsafe`, still detaches
  on growth, and the pointer and length are simpler to hold in one place.

Precision far from the world's origin:

- **Leaving it** — nothing to build, but up to 8 px at ±5e7 at a scale of 4, against Q-4, while
  the query reports the mesh complete.
- **Vertices in `f64`** — no origin, but 32 instead of 24 bytes of attributes per vertex, about 34
  MB more at the mesh budget; WebGL2 and PixiJS take `f32` attributes only, so the shell would
  subtract an origin vertex by vertex in JavaScript, and the GPU's transform rounds as before.
- **Splitting precision in the shader** — each position as two `f32`, as CesiumJS does: no origin,
  but twice the attributes, a custom shader for every layer, and nothing for the Canvas 2D fallback
  of [REN-webgl2-or-canvas-fallback](REN-webgl2-or-canvas-fallback.md), which runs no shader.
- **The rectangle's centre as the origin, unsnapped** — the smallest distances, but the origin
  moves with every query, and every bound view's transform with it; the snapped origin changes
  only where the centre crosses into another cell of its grid.
- **An origin the shell chooses and passes to the query** — the same arithmetic, but the rule would
  live in the shell, which holds no geometry
  ([ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md)), and outside the engine's
  tests.

The count of index builds:

- **The count in the test-mode build alone** — no export in the release build, but the benchmark
  refuses a build in test mode, since that build grows the engine's memory before every call and
  no number of it holds.
- **A Rust test that counts the builds of a gesture** — no export, but it counts on a graph built
  for the test, not on the graph and the gestures the benchmark times.
- **Frame times alone** — no count to keep, but a slow frame does not tell a rebuild from other
  cost.
- **The bridge as it stood, with no export of the count** — every other clause of this decision,
  without `indexBuilds()`. It did not stand: a benchmark run that missed its margin could not
  tell a rebuild of the index from other cost.

## Sources / Prior art

- serde-wasm-bindgen — <https://github.com/RReverser/serde-wasm-bindgen>; on crates.io its
  latest release is 0.6.5, from 2024-02-27, with 1,135 dependent crates; its repository has
  commits through 2025-10 and issues opened through 2026-01, and no statement about its
  maintenance (checked 2026-10-17).
- wasm-bindgen guide, *Arbitrary data with Serde* —
  <https://rustwasm.github.io/docs/wasm-bindgen/reference/arbitrary-data-with-serde.html>:
  serde-wasm-bindgen is the preferred approach, the JSON-based `serde-serialize` feature is
  deprecated, and serde-wasm-bindgen makes many calls between Rust and JavaScript.
- wasm-bindgen changelog — <https://github.com/wasm-bindgen/wasm-bindgen/blob/main/CHANGELOG.md>:
  `TryFromJsValue` extended, for `Vec<T>` in 0.2.122.
- tsify — <https://github.com/madonoharu/tsify>: the `js` feature, the default `json` feature,
  and `Ts<T>` replacing the deprecated ABI attributes; on crates.io 0.5.8, updated 2026-08-23
  (checked 2026-10-17). tsify-next — <https://github.com/siefkenj/tsify>, 0.5.6, updated
  2025-04-20.
- MDN, `WebAssembly.Memory.prototype.grow()` —
  <https://developer.mozilla.org/en-US/docs/WebAssembly/Reference/JavaScript_interface/Memory/grow>:
  growing detaches the previous `ArrayBuffer`.
- glTF extension CESIUM_RTC —
  <https://github.com/KhronosGroup/glTF/blob/main/extensions/1.0/Vendor/CESIUM_RTC/README.md>:
  positions relative to a centre so that 32-bit floats suffice, and the centre's translation
  computed on the CPU in double precision into the model-view matrix (checked 2026-10-23).
- PixiJS 8.22.0, `GlobalUniformSystem` and `MeshPipe`: `uWorldTransformMatrix` and
  `uTransformMatrix` are `mat3x3<f32>` uniforms, the second a mesh's transform within its render
  group (read in the installed package, 2026-10-23).
- The JavaScript glue wasm-bindgen 0.2.129 generates for the engine, `packages/comb/wasm/engine.js`
  (read 2026-10-26): `passStringToWasm0` hands a string to Rust in one copy, and a typed array
  crosses as one copy into memory the engine allocates (`passArray32ToWasm0`); serde-wasm-bindgen's
  reads of a field go through `Reflect.get` in the same glue.
- js-sys 0.3.106, `JsString::is_valid_utf16`, `JsString::iter`, and `JsString::char_code_at`
  (read in the installed crate, 2026-10-26): a Rust string made from a JavaScript string holds
  U+FFFD for a lone surrogate, and the lossless way is the code units, one call to JavaScript
  each.
- MDN, *String: length* —
  <https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String/length>:
  V8 2^29 − 24 code units on 64-bit platforms, SpiderMonkey 2^30 − 2, JavaScriptCore 2^31 − 1;
  ECMAScript itself allows 2^53 − 1 (checked 2026-10-29).
- SpiderMonkey, *Constraints* —
  <https://searchfox.org/firefox-main/source/js/src/doc/constraints.md>:
  `JS::MaxStringLength`, 2^30 − 2 (checked 2026-10-29).
- V8, *[ptr-compr] Bump max string length to ~2\*\*29* —
  <https://chromium.googlesource.com/v8/v8/+/refs/tags/8.1.307.5%5E> (checked 2026-10-29).
- [REN-node-content-and-outline-hits](REN-node-content-and-outline-hits.md): the six elements and
  their fields (*Elements*), content in place of the title and the height, and the limits a load's
  content is checked by (*Limits*); with the feature spec of node content and its tickets 01 to
  06, which gave a badge's colour as an integer from 0 to 0xFFFFFF, a progress bar's fractions as
  finite, not negative, and summing to at most 1, and a trend's direction as up, down, or flat
  (read 2026-10-30).
- The Benchmark workflow's runs on the AMD EPYC 7763: run 40232945159 at `fa46fe6`, 366 to 391 ms
  with only the fields the engine keeps crossing, and run 40212350295 at `cf835ef`, 478 to 500 ms
  with every field crossing through serde-wasm-bindgen; and the CPU timing of the same two commits'
  load in headless Chromium, 2026-10-26, which puts the difference in the conversion of the batch.
- The load of 600,000 nodes with titles of 1,000 code units, and of 600,000 edges with label texts
  of 1,000 code units, in headless Chromium at `c3766a4` and on the branch of the edge columns,
  2026-10-29: 1.9 and 2.5 s with a string per value, refused with one string per column.
- `packages/comb/src/render/nodes.ts` and `crates/engine/src/shape.rs` as they stood on
  2026-11-28, with the numbers of each node shape in both (read on 2026-11-28).
- The draft of `givenHeight`, `giveHeight`, and the gesture's give-back that found a release on the
  box a resize began at leaving the engine's given height (read on 2026-11-29).
- The backlog entry on Q-1 and Q-2 unmeasured after the UML diagrams, which the baselines of
  2026-12-06 closed, and `crates/engine/src/graph/index.rs` with its counter of builds under
  `#[cfg(test)]` (read on 2026-12-03).

## Consequences

- Negative / trade-offs: the release build of the engine counts every build of its index, one
  addition to a `u32` per build, which a build's cost outweighs by far.
- Positive: one definition of every structured type, in Rust; the TypeScript side cannot drift,
  and malformed graph data comes back as a typed error the host application can show.
- Positive: a load crosses in a fixed number of copies, one per column, whatever the number of
  nodes, edges, rows, elements, and segments, so every field crosses for its check
  ([ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md)) without a cost per field.
  Every load within the limits crosses in every evergreen browser whose maximum string length is at
  least 2^28 code units.
- Positive: dragging moves numbers through shared memory without building JavaScript objects,
  which is where Q-1 is most at risk; and an edge or a label far from the world's origin is drawn as
  precisely as one near it, on the GPU too, with no more bytes per vertex.
- Positive: every number of a node shape lives in `crates/engine/src/shape.rs`, so a node shape is
  drawn where its hit test and its crossing lie.
- Positive: the bridge decodes no answer by index and holds no number of a code, so a reordered
  field or variant in the bridge crate changes nothing the shell draws.
- Positive: a resize released where it began leaves the engine's given height as the store and the
  host's copy hold it, so a later edit changes nothing the host application is not told, and a load
  of the host's copy lays the node out as the engine does.
- Negative / trade-offs: two forms of crossing to learn, and slot bookkeeping in the bridge. A load
  and a single edit cross in two forms, so the bridge crate keeps one check per rule behind both,
  or the two drift. The snapshot builds both the columns and the objects the store keeps.
- Negative / trade-offs: `loadGraph` takes many column parameters, and the bridge crate's check
  that they fit together grows with every column; a column that disagrees with the kinds can only
  be refused as malformed. The code of the columns joins the bundle Q-3 bounds at 300 kB.
- Negative / trade-offs: a string column crosses in one copy per piece; the bridge crate maps
  boundaries piece by piece. Q-7 bounds the columns only through the limits, so the numbers the
  bridge crate states keep a load's columns within what WebAssembly's memory holds.
- Negative / trade-offs: the bridge crate's tests keep their own writer of the columns, held to the
  shell's only for the cases the corpus holds. A change of what the shell writes rewrites
  `corpus.rs.in` in the same commit.
- Negative / trade-offs: a drag of a border node, of a label, and a resize each build one small
  object per frame through serde, and a view drawn anew costs one call to `shapeOf`; the browser
  tests of the frame's work hold Q-1. A resize calls into the engine at its press and at a release
  that changed no box.
- Negative / trade-offs: every export added later joins *Exports* in a commit of ADRs first, or a
  test of the bridge crate fails.
- Negative / trade-offs: the streams of a query mean nothing without its origin; inspection adds
  the origin back. The origin bounds the rounding of vertices near the rectangle, not of every
  vertex the mesh holds ([REN-virtualized-nested-scene](REN-virtualized-nested-scene.md),
  *Consequences*). Distances along a path cross as `f32` from the path's source and round by up to
  2^-24 of their value, 0.5 px at 2^23 px along a path, beyond Q-4's 2^21 px for dashes. The
  particles of the far level keep the rounding of their container's transform on the GPU.
- Negative / trade-offs: serde-wasm-bindgen has had no release since 2024-02, and the specification
  assumes it stays maintained. If it is abandoned, the way out without a change of the
  specification is wasm-bindgen's own `TryFromJsValue` and exported structs, at the cost of more
  code for nested data such as node content.
- Follow-ups: when slots are compacted after deletions; whether the engine moves into a worker;
  watching serde-wasm-bindgen's maintenance; whether the bridge crate detects lone surrogates
  itself, which would change
  [ARCH-one-workspace-per-example](ARCH-one-workspace-per-example.md)'s clause on what the bridge
  cannot see.

## Enforcement

Each test below cites this ADR with `Verifies: API-bridge-counts-index-builds`.

- **The count of index builds:** a test in `packages/comb/src/bridge/bridge.test.ts` loads one
  node and asserts that `indexBuilds` answers 1. It answers 1 after a second node and 2 after a
  third, which passes twice the count the index was built for. A new load answers 1 again.
- **A node's given height:** a test in `crates/engine-wasm/src/lib.rs` resizes a node by
  `resizeNode`, gives it back none and then a height by `giveHeight`, and asserts that
  `givenHeight` answers each, that the buffers hold the box as before, that a height that is
  NaN, infinite, 0, or negative is refused as `invalidHeight`, and one just past the far side's
  bound as `heightBeyondWorld`, each changing nothing; a test there gives a node at
  `-WORLD_LIMIT`, whose height lies past the limit, its height back after a resize and refuses one
  that puts its far side past the limit; the freed-slot test there asserts that `givenHeight`
  answers none for a freed slot that held a given height and one beyond the graph, and that
  `giveHeight` throws a `SlotError` for each; a test in
  `packages/comb/src/bridge/bridge.test.ts` asserts `{ kind: "invalidHeight" }` and
  `{ kind: "heightBeyondWorld", slot }` through the bridge; tests in
  `packages/comb/src/api/changes.test.ts` assert that a resize of a node near `-WORLD_LIMIT`
  released where it began throws nothing and tells nothing, and that a patch of a node's height
  during its resize takes the gesture, which gives nothing back, where a patch of its content
  does not;
  and a test in `packages/comb/src/api/changes.test.ts` resizes a node given no height and one
  given a height below its content's out and back to the box they began at, and asserts that no
  change is told and that, after content that needs less, each lays out as a twin never resized,
  the copy `applyChange` keeps holding no height for the first and the engine's for the second.

- **A node shape's parts:** a test in `crates/engine/src/shape.rs` asserts, for every node shape at
  sizes square, wide, tall, small, and large, that its parts lie on the outline its hit test, its
  crossing, and its dashes use, and that a note's parts follow its fold; a test in
  `crates/engine-wasm/src/lib.rs` asserts that `shapeOf` refuses a slot that holds no node and hands
  a frame's tab as `innerOf` lays it out; a test in `packages/comb/src/render/` asserts that the
  shell's drawing holds no number of a node shape; the browser tests of the node shapes in
  `examples/metric-tree/e2e/` assert what the canvas draws of each.
- **Exports:** a test in `crates/engine-wasm/src/lib.rs` reads the exports of every source file
  of the crate, its functions, its methods, and its enumerations, and fails on a `wasm_bindgen`
  attribute it cannot read. It asserts that *Exports* or *Codes* names each export, a buffer by its
  name before `Ptr` and `Len`, and that each call and each buffer *Exports* names is an export.
- **Answers and codes:** a test in `packages/comb/src/bridge/` asserts that no file of the bridge
  holds a table of number literals. The tests of `borderOf`, `slide`, `labelPoint`, `moveLabel`,
  `innerOf`, and the removals in `crates/engine-wasm/src/lib.rs` and
  `packages/comb/src/bridge/bridge.test.ts` read each answer by its fields; tests in
  `crates/engine-wasm/src/graph_data/` assert that `divide_of` and `Given::of_bits` read every
  variant of `DivideCode` and `GivenBit`.
- **The store keeps no size:** a test in `packages/comb/src/store/store.test.ts` loads, adds, and
  patches nodes that have a width and a height, records a resize, and asserts that no node view
  of the store holds a width or a height.

- **Malformed data:** the tests of `crates/engine-wasm/src/graph_data.rs` send
  malformed graph data of each kind Q-7 names through every export that receives graph data and
  assert a typed error and no panic; the property tests of `crates/engine-wasm/src/properties.rs`
  also cite Q-7. The property tests generate a load as columns, a value of the wrong type at any
  position among them, and assert that the bridge crate refuses it exactly as the oracle refuses
  the same graph data; they generate node content of every kind the snapshot codes, with values
  of the wrong type, shapes it cannot flatten, and lengths past each limit at any position, and
  assert that the load is refused exactly as the oracle refuses the same content, and accepted
  where the oracle accepts it.
- **Columns:** tests of `crates/engine-wasm/src/graph_data.rs` assert that a load refuses,
  for each field of a node and of an edge, a value its rules refuse, naming the list, the node or
  edge, and the field, and that the order of the two passes holds: node 0 with
  `x: Infinity` beside node 5 whose text of content holds a lone surrogate is refused as
  `nonFiniteCoordinate` for node 0, and a missing text as `invalidContentText`. A browser test in
  `examples/metric-tree/e2e/malformed.spec.ts` loads graph data through the public interface with
  a refused value in each field, a text of content of 1,001 UTF-16 code units and an identifier
  of 257 among them, and asserts the refusal. A test in `packages/comb/src/bridge/bridge.test.ts`
  asserts that a load's strings are read back exactly, strings outside the Basic Multilingual
  Plane among them, and that two identifiers cut inside a surrogate pair side by side are refused
  for their length. A type test in `packages/comb/src/bridge/snapshot-only.test.ts` pins the
  generated parameter types of the engine's `loadGraph`, pieces of strings and typed arrays, no
  `GraphBatch`, and no title column, so that a load cannot be handed over as a
  serde type. A test in `packages/comb/src/bridge/bridge.test.ts` cuts columns with a small bound
  on a piece and asserts that every piece ends where a value ends and that the values are read
  back exactly; tests in `crates/engine-wasm/src/graph_data.rs` assert that a piece ending inside
  a value, and pieces whose lengths do not sum to the last boundary, are refused as malformed; and
  a browser test in `examples/metric-tree/e2e/malformed.spec.ts` loads 600,000 nodes, each with
  one text of 1,000 code units, and 600,000 edges with label texts of 1,000 code units through
  the public interface and asserts that both load.
  A corpus of graph data in `packages/comb/src/bridge/corpus.ts` holds these cases:
  - one per field of a node and of an edge that the shell refuses by its type;
  - a node that is no border node and gives `side`, and one that gives `offset`;
  - a load that the bridge accepts.

  `bun run corpus`, the script `packages/comb/src/api/corpus.ts`, writes the columns of each case,
  as `columns.ts` writes them, into `crates/engine-wasm/src/graph_data/corpus.rs.in`. A test in
  `packages/comb/src/bridge/corpus.test.ts` fails when that file differs from what the writer
  writes now. It never writes the file. It also asserts the refusal of each case through the
  bridge. Tests in `crates/engine-wasm/src/graph_data/corpus.rs` load the columns of each case
  from that file and assert the same refusal. They also assert that the columns the bridge crate's
  tests write equal the shell's. The tests' writer reads each item as `api` hands it to `addNode`
  or `addEdge`. A node shape, an outline, and a side of another type are the exception. The
  tests' writer cannot tell such a value from a string that names none.
- **Content columns:** a test in `packages/comb/src/bridge/bridge.test.ts` cuts the content
  columns of a load whose nodes hold elements of several kinds, rows of several columns, and
  strings outside the Basic Multilingual Plane, and asserts that the boundaries, the codes, the
  numbers, and the strings are read back exactly per node, row, and element. Tests of
  `crates/engine-wasm/src/graph_data.rs` assert each content refusal with its kind and what it
  names: `invalidContentShape` for a row, an element, a progress bar's segments, and a segment at
  a known node, row, and column, and a position that names no row or column refused as malformed;
  `tooManyRows`, `tooManyColumns`, `invalidElementKind`, `invalidWeight`, `invalidRole`,
  `invalidDirection`, `invalidContentText`, `contentTextTooLong`, `contentBudgetExceeded`,
  `invalidContentColor`, `tooManySegments`, `invalidFraction`, and `fractionsPastOne`, each at and
  past its bound; and content columns that do not fit together, a presence or validity byte above
  1, and a code that is no code, refused as malformed. Tests there also assert that, with the
  budget lowered, an `addNode` and an `updateNode` that would pass it are refused as
  `contentBudgetExceeded` naming the node and change nothing, a patch of as many code units or
  fewer is taken, and a removed node's code units are free for a node added after it; a property
  test of `crates/engine-wasm/src/properties.rs` runs loads, additions, updates, and removals and
  asserts after every step that the engine's count is the code units of content the graph holds.
  The type test in `packages/comb/src/bridge/snapshot-only.test.ts` pins the content columns among
  the parameter types of `loadGraph`. Tests of `crates/engine-wasm/src/lib.rs` and
  `packages/comb/src/bridge/bridge.test.ts` assert the sizes, the placed rectangles, the roles, and
  the drawn texts a query hands back, a patch of `updateNode` laid out anew, and the content
  `content` builds; the property tests of `crates/engine-wasm/src/properties.rs` lay out and draw
  every load they accept and read each of its texts back.
- **Views:** a test in `packages/comb/src/bridge/bridge.test.ts` grows the engine's memory between
  two calls and asserts that the positions read afterwards are the ones written.
- **tsify:** `scripts/check-dependencies.sh` fails when `crates/engine-wasm/Cargo.toml` enables
  tsify's default features or depends on `serde_json`; its self-test cites this ADR.
- **Detail:** a test in `crates/engine-wasm/src/lib.rs` queries a small graph and asserts
  *complete*, and queries a graph at the limit of a load, 1,000,000 curved edges, whole at the far
  level, where its full mesh passes the budget, and asserts *coarsened*.
- **Origin:** tests in `crates/engine/src/graph/query.rs` assert the origin of a rectangle far from
  the world's origin, that it stays across a pan shorter than half its grid, and that the vertex
  positions and label points of a query there, with its origin added back, lie within a sixteenth of
  a world unit of those of the same graph moved near the world's origin.
- **On screen:** a Playwright test in `examples/metric-tree/e2e/far-from-the-origin.spec.ts` loads
  an edge from (5e7, 0) to (5e7 + 300, 200), shows it at a scale of 4, and asserts that every
  vertex the edges layer draws, on screen as the shader computes it in `f32` from the buffers and
  transforms PixiJS uploads, lies within a quarter pixel of the same edge drawn near the world's
  origin, the engine's `f64` stroke shifted; and again after a pan within the culling margin that
  moves the world without a query. With the origin left at (0, 0) it fails. It also
  `Verifies: Q-4`.
- **The first frame:** the comparison step of `.github/workflows/benchmark.yml`, which fails when
  the median first frame of the runner's kind exceeds its baseline under `bench/baselines/` by more
  than the margin, cites this ADR and [DEV-bun-vite-wasm-pack](DEV-bun-vite-wasm-pack.md);
  on the AMD EPYC 7763 its
  baseline holds 458 ms. It cites no Q-2, which is defined on the reference machine. A number of
  the workflow decides the goal, not a test of the suite: the workflow runs weekly and on demand, so
  a load that grows slow again is found at its next run, not in the pull request.
- **The columns of nesting:** the property test of the bridge crate generates the fields G-14 to
  G-19 add, values of another type, a container that names no container, a cycle, a border node
  attached to a border node, and an end on an edge with a path parameter outside 0 to 1 among
  them, and asserts each refusal and that a valid load crosses them unchanged; it generates
  regions that do not add up and asserts that the divided node grows or its last region takes the
  rest; a test asserts that a height below the content's is raised to it, and a browser
  test that a query returns containers and the other nodes as two lists.
