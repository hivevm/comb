# Architecture — Comb

> The system **as it stands today**: the parts it is built from, what each is responsible for, and
> how they fit together. It holds no rule and no decision. It names the ADR behind each structural
> choice; where it disagrees with an accepted ADR, the ADR is right and this document is stale. It
> is updated in the same change as the structure it describes
> ([NUC-documents-are-fixed](adr/NUC-documents-are-fixed.md)).
>
> **Last design revision:** 2026-12-31, due after 50 changes. The number is this project's to set
> ([NUC-design-is-revised §4](adr/NUC-design-is-revised.md)).

## Context

```
 host application (its HTML sidebar, palette, persistence)
        │  graph data and edits in; changes, selection,  ▲
        │  and veto questions out                        │
        ▼                                                │
 ┌──────────────── packages/comb (TypeScript) ──────────┴──┐
 │ api → store ← interaction        render (PixiJS, WebGL2) │
 │              bridge ──────────────────────────────┐      │
 └──────────────────────────────────────────────────┼──────┘
                                                    ▼
 ┌──────── crates/engine-wasm → crates/engine (Rust, WebAssembly) ┐
 │ node positions and sizes, edges, spatial index, edge paths      │
 └────────────────────────────────────────────────────────────────┘
```

Graph data from the host application is untrusted, and every field of it crosses the bridge before
the store keeps any of it. The bridge crate refuses, each with a typed error: a field that is
missing or holds a value of another type, naming the node or edge by index, and by identifier where
it has one, the field, and what the field expects in plain words (`invalidField`); graph data that
is no object of node and edge lists of objects, as malformed; coordinates, sizes, and dash patterns
that are not finite as the engine keeps them (`f32`), negative sizes, a dash that is not positive or
a negative gap, a node whose coordinate or far side (`x + width`) lies more than the world's limit,
2^120 world units, from the origin, and a label offset beyond it (`beyondWorld`), naming the node or
edge and the field, duplicate node or edge identifiers, edges to missing nodes, an edge that still
carries `label`, which its list `labels` replaced (`invalidField`), two labels of one edge of one
identifier (`duplicateLabel`) and more than 8 labels on one edge (`tooManyLabels`), non-finite label
placements, each label's refusal naming the edge and the label, a colour that is not an integer from
`0` to `0xFFFFFF`, a text of node content, an action's identifier (`id`), an icon's name (`name`),
or a label text that is not a string or longer than 1,000 UTF-16 code units, node content that is no
list of rows, a row that is neither a list nor the string `"separator"`, or an element that is no
object (`invalidContentShape`, naming
the node, row, and column), more than 8 rows or a row of more than 6 columns, an element of a kind
other than `text`, `action`, `badge`, `progress`, `metric`, and `icon`, a weight that is not a
positive finite number, a role of a text other than `title`, `body`, and `caption`, a trend's
direction other than `up`, `down`, and `flat` or a trend that is no object (`invalidDirection`), a
badge's, a trend's, or a segment's colour that is not an integer from `0` to `0xFFFFFF`
(`invalidContentColor`), a progress bar's segments that are no list or a segment that is no object
(`invalidContentShape`), more than 8 segments (`tooManySegments`), a segment's fraction that is
negative or not finite (`invalidFraction`) and fractions that sum past 1 (`fractionsPastOne`), each
naming the segment where it names one, the texts and the actions' identifiers of a load's content
holding more than 1,000,000,000 code units together, each naming the node and, where it has them,
the row and column, a label background that is not an integer from `0` to `0xFFFFFF`, more than
1,000,000 nodes or edges, an identifier, source, or target longer than 256 UTF-16 code units, and
identifiers of one load that hold more than 64,000,000 code units together, a node shape other than
`rectangle`, `rounded-rectangle`, `ellipse`, `circle`, `ringed-circle`, `diamond`, `bar`,
`pentagon`, `notched-rectangle`, `note`, `frame`, `crossed-circle`, `cross`, `actor`, and
`hourglass`, and an outline other than `"solid"`, `"none"`, and a dash pattern an edge's rule allows
(`invalidField`), content in a filled node shape, a circle, a ringed circle, a bar, a crossed
circle, or a cross (`contentInFilledShape`), and an edge side other than `top`, `right`, `bottom`,
`left`, and `outline`, a border node attached to itself or to another border node, one with
`isContainer`, regions that are not empty, or `resizable`, and one with `x`, `y`, or `container`
beside `attachedTo`, and a companion whose `rides` names no border node of its node and side or
one that rides another (`invalidAttachment`), and an end on an edge that ends on an edge, on
itself, or in a cycle (`invalidEdgeEnd`). `api` refuses, against the store's map from identifiers
to slots (ARCH-one-workspace-per-example), an identifier `updateNode` or `removeNodes` names that
the graph
does not hold (`unknownNode`), one `updateEdge` or `removeEdges` names (`unknownEdge`), one
`addNode`, `addEdge`, or a user's connection adds that it holds already (`duplicateNode`,
`duplicateEdge`), and an end of an added edge it does not hold (`missingNode`), or an edge an added
edge ends on that it does not hold (`missingEdge`). The bridge crate checks the node `addNode` and
the edge `addEdge` hand over as a load checks one, refuses an edge from a node to itself
(`selfEdge`) unless `CombOptions.allowLoops` allows loops, which a load accepts either way
(API-edges-dock-nodes-or-edges), and an addition past the 1,000,000 nodes or edges a load may hold,
and `api` has it check the code units of identifiers the store counts with the new ones. The engine
keeps the count of the code units of the strings of content its nodes hold, set by a load and moved
by every addition, patch, and removal of a node, and refuses an addition or a patch whose strings
would pass the budget a load is held to (`contentBudgetExceeded`), before anything changes. It
refuses a patch of `updateNode` that holds a field other than `content`, `height`, `resizable`,
`divide`, `regions`, `side`, `offset`, or `outline` (`unknownPatchField`), `side` or `offset` of
a node that rides no other, and a companion's `side` other than its leader's
(`invalidAttachment`), a patch of `updateEdge` that holds a field
other than a colour, dash, arrowhead, lightning bolt, labels, or side, `label` among them
(`unknownEdgePatchField`), and a field it would refuse in a load. Label texts and label backgrounds
are checked there but not kept by the engine; the content of a node it keeps, to lay it out. `api`
reads the host's graph data once, in JavaScript, into a snapshot (`api/snapshot.ts`) of plain data
whose every field is a primitive of the type it expects, any other value replaced by `false`, and
whose texts and identifiers are cut one code unit beyond the bridge's limits, so that no value of
the host application and none of its code reaches the engine, and a text of any length costs no more
than that to check. The bridge's `loadGraph`, `addNode`, `updateNode`, `addEdge`, and `updateEdge`
take only the types `GraphSnapshot`, `NodeSnapshot`, `PlainPatch`, `EdgeSnapshot`, and
`PlainEdgePatch` that the snapshot's functions return, so that the type checker refuses the host's
graph data, node, edge, or patch handed to the bridge directly (`bridge/snapshot-only.test.ts`). The
bridge checks the counts of nodes and edges before anything is copied, then the code units of the
identifiers, counted while the snapshot is read and read no further once they exceed the budget,
then the code units of the texts of content, counted and stopped at their budget alike
(`checkContentBudget`, naming the node whose text passed it), then the snapshot, and the store keeps
the snapshot's edges, whose sides `api` fills in where the host leaves them out, `right` to `left`,
and `top` for both of a loop, and of each node its identifier and node shape, which `api`
fills in as `rectangle` where the host leaves it out, its outline, its container, its mark as a
container, a mark that it was given a height (`heightGiven`), whether it is resizable, its division,
the node it rides (`attachedTo`), the leader a companion rides (`rides`), and, for a region, its
view (`RegionView`); a node's
content is the engine's alone, which the snapshot of a load writes straight into its columns, and
which the engine's `content` builds
when inspection or a change Comb tells asks for it. One walk reads a node's content, `walkContent`,
and hands what it read to a sink: a load's writes its columns and counts its texts against the
budget, that of `addNode`, `updateNode`, and `heightOf` builds the plain data serde reads. A load's
nodes and edges cross as columns the snapshot writes while it reads them, through the bridge's
`nodeColumns` and `edgeColumns`: each string field, the identifiers, sources, targets, label
identifiers and texts, the texts of content, and its names, the actions' identifiers, as pieces of
at most 2^28 UTF-16 code units, each ending where a value ends, with its boundaries in UTF-16 code
units across all pieces, per label text, text, and name of content whether it is a string, the
numbers as `Float64Array`, an arrowhead, the sides, a node shape, an element's kind, a text's role,
and a division as byte codes, which fields of `x`, `y`, `container`, `side`, and `offset` a node
gives as the bits of a byte, the boundaries of each node's rows and each row's elements and of each
edge's labels as `Uint32Array`, whether a label's background, a dash, and a lightning bolt are
present as bytes, and the first value refused by its type as its position, a shape of content the
snapshot cannot flatten with its row and column, a field of a label with the label's place in its
edge's list
([API-bridge-counts-index-builds](adr/API-bridge-counts-index-builds.md));
serde-wasm-bindgen converts nothing of a load. A string with a lone surrogate, which the bridge
would read as U+FFFD, `api` hands over as `false`, so that it is refused. `updateNode` and
`updateEdge` read their patch the same way, every own key of a plain object, before they look up the
item it names, and merge only the fields the bridge returns as checked. The bridge never formats a
refused value into its message. Graph data that cannot be read at all, such as nodes that are not a
list, a list with a hole, a patch that is no plain object, or a getter that throws, is refused as
malformed before the bridge sees it. That no code of the host application runs in the engine holds
while nothing on the page has patched JavaScript's built-ins, such as a setter on `Object.prototype`
or a `Symbol.hasInstance` of `Uint8Array`, which the generated glue reaches.

## Building blocks

The functional core and its shell follow
[ARCH-one-workspace-per-example](adr/ARCH-one-workspace-per-example.md), with one workspace for
each example.

- **Engine** (`crates/engine`) — pure geometry: `geometry` holds edge paths as cubic Bézier curves
  between the docks of two nodes, each end at the connector of a side, the middle of its `top`,
  `right`, `bottom`, or `left`, its control point pulled out along the side's outward normal, or on
  the outline, where the line from its node's centre towards the other node's centre crosses it, its
  control point pulled out along that line, and loops, an edge from a node back to itself, which
  leave and re-enter the one side their source's dock names, the top for the outline, a quarter of
  its length either side of its middle, clockwise, pulled out as far as the side is long, and moved
  inward as a whole along the side's normal until their ends meet the outline of the node's node
  shape ([API-edges-dock-nodes-or-edges](adr/API-edges-dock-nodes-or-edges.md)), their exact
  bounds, the point and normal at a path parameter, edge-label placement, and the parts of a
  lightning bolt's path either side of its zigzag and the zigzag's two turns. `shape` holds the
  closed set of node shapes ([REN-node-shapes-cover-uml](adr/REN-node-shapes-cover-uml.md)):
  the inner rectangle each one's content is laid out in, a frame's its tab, as large as its
  content uncut (`natural` of `content`), an actor's and an hourglass's below their drawing
  (`drawing`), as wide as the node and at most 48 high, the one function of a node's height
  (`height`) for its rows and padding and the height its data gives, the least height of 64
  applied to the content, or to an actor's or an hourglass's whole node, its drawing counted in,
  how far below a node's top its regions lie (`top`, from `height`),
  its hit test, the point where a line from its centre crosses its outline, how far inward from
  a side its outline lies at an offset along it, and for border nodes the point of the outline on a
  side at an offset along it (`on_side`), the point of the outline nearest a point (`nearest`, the
  ellipse's by Eberly's bisection), the side a border node rides to a point of the outline, which a
  notch's points take from the left (`NodeShape::side_of`), and the dashes of a dashed outline,
  laid along the outline as drawn, flattened within a sixteenth of a world unit, clockwise from
  its point nearest the box's top left corner, and cut to a query's rectangle (`dashes`), and the
  parts the shell draws of each node shape (`parts`), each a primitive and how it is painted: a
  content node shape's outline and the lines inside it, a note's fold and a frame's tab cut by
  `FRAME_CUT`, the filled ones' fills, the rings, the crosses, and an actor's and an hourglass's
  strokes, so that every radius, the ring's width, the fold, the depth, and the drawings'
  proportions live here alone
  ([API-bridge-counts-index-builds](adr/API-bridge-counts-index-builds.md)), all in the
  node's own coordinates. `graph` keeps
  the loaded graph, node positions and sizes per slot, a node shape and an outline per node slot,
  a solid rectangle by default, by which `node_at` hits a node within its outline and its edges'
  ends on the outline lie,
  and edges per slot, a rank per node slot, a list of the edges at each node slot, a list each of
  free node and edge slots, and a spatial index (`spatial`, a uniform grid each for nodes and edges,
  with an overflow list for items that cover many cells) that loads, additions, and moves keep
  current and that is built again once many items have moved or been added beyond its extent, or the
  nodes or the edges in use pass twice the count it was built for
  ([ARCH-engine-edits-nested-graph](adr/ARCH-engine-edits-nested-graph.md)). Its modules under
  `graph/` follow its concepts: `slots`, the free slots of a kind, one type kept once for nodes and
  once for edges; `nodes` and `edges`, the edits of each, each with the one check that the slots a
  call names hold one, and `nodes` with the moves of the positions buffer; `index`, the grids and
  the one function that holds the rule that builds them again, called after every addition and move,
  a removal building nothing, and a rebuild building the grids from the edges as they are placed: a
  load (`Graph::loaded`) nests the nodes and runs the load's edits, node shapes, content,
  divisions, and border nodes, with no edge placed and none in the edge grid, then places each
  edge once from the boxes they left and asks the rule; each edit places the edges it changes, a
  move into a container or out of one only the edges at what moves whose nodes then nest
  otherwise, where the outline or one centre lets the nesting decide the path; `hit`, `labels`, and
  `query`; `resize`, the eight resize handles, whether each node is resizable and the height its
  data gives, which `hit_at` reads to find a handle of the selected node within 6 screen pixels at
  the near and middle level before every other target, in the one call the export `hit` makes,
  each node's content, its rows and padding, which `set_content` puts and from which the engine
  gives the node its height (`NodeShape::height`) and
  lays its regions out below its top (`top`), and the resize of a node from the box it had at the
  press by a drag of a handle, never smaller than 8 a side, than the height the node shape needs at
  the new width for the content the engine holds, an actor's and an hourglass's drawing among it,
  or than the boxes of the nodes that lie directly in it, a circle, a ringed circle, a crossed
  circle, and a cross as high as wide, the nodes it holds kept at their world positions and their
  positions relative
  to it kept anew, and its regions laid out below the top its new width gives: the node keeps the
  box the drag left, the first region gives way where that top moves down, and the node grows by
  only what the first region lacks of its least
  ([API-edits-report-companion-moves](adr/API-edits-report-companion-moves.md)); `containers`,
  which node each node lies in: a load's `Nesting` checked so that a node lies only in a container
  and never in itself or a node it holds, the world positions as the sums along each chain of
  containers, the lists of what each container holds, and the order of the containers, each after
  its own container and siblings by rank, a node added into a container,
  and what a removal takes along, a node with everything it holds at every depth, and a move of a
  container moving everything it holds
  ([ARCH-engine-edits-nested-graph](adr/ARCH-engine-edits-nested-graph.md)); `regions`, the
  regions a node is divided into, each a container in a node slot of its own marked as a region,
  in the node or region it divides: `divide` is the one operation a load, `addNode`, and
  `updateNode` divide a node by, or leave it undivided, its regions in slots it adds or a load
  built, what a kept region held moved into its part, what the node held directly moved, at its
  world position, into the innermost region not divided again whose box holds that position, as a
  drop there lands, else into the first region, or that region's first region, to any depth, and a
  region refuses it; `move_into` refuses a target divided into regions, which holds its regions
  alone; each region holds its size apart from its extent, as a division gave it or as a drag of a
  line or a resize last changed its extent (`region_size`), so that a layout anew reads no rest
  back as a size; `arrange` lays them out from those sizes below the divided node's content, a
  named region's band of 24 at its start, the node grown from the width its data gives and the
  height its content and its data give to what they need, undivided back to both, and the last
  region taking the rest, what each holds moved along. `division_needs` computes what a division
  needs from its parts alone, and `laid_parts` lays the parts out into boxes from it; `arrange`
  writes those boxes. Neither changing the graph, `laid_out` computes by the same two the boxes an
  edit of a node would lay out, its own, its regions', those of the nodes its regions would move,
  and those of the border nodes that ride any of them (`border_laid`), `companions_laid` those of a
  leader's companions at a new place of the leader, `divided_layout` those of a
  division of a node that holds nothing yet, and `laid_out_load` those of a load's divisions, from
  the canvas down, with the order in which to apply them; `height_of_node` gives a node's height.
  `move_line` moves the line after a region toward the pointer as far as `reach` lets the regions
  beside it shrink, never below 8, their bands, or the boxes of the nodes they hold, and never back
  past where it stands where a node overhangs its region, and `refit` fits the regions inside them,
  the one at the moved side of each division or all across it, keeping what they hold where it lies
  in the world, as a resize of the divided node does; `line_at` finds the line within 4 screen
  pixels at the near and middle level, the innermost, which `hit_at` names after a handle and
  before a connector, a region hit is named as the node it divides, and `container_at` passes over
  a divided node or
  region to its regions; each walk over regions is a loop over `regions_of`, the deepest first where
  a region needs its own
  ([ARCH-regions-are-container-slots](adr/ARCH-regions-are-container-slots.md)); `borders`, the
  border nodes, each a node slot of its own attached to another node by a side of its box and an
  offset along it, which `attach`, `set_place`, and `slide_kept`, the drag, hold within the side's
  length as they place one, and which a resize keeps as it is, holding it within the side's length
  only where it places the border node; per border node the leader it rides as a companion, which
  `ride_with` sets where `may_ride` allows it, a border node of the same node on the same side
  riding none itself, and per leader its companions in the order they ride, which `carry` takes to
  the leader's new side at the differences of offsets read before the move whenever `set_place` or
  `slide_kept` places the leader, while a companion's own `slide_kept` keeps to its leader's side
  and moves it alone; every change of a node's box, by `shift` for
  a move of it or of a container that holds it and by `reboxed` for a resize, a new height, or a
  layout of regions, and every change of its node shape, places its border nodes again in the same
  call, their edges with them; a border node lies in no container's list and follows its node, so
  that a move into a container takes it along, `shift` and `move_into` pass it over, `removal`
  names the border nodes of every node it takes and the companions of every leader, and
  `draw_key` draws and hits it directly after its node, at the node's rank, a container's border
  node among the other nodes
  ([ARCH-border-nodes-and-companions](adr/ARCH-border-nodes-and-companions.md)); each with its
  tests, `tests` with the graphs they build and the property tests of the whole graph against a
  scan, and `budget`, the property test of the mesh budget. `add_node_in` takes the free slot freed
  last, or a new one after the highest, and the next rank, and puts the node into the grid in place;
  a load ranks node `i` as `i`; `add_edge` takes the edge slot freed last, or a new one, and puts
  the edge into the lists of its ends, of a node or of the edge an end lies on, and the grid in
  place, and `update_edge` restyles and re-places one; placing an edge re-places the edges that end
  on it, one level deep ([API-edges-dock-nodes-or-edges](adr/API-edges-dock-nodes-or-edges.md));
  `remove_nodes` frees the node slots and those of the edges at them, `remove_edges` edge slots,
  each with the edges that end on those edges, and both take the items out of the grids and the
  lists at the nodes and edges; a free slot holds nothing, no query or hit returns it, a rebuild
  covers only the slots in use, and a call that names one refuses it as it refuses a slot beyond the
  graph, as a slot that holds nothing (`SlotError`). Its query returns the slots a rectangle meets,
  each node by its own box, the containers in their order and the other node slots in ascending
  rank, and `hit_at` what a press at a point hits
  ([REN-node-content-and-outline-hits](adr/REN-node-content-and-outline-hits.md)): the node that is
  no container drawn on top there, the one of the highest rank, else the edge in the highest slot
  within 4 screen pixels of its path as the stroke of the level flattens it, the parts of the path
  far from the point as chords, else the last container in their order; where the shell asks for
  connectors, at the near and middle level, a connector within 8 screen pixels, of the node of the
  highest rank, comes before them all. Inside its node's outline a connector reaches no further than
  a quarter of the node's height (top, bottom) or width (right, left), so that the middle half of a
  node, a bar's too, is the node's; beside the outline, in a corner of a circle's rectangle too, it
  reaches the 8 pixels. Inside the outline of a node that is no container only that node's
  connectors count (`holder_at`,
  [REN-node-content-and-outline-hits](adr/REN-node-content-and-outline-hits.md)), so that a small
  node beside another's connector is still the node's; a container, a region among them, keeps no
  connector out. At the near level a label whose pill, as the labels layer measures and hands it
  over (`setLabelSize`), holds the point comes before a node, named by its edge's slot and its place
  in the edge's list of labels; `move_label` places the one dragged label at the path parameter
  nearest a point and its distance along the normal there; `mesh_at` meshes every edge at given node
  slots and of given edge slots, found by a query or not, as the query meshes the edges it found,
  what a drag redraws of the nodes it moves and an edit of what it added
  ([REN-moving-layer-follows-pinned-pixijs](adr/REN-moving-layer-follows-pinned-pixijs.md)).
  `stroke`
  flattens the found edges within a tolerance and strokes them into the triangles of one mesh, with
  each edge's colour, dash pattern, and arrowhead, a filled triangle, two open strokes the edge's
  stroke runs on between to the tip, or a white triangle inside its outline, a lightning bolt's
  middle as its zigzag, or as thin lines alone at the far level of detail; it decides the stroke of
  each level. A part of a path whose control points miss the query's rectangle, grown by the
  stroke's width, is drawn as its chord, a segment that meets the grown rectangle with an end
  outside it is split where it enters and leaves it, so that what the rectangle shows rounds by its
  distance from the query's origin, and a path is subdivided at most 24 levels deep; the mesh of one
  query holds at most the mesh budget, 2^22 vertices: each edge's floor, its chord or its arrowhead
  alone where that is its full mesh, is reserved first, edges are meshed in full in slot order while
  each fits beside the floors of those after it, and from the first that does not, every edge is
  drawn as its floor and the mesh is coarsened; its vectors grow by `try_reserve`, so that memory
  running short coarsens the mesh instead of trapping; the mesh records where each edge's indices
  start, so that the shell can leave an edge out of a mesh it keeps. `content` lays a node's content
  out ([REN-node-content-and-outline-hits](adr/REN-node-content-and-outline-hits.md)): from each
  role's font, the glyph advances and the line height the shell hands over, an action in the font of
  role body, a badge in it on a pill at its column's left that hugs the drawn text with 8 either
  side and 3 above and below, the pill being the badge's rectangle and every other element of its
  row 3 lower, a progress bar as its column and a body's line, its bar 8 high in the middle of that
  line cut by `bar` into its segments from the column's left and the track after them, none past the
  column's end, a metric as its column and two lines, the caption's and the body's, which
  `metric_parts` divides into its caption on the first, its value at the left of the second, its
  trend's arrow, a triangle in a square of 10, 8 after the value, and its trend's text 4 after the
  arrow to the column's end, the trend's text cut first and then the value, an icon as a square of
  the body's line at its column's left, at most the column and in the middle of the line, a row as
  deep as its deepest element, the columns of a row sharing the width inside a padding of 12 less
  gaps of 8 by their weights, each text advanced glyph by glyph from the left, without kerning, a
  character the shell hands no advance for by the font's fallback, and cut before an ellipsis where
  it passes its column, and the node as high as the padding of 10 above and below and its rows, at
  least 64; `drawn_at` is the one rule of which elements a level draws, every element near, the
  texts of role title and the separators middle, none far, by which the bridge's query places a
  found node's elements and `element_at` finds the element whose rectangle holds a point of the
  node, which the bridge's
  `hit` names beside the node it hits; `graph`'s `set_content` gives a node the height its content
  and its data give and re-places its edges and its place in the index. It depends on no crate that
  reaches the browser. `graph` keeps each edge's path and its bounds as of its last move, so that a
  query computes no bounds; `graph::slot` is the one conversion of a count to slots, which the
  bridge uses too. Only what the bridge uses is public; the rest is private to the crate, so that
  the `dead_code` lint finds what only tests reach: each public function and constant is called or
  named by code of the bridge, its tests among it, and a test of `lib.rs` and one of `shape.rs` hold
  them to a list of those.
- **Bridge** — `crates/engine-wasm` holds every WebAssembly export: `loadGraph` checks graph data
  and resolves edge ends to slots, takes each node's container as the slot `api` resolved and its
  mark as a container, refuses a node out of place (`invalidContainer`) once every node is checked
  and before the edges, and loads the nodes at their world positions, a sum past the world's limit
  refused as `beyondWorld`
  ([API-bridge-counts-index-builds](adr/API-bridge-counts-index-builds.md)),
  keeps the content of the nodes, gives each node its node shape,
  refusing content in a filled one, and makes each node as high as its node shape needs for its
  content laid out in its inner rectangle in the fonts `setFont` handed over
  ([REN-node-shapes-cover-uml](adr/REN-node-shapes-cover-uml.md)), or as the height its
  data gives where that is more, and a node without content as high as that height or as wide
  (`NodeShape::height` of `shape`, [REN-node-shapes-cover-uml](adr/REN-node-shapes-cover-uml.md)),
  which the engine computes from the content the bridge hands it (`set_content`,
  `height_of_node`),
  refusing a height that is not finite or not above 0 as `f32` holds it, and keeps whether each node
  is resizable, which the sizes buffer
  holds beside the positions buffer, and a font handed over later lays every node out anew, on a
  copy of the graph (`Graph` is `Clone` for it alone) that replaces it only where every box it
  lays out, each node's checked by `laid_out` before its `set_content` as the nodes before it
  laid it out, lies within the world's limit, a font refused otherwise as the `NumberError`
  `fontBeyondWorld`, naming the slot and the axis, the fonts set back; one
  function, `within_world`, holds every box a load, `addNode`, `updateNode`, and `setFont` would
  lay out to
  the world's limit before anything changes, a region's among them, whose far side `f32` may round
  past its node's: a load each node's box as given and as its divided node grows it, then every
  box `laid_out_load` computes before it divides any node, and each border node's where it would
  ride, uncut (`border_laid`), before it rides; `addNode` the node's box and its regions', grown
  by its division, and a border node's where it would ride; `updateNode` every box the engine's
  `laid_out` computes, a border node's where it would ride at its new place, and, for a patch of
  a leader's side or offset, its companions' where it would carry them (`companions_laid`),
  refused naming the node patched and the axis passed; `updateNode`
  checks a
  patch of a node's content, height, and whether it is resizable as a load checks them and gives
  the node the new content and its height, never less than its content, old or new, needs,
  `addNode` checks one node as a load would and returns the slot the engine chose for it, `heightOf`
  checks a node named `""` at the origin as `addNode` does and returns the height its content lays
  out to, adding nothing (REN-node-content-and-outline-hits, under which the height of content
  without rows follows the width),
  `addEdge` checks one edge as a load would, refuses one from a node to itself unless it is handed
  that loops are allowed, and adds it between the node slots `api` resolved, `updateEdge` checks a
  patch of an edge's colour, dash, arrowhead, lightning bolt, labels, which replace the whole list,
  and sides as a load checks those fields and restyles and re-places the edge, `edgesAt`
  names the edges at given nodes without removing anything, `removalOf` names the nodes and the
  edges a removal of given nodes takes along, `edgeRemovalOf` the edges a removal of given edges
  takes along, the edges that end on them among them, `removeNodes` removes nodes, everything they
  hold, their border nodes, the edges at any of them, and the edges that end on those edges, and
  returns those nodes' and edges' slots, `removeEdges`
  removes edges and returns their slots, `translate` moves nodes, a container with what it holds,
  each as far as keeps it within the world's limit, what it holds at the sum of its world position
  and their positions relative to it, which the engine keeps, `place` puts a node at a world
  position and what it holds at those sums, as a drag taken back puts them exactly where they lay
  at the press, `containerAt`
  names the topmost container under a world point that is neither a dragged node nor one it
  holds, `moveInto` puts a node into a container or onto the canvas at the world position it has
  and gives it the next rank, refusing a container that cannot take it with a `ContainerError`,
  so that every point the engine derives
  stays within `f32`, `query` takes a rectangle, a level of detail, the size of a screen pixel, at
  most 2^114 world units for a stroke, and how far an edge label's pill reaches from its point, and
  writes the found containers and the other node slots apart (`visibleContainers…`,
  `visibleNodes…`), the edge labels found, as pairs of their edge's slot and their place in its
  list, and their points (at the near level only), at the near
  and the middle level where the elements of each found node drawn at the level lie (`drawn_at`),
  and their kinds, roles, and colours (`contentBounds…`, `contentRects…`, `contentKinds…`,
  `contentRoles…`, `contentColors…`), the pieces of each progress bar's bar and their colours
  (`contentBarBounds…`, `contentBars…`, `contentBarColors…`), the parts of each metric and the end
  of each part's text (`contentPartBounds…`, `contentParts…`, `contentPartEnds…`) and its arrow
  (`contentArrowBounds…`, `contentArrows…`), each separator's line as a piece of its own kind,
  `KindCode::Separator`, the dash segments of each found node's dashed outline (`dashBounds…`,
  `dashes…`), what of each text is drawn, and each icon's registered
  name whole, as one string `contentTexts` returns, cut by `contentTextBounds…`, the found edge
  slots, and the edge mesh into buffers the engine owns, the label points and the mesh's positions
  relative to the query's origin, which `originX` and `originY` read
  ([API-bridge-counts-index-builds](adr/API-bridge-counts-index-builds.md)), and returns the
  mesh's detail, complete or coarsened, and refuses a pixel that is not a finite number above zero,
  with where each found edge's indices start in the mesh (`meshEdgeStarts…`); `meshAt` meshes the
  edges at given node slots and the given edge slots, each once, in the rectangle, at the level, and
  at the pixel of the query the scene keeps, relative to its origin, into a mesh of their own, their
  slots in `movingEdges…`, refuses a slot that holds no node or no edge and a pixel as `query` does,
  and returns the mesh's detail (REN-moving-layer-follows-pinned-pixijs); `meshPtr` and `meshLen`
  read
  a buffer of either mesh, named by a `MeshOf`, the query's or the moving layer's, by a
  `MeshBuffer`, so that the shell reads both through one function; `drawnEdges` computes the ends of
  the found edges and of the moving mesh's when inspection asks, as they lie then, and `hit` names
  what a press at a point hits, a resize handle of the selected node it is handed, a line between
  regions, a connector where the shell asks for connectors, a label, a node, or an edge by its slot,
  or nothing, as one generated value, refusing a pixel as `query` does and a point that is not
  finite, `resizeNode` resizes a node by a handle from the box it had at the press, the height of
  the content the engine holds the least, `givenHeight` answers the height a node is given and
  `giveHeight` gives it one back without touching its box, `indexBuilds` counts the builds of the
  spatial index, for the benchmark
  ([API-bridge-counts-index-builds](adr/API-bridge-counts-index-builds.md)), `regionsOf` names the
  regions of a divided node depth first, `containerOf` names the
  container a node lies in, where a division chose it, `regionSize` the size a region holds apart
  from its extent, `moveLine` moves the line
  after a region, `bandName` cuts a region's name to its band in the font of `title`,
  `bandThickness` hands the shell the band's thickness the engine lays regions out by, a load takes
  the regions as columns of their own in the slots after the nodes, and `addNode` and `updateNode`
  take them as the node's `regions`, which `api` flattens into one list, each region after the one
  it lies in, so that no walk over regions recurses; `updateNode` divides the node anew and returns
  what went with a region left out, and a region's name counts against the budget of content; a load
  takes the border nodes as columns of their own, the slot each rides, its side, its offset, and
  the slot of the leader a companion rides, and per node which of its `x`, `y`, `container`,
  `side`, and `offset` it gives, `addNode` takes the slot of the node it rides and of its leader
  beside its container, a container or a leader `api`'s map does not hold as `NO_SLOT`, a leader a
  companion may not ride refused as `invalidAttachment` by `rides`, `updateNode` sets a border
  node's `side` and `offset`, a companion's side other than its leader's refused as
  `invalidAttachment` by `side`, `borderOf` names where one sits and a leader's companions, and
  `slide` drags one to the point of the outline nearest the pointer, a leader's companions with it
  at the differences of offsets the drag read at its press, or, for one the host added since, at
  the drag's first sight of it; a load, `addNode`, and
  `updateNode` take a node's `outline` and a content row's separator byte, `innerOf` names the
  inner rectangle a node's content lies in, a frame's tab, for inspection, and `shapeOf` hands
  back the parts of a node's node shape at its size as the generated `ShapePart` list, a frame's
  tab laid out as `innerOf` lays it out
  ([API-bridge-counts-index-builds](adr/API-bridge-counts-index-builds.md));
  `setLabelSize` takes the measure of a
  label's pill, `labelPoint` names where a label lies, and `moveLabel` places a dragged label, each
  by its edge's slot and its place in the edge's list, one dragged beyond the world's limit
  stopping there, refuses a point that is not finite as `hit` does, and returns its path parameter
  and offset; it generates the type of every problem of graph data the methods of `Comb` throw,
  `GraphDataProblem`, which `comb` exports, and keeps the refusals of the shell's mistakes in types
  of their own: `SlotError` of a slot that holds nothing, which `translate`, `place`, the removals,
  `edgesAt`, `setLabelSize`, `moveLabel`, `content`, `updateNode`, `addEdge`, `updateEdge`,
  `containerAt`, `moveInto` (wrapped in `MoveIntoRefusal`), `resizeNode`, `meshAt`,
  `slide`, `giveHeight`, `innerOf`, and `shapeOf` throw alike, `LineRefusal` of `moveLine`'s slot
  that holds no node or no
  line, and `NumberError` of a number the shell computed that an export cannot take, whose kind
  names it: `nonFinitePoint` of `hit`, `moveLabel`, `place`, `slide`, `containerAt`, and
  `resizeNode`, `invalidPixel` of `query`, `meshAt`, and `hit`,
  `invalidFont` and `fontBeyondWorld` of `setFont`, `invalidHeight` of `giveHeight`, for a height
  that is not finite or not above zero, and its `heightBeyondWorld`, for one that puts the node's
  far side past the world's limit, and `nonFiniteDelta` of `translate`, which
  `TranslateError` names,
  never a `GraphDataProblem`
  ([API-shell-mistake-refused-as-shells](adr/API-shell-mistake-refused-as-shells.md)). The shell
  guards each such number before it calls the export. It checks the screen pixel of a query and of a
  hit test in one function, and the point of a hit test and of a label's move in another; the core
  bounds a pixel beyond any zoom for both, in one function. Its crate root holds the exports and
  their conversions; its module `graph_data` reads and checks graph data, the one place that does,
  each rule of an edge through one function that a load, `addEdge`, and `updateEdge` reach alike,
  and a node and an edge of a load's columns by the checks of the node of `addNode` and the edge of
  `addEdge`, mapping the columns' boundaries onto the identifiers and the texts of content only once
  their lengths are checked
  ([ARCH-one-workspace-per-example](adr/ARCH-one-workspace-per-example.md)). It is split by concept:
  `limits` holds the limits of a load, `field` the lenient reading of a field, `input` the types the
  host application hands over, `strings` the decoding of every string column, `node_columns` and
  `edge_columns` the columns of a load's nodes and edges, `problem` the refusals, `item` the reading
  of a node or an edge, `checks` the rules of each, each rule of a node, its attachment and its
  container among them, one function a load, `addNode`, and `updateNode` reach alike, `load` a load
  and `addNode`, `edit` `addEdge`
  and the patches, `update` the work of `updateNode`, a patch given to the graph and answered with
  what the content `kept` holds takes of it, `regions` the regions of a divided node as `addNode`,
  `updateNode`, and a load's columns hand them over, checked and built into node slots of their
  own, `borders` the checks of a border node's `attachedTo`, `side`, and `offset` and its
  attachment once the graph holds the node it rides, and `content` node content, itself split into
  `codes`, its codes and limits, `check`, the one check of a load's content columns and of a single
  node's content, `data`, the content the engine keeps, `layout`, the content as the engine's
  layout and hit test read it, `node_content`, the content as the host application's type
  describes it, and `input`, the content of a single node read through serde-wasm-bindgen;
  `snapshot`, built for the tests alone, writes the columns the shell writes, `corpus` holds it to
  the columns the shell wrote of a corpus of graph data and loads those columns, `properties` is
  the property test of the validation (Q-7), and `tests` holds the builders the tests share. Its
  module `kept` holds what the bridge keeps of node content between calls: the content of the nodes
  by slot (`ContentStore`) and the buffers of what a query
  places of it (`Drawn`). `kept` reads the types of `graph_data`, and `graph_data` names no `kept`.
  `packages/comb/src/bridge` is the one module that imports the WebAssembly package and reads those
  buffers through fresh typed-array views per read
  ([API-bridge-counts-index-builds](adr/API-bridge-counts-index-builds.md)): its
  `columns.ts` holds the writers of a load's columns and the codes they cross as, each by the name
  of a variant of the bridge crate's wasm-bindgen enumerations, `SideCode`, `DivideCode`, and the
  bits of `GivenBit` among them, its `index.ts` the facade of the engine, which re-exports them,
  and its `corpus.ts` a corpus of graph data whose columns `bun run corpus` writes into
  `crates/engine-wasm/src/graph_data/corpus.rs.in`, which the bridge crate's tests include and
  `bridge/corpus.test.ts` holds to what `columns.ts` writes now. The script is `api/corpus.ts`,
  which hands the corpus the snapshot of `api`, so that the bridge imports nothing of `api`.
  Every answer of more than one value crosses as a generated type, `InnerRect`, `BorderPlace`,
  `SidePlace`, `WorldPoint`, `LabelPlace`, and `Removal`, and `resizeNode` takes its box at the
  press as a `NodeBox`, so that the bridge decodes nothing by index and holds no table of numbers
  (`bridge/codes.test.ts`); *Exports* of
  [API-bridge-counts-index-builds](adr/API-bridge-counts-index-builds.md) names every export,
  which a test of `lib.rs` holds it to.
- **Store** (`packages/comb/src/store`) — a vanilla Zustand store with the graph's structure, its
  nodes and edges by slot with holes at free slots, which every reader skips, the maps from node and
  edge identifiers to slots, the code units of the identifiers it holds, counted for a node and for
  an edge by one function each and for a load taken as its snapshot counted them, the change the
  last action that changed the graph made, by kind and identifier, the selection, the node under the
  pointer, the connection the user drags, its source, side, the node under the pointer,
  compatibility, and the connector a release connects to, the viewport, the slots a drag moves
  (`dragged`), a counter for changes of positions a kept query does not survive
  (`positionsVersion`), a counter for a drag's moves (`movesVersion`), and a counter for moves of
  the point a connection is dragged to (`pointerVersion`); no coordinates of
  nodes, edges, or the pointer
  ([ARCH-store-helpers-serve-both-writers](adr/ARCH-store-helpers-serve-both-writers.md)).
  `GraphView` is its state without the actions, the type the render layer reads.
  `store/viewport.ts` holds the viewport's arithmetic, the transform between world and screen and
  the level of detail of a scale included, for interaction, the scene, `api`'s `fitView`,
  `setViewport`, and `worldPointAt`, and the testing entry; it imports none of them, so the render
  layer takes it from the store, not from interaction.
  `store/companions.ts` reads a leader's companions before a change of the leader, and tells a
  `nodeMoved` for each whose place the change moved and whose slot still holds it, for `api`'s
  `updateNode` and the leader's drag alike, which both import it
  ([API-edits-report-companion-moves](adr/API-edits-report-companion-moves.md)).
- **Interaction** (`packages/comb/src/interaction`) — pointer, wheel, and key input into store
  actions and engine moves. `index.ts` dispatches: a press begins the gesture of what it hits, each
  a module of its own behind the `Gesture` of `gesture.ts`, which says how it moves, how it ends at
  a release or at a later press, and whether a change of the graph takes its subject, which ends it
  without a word; `guard.ts` holds the guard every handler runs under once the engine is lost.
  `node-drag.ts` selects a node on press and drags it once the pointer has moved more than the
  slop of 4 screen pixels (`SLOP` of `gesture.ts`), and on a release on the canvas within it
  tells a click on the element of the node's content under the release, hit anew, through the
  `click` of the gestures' `Context`; a border node it slides along its node's outline by the
  engine's `slide` instead, a companion along its leader's side alone, a leader with its companions
  at the differences of offsets read at the press, one the host added since at its difference
  when first seen, asks no veto, and records `nodeMoved` at the
  release only where its side or offset changed, and then one for each companion whose place
  changed; a cancelled pointer ends a gesture as no release.
  `drag.ts` holds the drag signal of the moving layer, which no other module calls: each gesture
  that moves nodes, a node's or a border node's drag, a resize, and a line's drag, hands a `drag`
  its engine call of each move and what its release records; the first move signals as dragged the
  slots `removalOf` names, a node's content and border nodes among them, and `takenOf` says what
  takes a gesture's node. `regions.ts` holds the places of a divided node's regions, which a resize
  and a line's drag compare at the release; no gesture imports another gesture's module, which a
  row of `scripts/check-structure.sh` holds, every module here but `index.ts`, `gesture.ts`,
  `guard.ts`, `drag.ts`, `regions.ts`, and `delete.ts` counted a gesture;
  `pan.ts` selects an edge on press and pans once the pointer has moved beyond the same slop, or
  clears the selection on the empty canvas and pans; `index.ts` zooms around the pointer and sets
  the cursor over what a press would hit;
  `connect.ts` begins a connection on a press on a connector, where `CombOptions.canConnect` is set,
  follows the pointer with it, marks compatible the connectors of a node the source does not reach
  yet, the source's own where `CombOptions.allowLoops` allows loops but for the one it starts from,
  and proposes the edge on a release over one, through the connection `api` hands it;
  `delete.ts` makes the canvas focusable and, on Delete or Backspace, names what deleting the
  selection would remove, a node with the edges the engine names at it (`removalOf`), or an edge
  with the edges that end on it (`edgeRemovalOf`), before anything is removed, and hands it to the
  deletion `api` hands it; neither asks a veto itself;
  a key held down or pressed with Control, Alt, or Meta deletes nothing beyond its first press. A
  connection's source and what it is over are the store's, written only where they change; the
  world point it is dragged to is interaction's `pointer`, which `attachInteraction` returns, and a
  move signals it with the store's `pointerMoved`, as a drag of a node signals its moves; its
  gesture ends it at a load or a removal of its source. `label-drag.ts`: a press on a label, at the
  near level, selects its edge and drags that label alone, held where it was grabbed, which the
  engine places on every move; its release, or a later press, records `labelMoved` once, naming the
  edge and the label, and a load, a removal of its edge, or labels the host replaced without that
  label at its place end the drag. `resize.ts`: a press on a resize
  handle of the selected node, which `targetAt` asks the engine for by the selected slot, hands the
  engine's `resizeNode` the box the node had at the press and the drag from it on every move, and
  signals the node and what it holds as dragged, as a drag of a container does; its release
  records `nodeResized` once, with the nodes that lie directly in it where its left or top side
  moved, unless no box and no region's size changed, when it gives the node back through
  `giveHeight` the height `givenHeight` read at the press, and of a divided node with the
  regions whose size, as the engine holds it (`regionSize`), changed and the nodes in a region
  whose top left corner moved; a patch of the node's height ends the resize as a load or a removal
  of the node does, with nothing given back. `region-line.ts`: a press on the line between two
  regions hands the engine's `moveLine` the line's place at the press moved by the drag on every
  move, signals the divided node and what it holds as dragged, and records `regionsMoved` once at
  the release where a region's size changed, with the nodes in a region whose top left corner
  moved; the cursor over a line shows `col-resize` or `row-resize`. The cursor over
  a handle shows its direction. A drag that moved
  its node records `nodeMoved` once, when the pointer is released on the canvas or outside it; a
  load ends a drag. Released on the canvas over a container other than its own, as the engine's
  `containerAt` finds
  it, or outside every container while it lies in one, the drag hands the drop to the move into a
  container `api` hands it, through the `moveInto` of the gestures' `Context`, and where that moves
  nothing it is taken back by the engine's `place` to where the node lay at the press, relative to
  its container, unless a change told during the veto's call took the node.
  The engine's `hit` says what the pointer is on, at the level of detail of the scale; the world's
  layers take no events.
  `targetAt` of `gesture.ts` is the one hit test: `attachInteraction` asks it from the store's
  viewport, connectors only where `CombOptions.canConnect` is set, as `hitAt`, which the gestures'
  `Context` carries, for the press, the hover, and every move of a connection, and returns it, for
  the testing entry, beside the `pointer` of a connection and the function that detaches the input.
  Where the viewport puts a screen point beyond any finite world point, `targetAt` answers nothing
  without asking the engine, and a label drag skips a move to such a point.
- **Render** (`packages/comb/src/render`) — the PixiJS scene (`scene.ts`), which imports nothing
  from interaction: a `world` render group with the layers `containers`, a container of the node
  views and the particles of containers, below the edges
  ([REN-virtualized-nested-scene](adr/REN-virtualized-nested-scene.md)), `EdgesContainer`
  (`edges.ts`),
  `NodeParticles` (`particles.ts`), `NodesContainer` (`nodes.ts`), `LabelsContainer` (`labels.ts`),
  and `ConnectorsLayer` (`connectors.ts`), the moving layer of a drag and of edits at the far level,
  `MovingLayer` (`moving.ts`), whose second edges layer stands directly above the edges, whose
  second `NodeParticles` directly above the particles, and whose `NodeParticles` of containers
  directly above the particles of containers
  ([REN-moving-layer-follows-pinned-pixijs](adr/REN-moving-layer-follows-pinned-pixijs.md)), which
  holds
  the state of that drawing, reads the edits through `edits.ts` from the store's arrays against the
  kept query's, tells the scene whether its query survives them, hides in the query's layers what
  moved or was removed, and answers inspection for what it drew, with the connectors of the node
  under the pointer and, while the user connects, of the source and the node under the pointer, and
  an `overlay` with the line of the connection being dragged, to the pointer `api` hands each render
  from interaction ([REN-virtualized-nested-scene](adr/REN-virtualized-nested-scene.md)), and the
  resize handles of the selected node where it is resizable, at the near and middle level, white
  squares of 8 screen pixels outlined in the selection's colour (`handles.ts`); while a resize
  moves, the moving layer draws the resized node's shape anew at its size, its content where the
  query placed it, until the release queries; a region's view draws, in place of a node shape, the
  line after it, solid or dashed, and the band of its name, the name turned at the left of regions
  one above the other and cut by the engine once the frame has read the engine's buffers;
  `bindings.ts` is the pool of views the nodes and labels layers bind to slots, keeping the layer's
  children in the order a render binds them. The scale chooses the level of detail: near (from 0.6)
  draws node views and edge labels, middle (from 0.3) node views alone, and far nodes as particles
  of one `ParticleContainer` (`render/particles.ts`) and edges as lines one pixel wide. A render
  queries the engine for the viewport grown by the culling margin and binds pooled node views and
  edge-label views to exactly the slots it found, node views and particles in the order the query
  returns them, the containers into `containers` and the other nodes into the nodes and particles
  layers, edge labels in slot order, an edge's in the order of its list; while the viewport stays
  within what it last queried, that rectangle within the viewport grown by twice the culling margin,
  at about its scale and the same level of detail, and the graph and the selection are unchanged, a
  render moves the world alone; a drag keeps its query and draws its frames as **How it runs** says.
  The world stands at the screen point of the last query's origin, the edges, labels, and connectors
  at (0, 0) in it, drawn less the origin, the containers, nodes, and particles at minus the origin,
  so that the GPU sees no far coordinate of edges, labels, and node views. `EdgesContainer`
  (`render/edges.ts`) draws the edge mesh with a shader that leaves out the gaps of dash patterns;
  on the Canvas 2D renderer a host application opts into
  ([REN-webgl2-or-canvas-fallback](adr/REN-webgl2-or-canvas-fallback.md)), which runs no shader,
  `EdgeFill` (`render/edges-canvas.ts`) takes its place, builds no mesh, and fills the same
  triangles into one `Graphics`, one fill per run of one colour, dash patterns solid; both are an
  `EdgeLayer`, which the scene and the moving layer draw and hide edges in alike. Each sync and
  each hide marks its own change of the mesh's buffers once, which PixiJS uploads at the mark once
  the GPU buffer exists, a hidden mesh's too; the mesh keeps no mark for a draw
  ([REN-moving-layer-follows-pinned-pixijs](adr/REN-moving-layer-follows-pinned-pixijs.md)). A node
  view draws its node shape (`drawShape`, in
  the pooled `Graphics` that drew a node's box) from the parts `shapeOf` hands over, which the
  scene asks for each view bound, drawn, or resized anew once the views no longer read the
  engine's buffers in the frame (`drawShapes`), and holds no number of a node shape: a content
  node shape's outline white and bordered, left out or stroked in the dash segments the query laid
  where it is not solid and the node unselected, the lines inside it in the border, the fills and
  the strokes near-black, a stroke in the width the part names, the colours, the border's width,
  and a selected node's outline the shell's, every polygon's stroke closed, as the Canvas 2D
  fallback leaves one open that is not
  told to close, inspection reading its primitives back), the lines of its separators in another
  `Graphics` and its content
  ([REN-node-content-and-outline-hits](adr/REN-node-content-and-outline-hits.md)): each text a
  pooled `BitmapText` of its role's style where the query placed it, cut where the engine cut it and
  followed by an ellipsis, a badge's on its pill, which one `Graphics` per view draws of the colour
  the query hands over, placed by the padding the engine states (`badgePaddingX`, `badgePaddingY`),
  in white or near-black by WCAG contrast (`badgeTextColor`), inspection reading the pills back from
  that `Graphics`, and a progress bar's pieces, which another `Graphics` per view fills within the
  bar's outline, only its outer ends rounded by 4 (`pieceOutline`), the track in `TRACK_COLOR`,
  inspection reading them back likewise, and a metric's caption in the caption's style, its value in
  the body's, and its trend's text in the body's font and the trend's colour, each where the query
  placed its part, and its arrow, which a third `Graphics` per view fills in the trend's colour,
  inspection reading it back likewise, and an icon as a pooled `Sprite` of the texture the host
  application registered under its name (`render/icons.ts`), fitted into its square with its aspect
  kept, none where none is registered, inspection reading the sprites back, what the query placed
  and nothing of the level; a view draws anew only where its node, which the store replaces when its
  content changes, its size, its selection, or the number of elements the query placed of it
  changed; a registration of an icon has every bound view draw its icons anew at once, without a
  query, so that it draws once the engine is lost too, and destroys the texture it replaced, a view
  bound later drawing its icons anew; `fontMetricsOf` of `nodes.ts` measures each role's glyph
  advances, which `createComb` hands the engine once, before the first load, with the line height of
  each role, which the render layer states rather than measures; it has PixiJS make the font
  without kerning, as the engine lays texts out, and PixiJS keeps that one font for every text and
  edge label drawn in its family, style, and weight.
- **API** (`packages/comb/src/api`) — `api/index.ts` imports `pixi.js/unsafe-eval` before PixiJS, so
  that no PixiJS renderer on the page generates code with eval
  ([SEC-pixijs-without-eval](adr/SEC-pixijs-without-eval.md)), and `pixi.js/browser`, so that
  PixiJS's browser extensions come with Comb rather than as a request of their own; `createComb`,
  which takes the engine's WebAssembly from the host application as `engine` and refuses with an
  `EngineSourceError` where it is missing, a string, `URL`, or `Request`, or none of a `Response`,
  a module, and the bytes (`api/engine.ts`,
  [API-host-hands-comb-engine](adr/API-host-hands-comb-engine.md)), before it touches the host
  element, and with a `RendererUnavailableError` where PixiJS finds no WebGL2 unless
  `allowCanvasFallback` lets it draw on Canvas 2D (`api/renderers.ts`), and paints the canvas in
  `background`, starting PixiJS's application while the engine loads, placing its canvas in the
  host element only once both are ready and sizing it to the host element then, and destroying
  that application where the engine is refused; and the `Comb` it returns: the graph data
  (`load`, `updateNode`, `addNode`, `addEdge`, `updateEdge`, `removeNodes`, `removeEdges`), read
  once into a snapshot (`api/snapshot.ts`) and handed to the engine by `api/editors.ts`, which also
  gives interaction the user's connection, deletion, and move into a container, each after its veto,
  `CombOptions.canConnect`, `CombOptions.canDelete`, or `CombOptions.canMoveInto`, `heightOf`, the
  height a node's content lays out to in a node shape, the rectangle where none is named, read and
  checked there as `addNode` reads and checks a node, changing nothing
  ([REN-node-content-and-outline-hits](adr/REN-node-content-and-outline-hits.md), under which the
  height of content without rows follows the width), `boxOf`, the world box of a node or a region by
  its identifier, read from the engine's buffers into a new object (`api/boxes.ts`,
  [API-host-asks-world-box](adr/API-host-asks-world-box.md)), the
  viewport (`fitView`, `setViewport`, `viewport`, and `worldPointAt`, the world point under a point
  of the page, which needs no engine), the events to the host application (`onChange`,
  `onSelectionChange`, `onContentClick`, which interaction tells of each click on an element,
  `onEngineLost`), `registerIcon`, which refuses with an `IconError` a name no icon element can give
  and an image Comb would fetch, cannot draw, that has not loaded, or whose pixels the page may not
  read, and copies the image into a canvas of its own (`api/icons.ts`), and `destroy`; `onChange`
  delivers each change the store records as a `GraphChange`
  ([API-edits-report-companion-moves](adr/API-edits-report-companion-moves.md)), a copy that holds
  no object or array the store keeps, its positions read from the engine's buffer, synchronously
  from one subscription to the store that tells a change before the selection it cleared, and
  `applyChange`, which `comb` exports, applies such a change to the host application's copy of the
  graph, in place, sharing no object with the store or the change
  ([API-export-apply-change](adr/API-export-apply-change.md)) (`api/changes.ts`); `whenRendered`
  resolves once a change is drawn, with one render per animation frame scheduled by
  `api/frames.ts`. `api/scenes.ts` is the one way from a `Comb` to its scene, to the hit test its
  presses ask, and to the engine's count of index builds, for the testing entry.
- **Testing entry** (`comb/testing`, `packages/comb/src/testing.ts`) — `inspect` returns what the
  scene draws, the world's layers in drawing order, each node with the layer it is drawn in, each
  node view's texts with where they lie and what of them is drawn, its icons'
  sprites with their rectangles and the names their textures are registered under, its content and
  the text of its first title, which the engine builds when asked (`content`), its node shape
  (`shape`) and the primitives of its outline (`outline`), a rounded rectangle's with its corner
  radius, how its outline is drawn (`outlined`), the dash segments the engine laid (`dashes`), the
  lines of its separators (`rules`), its inner rectangle (`inner`), an actor's or an hourglass's
  drawing (`drawing`), whether it is resizable, a region's line and band (`region`), its pills,
  bars, and arrows, and the labels drawn included, the connectors drawn with where each is centred
  and how often the layer drew them anew, the resize handles drawn (`handles`, `handleSquares`), and
  the size and detail of the edge mesh, which the host application is not told; `viewport` and
  `renderCount`, cheap enough for every frame, return its transform and how often it rendered;
  `indexBuilds` returns how often the engine built its spatial index since its graph was made, by
  which the benchmark counts the rebuilds of its edit and drag gestures; `timeFrames` switches on,
  for one Comb, the timing of the spans of its frames (`render/spans.ts`), and `frameSplit` returns
  their sums since, the main-thread milliseconds of the engine's calls of a render, of the moving
  layer, of the sync of each layer, and of PixiJS's draws, with the renders and draws counted, by
  which the benchmark splits each gesture's time
  ([PERF-benchmark-splits-frame-time](adr/PERF-benchmark-splits-frame-time.md));
  `screenPoint` and `visibleRect` apply the scene's transform between world and screen; `hitKind`
  names what a press at a screen point hits, asking interaction's hit test from the viewport a press
  reads, which is the drawn one once `whenRendered` resolves, connectors only where the Comb lets
  the user connect, and `hitNode` the node such a press grabs, the one on top there; `isDrawn`
  finds whether one node or edge is drawn without building every drawn view, as `inspect` does,
  an edge from the slots the scene holds, the query's and the moving layer's, without asking the
  engine; `showLayers` hides layers for a reference image;
  `sceneNumbers` gives the numbers the scene draws by (where the levels of detail begin, the culling
  margin, the label reach, the rescale); `work` counts what the canvas did: GPU buffers created and
  allocated, bytes uploaded, and texture uploads, counted at the WebGL context from its first
  call; the bytes the edge mesh uploaded, counted there too, from the calls whose source data is
  an array of the mesh (REN-moving-layer-follows-pinned-pixijs); resizes of the edge mesh's buffers,
  and views the pools made, and refuses with an `UncountedRendererError` where the canvas draws
  without WebGL; `edgeVertices` gives the screen point of every vertex of the edge mesh as its
  shader computes it in `f32`, `gpuEdgeIndices` the indices its GPU buffer holds, read back from
  the buffer into which that context last saw them uploaded, with nothing internal to PixiJS, and
  `edgeIndices` those Comb handed it; for tests, the benchmark, and tooling. Its shape follows the
  scene and is outside the stable interface of `comb`.
- **Example** (`examples/metric-tree`) — a host application with a metric tree and an HTML sidebar
  (G-9), each type of node told only by the content the example describes from its fields (G-10):
  a bet its hypothesis and status badge, an epic its progress bar and status badge, an input
  metric its values over three periods, the north-star metric and a KPI theirs, each with the icon
  of its type beside its title, which the example draws on a canvas and registers before its first
  load, and a "Details" action, whose click puts the sidebar's focus on the node; each node lies
  with its middle on its row whatever its height, which the example asks of `heightOf`; a sidebar
  edits the selected node's fields and replaces its content through `updateNode`, of a node whose
  content another caller replaced its title alone, or the selected edge's colour, dash, arrowhead,
  and label, with a palette whose types HTML drag and drop puts onto the canvas, where the example
  adds a node of that type centred by the height `heightOf` gives on `worldPointAt` of the drop
  (G-1); it keeps its own copy of the graph from every kind of change `onChange` tells, through
  `applyChange`, the sidebar's edits following from the changes Comb tells, and
  `window.exampleGraph` hands a browser test that copy; it names each edge the user connects after
  its ends, and hands its vetoes to `window.canConnect`, `window.canDelete`, and
  `window.canMoveInto` where a browser test sets them;
  `?connect=none` gives Comb no `canConnect`; `?copies=` sets its size, the copies lie in a grid
  about as wide as tall, and it reports its load time as `window.loadReport`; `?fallback=canvas`
  allows the Canvas 2D fallback; `?loops=allow` sets `allowLoops`, and `?graph=shaped` loads the
  benchmark's shaped graph with loops allowed; it fetches the engine file Vite emits for its
  `comb/engine.wasm?url` import and hands over the promise of the response, or with
  `?engine=response`, `module`, `bytes`, or `view` that form; `window.createComb` and
  `window.engineUrl` let a browser test make a second Comb in a host element of its own,
  `window.useGraph` loads a graph as the example's own, `window.comb` is its Comb, and the functions
  of `comb/testing` stand on `window`, bound to its Comb.
- **UML example** (`examples/uml`) — a second host application, of its own workspace, which imports
  Comb by its entries alone and nothing of the metric tree (G-12, ARCH-one-workspace-per-example); a
  sidebar chooses between its six diagrams, the class diagram first, and lists the legend of the
  kinds of relationship, each a line drawn in its colour, dash pattern, and arrowhead beside its
  name and label, one legend for the class and the package diagram. Chosen, the state diagram
  (`src/state-diagram.ts`) shows a Comb's life in the notation of UML 2.5.1 (G-12), inside a frame
  of its state machine that holds every node: states as rounded rectangles of their name and, below
  a separator, their entry, do, and exit behaviours, internal transitions, and deferred triggers;
  composite states divided into orthogonal regions by dashed lines, each region a container its
  states lie in; a submachine state with its connection point references on its border; a state
  list; the pseudostates and final states in Comb's node shapes, history an ellipse round about `H`
  or `H*`; entry and exit points as border nodes of a composite state, each with its name in a
  further border node beside it without an outline; the send and receive signal symbols as a
  pentagon and a notched rectangle on a transition, which runs as two edges through the symbol; and
  comments as notes, anchored by a dashed edge on a state or at the middle of a transition. Its
  nodes are placed by hand by the heights `heightOf` gives their node shapes, and its transitions
  are grey edges with an open arrowhead, docked on the outline, labelled by their trigger, guard,
  and effect, and a loop on Ready's left side, for which the example's Comb allows loops. Its legend
  hidden, it is edited as the others are: the palette drops each notation element, centred on the
  drop in the deepest container or region under it, which the diagram works out from its copy
  (`Diagram.dropped`, `Diagram.box`, `Diagram.deepestAt`), or a point on the nearest side of the
  node under it it may ride, with its name; the sidebar edits each property the notation shows, a
  state's name and behaviours, a submachine state's state machine, a comment's lines, the name of a
  point, a signal, a state list, or the state machine, and a transition's trigger, guard, and
  effect, which its label shows; a connection adds a transition docked on the outline at both ends,
  or a loop on the side it left by, and from a comment its anchor; and Delete removes a point's name
  with its point and refuses it alone. Chosen, the activity diagram (`src/activity-diagram.ts`)
  shows a load of Comb from `createComb` to the first frame in the notation of UML 2.5.1 (G-12),
  inside the frame of its
  activity, which is divided across into the partitions of the host application, the shell, and the
  engine, named in their bands: actions and call behavior actions, a rake icon the example registers
  beside a call behavior action's name; send signal, accept event, and accept time event actions as
  a pentagon, a notched rectangle, and an hourglass; pins as small border nodes of their action with
  their names beside them, as a state diagram's points; an object node, a data store, and a central
  buffer; the veto as a decision with guards; a fork and a join as upright bars; an interruptible
  region and an expansion region as dashed containers, an expansion node three small border nodes
  side by side; a pair of connectors, round ellipses of their letter; comments; and activity
  parameter nodes on the frame. Its flows are grey edges with an open arrowhead labelled by guard
  and weight, its interrupting edge and its exception handler lightning bolts. Its building blocks
  stand in one table (`ACTIVITY_SHAPES`) of `src/activity.ts`, the notation of an activity that it
  shares with the notation diagram; a connection adds an object flow where an end is an object node,
  a control flow otherwise, and from a comment its anchor; the sidebar edits a name, a comment's
  lines, an expansion region's mode, the names of the frame's partitions, and a flow's guard and
  weight; Delete removes a pin's name and
  an expansion node's outer rectangles with their node; and its descriptor's veto of a move
  (`canMoveInto`), which the host application hands Comb, refuses a move out of the frame onto the
  canvas. Chosen, the notation diagram (`src/notation-diagram.ts`) shows, in the same notation, the
  elements of the activity diagram the load does not hold, as Comb drags a node into a container:
  partitions nested in a partition; an initial node, an activity final, a flow final, and a merge; a
  loop node and a conditional node divided down into regions, their setup, test, and body, or their
  clauses; a structured activity node; a value pin and a streaming pin with their value and
  `{stream}` beside them; and a parameter set, a dashed border node around two pins. Its palette
  drops each of these elements and an action, a call behavior action, pins, a decision, and a
  comment, in the deepest container or region under the pointer, a nested partition among them, a
  parameter set on an action's side around two new pins; and a partition, which divides an empty
  partition into two nested ones or adds one to the frame, a patch of the frame's regions. Its
  sidebar edits the name of an action or a call behavior action, a pin's name, a value pin's value,
  a pin's `{stream}`, a comment's lines, a conditional node's clauses, and the names of the frame's
  partitions, the nested ones among them; as the activity diagram's, its veto of a move refuses a
  move out of the frame onto the canvas. Chosen, the use case diagram
  (`src/use-case-diagram.ts`) shows the developer, the user, and the host application as actors
  outside the subject Comb, a container that holds the use cases of G-1 to G-19 as ellipses, a use
  case's extension points below a separator; its associations carry a multiplicity at each end, its
  include and extend are dashed with an open arrowhead and their keyword, the extend's condition a
  comment anchored at its middle, and its generalizations, between actors and between use cases, end
  in a hollow triangle. Its building blocks stand in one table (`USE_CASE_SHAPES`); a connection
  adds an association between an actor and a use case, a generalization between two actors, an
  include between two use cases, and from a comment its anchor; the sidebar edits a name, a use
  case's extension points, a comment's lines, and an association's multiplicities, and changes a
  relationship among the kinds the rules allow between its ends; a palette's actor lands on the
  canvas, and its descriptor's veto of a move refuses an actor moved into the subject. Chosen, the
  package diagram (`src/package-diagram.ts`) shows Comb's modules and crates as nodes of «package»
  and their name and their dependencies as dashed edges with an arrowhead and the label «import» or
  «use»; each diagram is kept as it was left, its edits among it, while another is shown, for as
  long as the page lives. `src/class-diagram.ts` describes Comb's public interface, and the render
  layer's edges layer for its one realization, as classifiers whose content is a caption for the
  stereotype, a title for the name, and a body text per member, at most the eight rows Comb lays out
  and "…" for those left out, placed in rows laid out by hand by the heights `heightOf` gives; both
  diagrams are held to Comb's source by a Bun test (`src/comb-source.test.ts`), which reads the
  library's files by path, never by import, and fails where a package, a dependency between the
  modules of `packages/comb/src` or the crates, or a member of the `Comb` interface is missing from
  the diagram or drawn there and not in the source, and on a source it reads nothing from;
  `src/relationships.ts` maps each kind of relationship, the state diagram's transition among them,
  to its colour, dash pattern, arrowhead, and label, in one table from
  which the kinds and the legend's list follow, and builds every edge's label, for the diagrams'
  data and the sidebar's edits alike, from its kind, its text, and the place it already has. The
  diagram is edited as the metric tree is, and so is the package diagram: the palette drops a class,
  an interface, or an abstract class, or on the package diagram a package, centred on the drop; the
  sidebar (`src/sidebar.ts`) edits the selected classifier's name, stereotype, and members, one per
  line of two text areas, or a package's name, through `updateNode`, and the selected relationship's
  kind and label, or a dependency's «import» or «use», through `updateEdge`, an edit Comb refuses
  staying in its field, which is marked invalid and says why under it until the next edit of the
  form Comb takes clears every mark of the form, since a classifier's edit sends every field of it,
  and a change of kind keeping a label the user typed and replacing only the old kind's own label,
  or none, by the new kind's, or none; a connection becomes an association, on the package diagram a
  dependency «use», and on the state diagram a transition, or from a comment an anchor, where the
  rules of `src/rules.ts`, a pure function of the kinds of the ends, of the relationship, and of
  whether it is a loop, allow it: from a table of refusals, each with why, which the sidebar says
  where it refuses, they refuse a transition at a comment or the frame, into an initial pseudostate,
  out of a final state or a terminate, from a fork to a pseudostate, and from a pseudostate to a
  join, a trigger where UML 2.5.1 gives the transition none, an anchor but one from a comment to a
  state or a pseudostate, on the activity diagram the flows UML 2.5.1's constraints forbid by the
  kinds of their ends, on the use case diagram the relationships but between the kinds the human
  settled, and every loop but a state's, which Comb offers in every diagram since it allows loops;
  and Delete removes the selection. Each node keeps its node kind, set when it is created from the
  diagram's data or the palette: a class, an interface, an abstract class, or a package, kept in its
  record `Classifier` (which carries a package too, though UML counts no package as a classifier),
  and changed by no edit of its stereotype; and a state diagram's node's, a state or any other
  notation element of G-12's state diagram, with its state, beside the trigger, guard, and effect of
  each transition; and an activity diagram's node's, with its activity node, beside the guard and
  weight of each flow; and a use case diagram's node's, with its node. Each of these records is of
  a family of node, the classifiers, the states, the activity nodes, or the use case diagram's
  nodes, and each family is described in one place, the descriptor (`NodeFamily`) its file hands
  its diagrams' descriptors, the classifiers' in `src/shared.ts` and the activity nodes' in
  `src/activity.ts`: its kinds, the record of a kind the palette drops, the content of a record's
  node, the nodes of a record at a place, its own and those beside it, the node beside it that
  shows its name, the nodes that go with it alone, what of an edit the record holds where Comb took
  it in part, the kinds that ride a border with the kinds each may ride, the kinds that land on the
  canvas rather than in the container under the drop, the kinds whose drop adds more than one
  record, and the icons its content names. What the diagrams share stands in `src/shared.ts`, which
  imports no diagram's file and no diagram's file imports another's: the diagram as data
  (`DiagramData`, one map of records by identifier), the kinds of node, which the rules import, the
  classifier, the state, the activity node, and the use case diagram's node, the descriptors of a
  diagram and of a family, the classifiers' family, the label texts of a transition and of a flow,
  the layout by rows (`laidOut`) of the class and the package diagram, and the place of a border
  node with the node of its name beside it, which the state and the activity diagram share; what the
  two activity diagrams share stands in `src/activity.ts`, which imports no diagram's file either;
  the lookup of an element of the page stands in `src/element.ts`. Each
  diagram is described in one place, the descriptor (`DiagramDescriptor`) its file exports: its
  identifier and name in the choice of diagram, how it is built, the family of its nodes, its kinds
  of node with their names in the palette and the form the sidebar edits each in, what its palette's
  partition does, the kind a connection adds and how it docks, the veto of a move into a container,
  the form the sidebar edits an edge in, the headings of a selection, and whether the legend shows.
  The host application fills the choice of diagram and the palette from the descriptors, registers
  the icons their families name, and imports nothing of a
  diagram's file but its descriptor; `src/diagram.ts` and `src/sidebar.ts` read the one of the
  diagram shown and its family instead of branching on a kind or a family, and import no diagram's
  file and no family's: the diagram drops, edits (`Diagram.editNode`), and deletes a node of any
  family by its descriptor alone, and the sidebar fills and edits every record by one list of
  parts. `src/diagram.ts` keeps the example's copy of the graph, the record of each node, and the
  kind of each edge, each from a change `onChange` tells or after Comb took the call that changes
  it, the graph through `applyChange`, and `src/legend.ts` draws the
  legend. Its hooks stand under `window.uml`, so that it declares nothing on `window` the metric
  tree declares; Vite serves it on port 5176, the launch configuration **Example: UML** opens it,
  and its browser tests run in the Playwright project `uml` against it in test mode on a port of
  their own.
- **Benchmark** (`bench/run.ts`) — the example at 50,010 nodes in Chromium, each node with the
  content of its type, measuring the time from the call of `createComb` to the first frame, which
  Q-2 bounds (PERF-benchmark-judges-q1-q2), the time to it from the load, which only the
  baseline judges, both printed as the rows of `bench/load.ts`, and p95 frame times over the
  frames Comb rendered of drag, pan, zoom, and edits one a frame, a node and an edge added and
  removed again, the drag and the edits on the drawn node nearest the canvas centre that a press
  at its centre grabs, as `bench/grab.ts` picks it, each gesture checked for its effect
  (Q-1, Q-2): first at the view the example opens with, the whole graph fitted, in the order
  `bench/fitted.ts` holds, the edits beginning at the fitted view's scale and position again and
  recording that scale; then at each level of detail, centred in the graph, the pans first, near and
  middle at the scale where each begins; where the fitted view draws far, as at 50,010 nodes, its
  gestures are far's and far adds only its zoom. A run records the level the fitted view draws
  (`fitted`) and the content loaded, nodes by type and elements by kind (`load.content`); each
  gesture records its `split`, which `bench/split.ts` takes between two reads of `frameSplit` and
  prints as each span's mean per frame (PERF-benchmark-splits-frame-time), and the edit and drag
  gestures the index builds they caused (`indexBuilds`, API-bridge-counts-index-builds); no
  baseline judges either. It is served from the example's production build by `vite preview` on
  port 4173, in a Chromium started by `bench/chromium.ts`, or attached through its debugging port
  to a Chrome on the host where `BENCH_CDP` names one, and `BENCH_CPU_THROTTLE` slows the measured
  page's CPU (PERF-benchmark-stands-in-on-host); `BENCH_GRAPH`
  names the graph, `metric-tree` or `shaped`, which the example loads with `?graph=shaped`: the
  metric tree's nodes and edges in the same columns and order, the nodes in the node shapes in
  turn, a node in a filled node shape without content, a circle and a ringed circle 64 wide, each
  node centred on its row and column, the rows spaced for the tallest node by the gap the metric
  tree leaves under its own, so that no two nodes overlap, the ends docked on the outline, and a
  loop on one node in a hundred (`shaped` in `src/graph.ts`, PERF-benchmark-judges-q1-q2).
  `bench/options.ts` reads all three and refuses a value it cannot take; a run records `graph`, and
  checks that the example loaded it, and the type checker holds the graphs `bench/options.ts` names
  to the example's `GraphName`, which ARCH-one-workspace-per-example keeps from importing `bench`.
  `bench/options.ts` alone compares a graph with the default one, the metric tree, and derives what
  each caller omits of it: the graph of a run naming none, a file name's suffix, a refusal's words,
  a median's `graph`, and the example's query. After the first frame and before the gestures the run
  times the reference workload of `bench/reference.ts` in the same page, which uses the browser's
  JavaScript, WebAssembly, and WebGL2 and none of Comb's code.
  `bench/compare.ts` compares the median of several runs with the baseline of the runner's kind, the
  CPU model the run records, and of the run's graph, in `bench/baselines/` (`<kind>.json` for the
  metric tree, `<kind>.shaped.json` for the shaped graph), with a margin of 25 %, reports a gesture
  the baseline lacks as `no baseline` without judging it, refuses a run on a kind without a baseline
  of its graph, a run of another graph, a run whose reference differs from its kind's baseline by
  more than 25 % in a part, a run of another size, mode, or GPU or of none named, a run of an
  attached browser against a launched baseline or the reverse, a run of another CPU slowdown factor,
  and a median of runs that differ in these; a kind's baseline is the median of three runs on a
  GitHub runner of that kind on `main`; the **Benchmark** workflow
  (`.github/workflows/benchmark.yml`) runs the benchmark three times on each graph and compares each
  graph's median with its own baseline on a GitHub runner, weekly and on demand, within 90 minutes;
  the shaped graph's comparison fails the job only where its kind has a baseline, and otherwise
  reports its median (`bench/compare.ts` exits 3 for a kind without a baseline of the runs' graph, 2
  for the other refusals).
- **Mutation testing** (`.github/workflows/mutation.yml`) — cargo-mutants mutates `crates/engine`
  on GitHub runners in 32 shards, 16 at a time, weekly and on demand; a last job
  joins the shards, and `scripts/check-mutants.sh` compares the surviving mutants with
  `crates/engine/mutants-missed.txt` by file, function, and replacement, and fails on a survivor the
  list does not name, and on a run that caught none (DEV-toolchain-declared-to-nuc); like the
  Benchmark and the Dev Container workflows it measures and is no gate
  (OPS-no-gates-measure-or-publish).

**Test pattern:** Rust unit tests beside the code they test (`#[cfg(test)]`); a property test of the
bridge crate's validation (`crates/engine-wasm/src/properties.rs`, proptest) that feeds it 10,000
random batches per run against a brute-force oracle, and one of the mesh budget
(`crates/engine/src/graph/budget.rs`) that queries random graphs of long edges with the budget
lowered; the hit test held to one scan of every kind, whose oracle, `Model` of `graph/tests.rs`,
computes bounds, connectors and their reach clipped by the outline, paths, and label points from
the inputs the test gave the graph and reads nothing of it; Bun tests beside their module as
`*.test.ts`, the bridge's against the built WebAssembly module, the lint's rules for Comb's library
sources in `packages/comb/src/lint.test.ts`, and those of `bench/compare.ts`, `bench/chromium.ts`,
`bench/options.ts`, `bench/fitted.ts`, `bench/grab.ts`, `bench/load.ts`, and `bench/split.ts`
beside them, the UML example's beside its modules (`examples/uml/src/*.test.ts`),
`modules.test.ts` holding that the sources export only what another source or a test imports,
with `bench/content.test.ts` of the content the benchmark names as loaded and
`bench/workflow.test.ts` of the Benchmark workflow's gate, its comparison steps run with a stand-in
for `bun`; browser tests under `examples/*/e2e`, a file for the golden path and one for each concern
they verify, each example sharing its helpers through its own `e2e/shared.ts` (the metric tree's: a
graph loaded as the example's own through `useGraph` with what Comb tells recorded, the one read of
the drawn nodes and edges each spec narrows, a node of the size the example's source states, also in
the page as `window.node`, and the page point of a world point, a click and a drag there; the UML
example's: opening it, the styles of the kinds of relationship written out, not read from it, and
the page point, a click, and the drawn place of a node, the viewport set through Comb
(`setViewport`), and a diagram's nodes read as placed ones (`placedNodes`), failing on a border
node), run by Playwright on Bun against each
example, reading what is drawn through `comb/testing` rather than pixels, apart from one reference
image of the edges alone.

The Bun tests and the browser tests on the development server run the bridge in test mode, which
grows the engine's memory before each of its calls, so a view kept across a call reads empty, and
counts each call by its name, which `bridgeCalls(name)` of `comb/testing` reads, so that a test
sees whether a load crossed into the engine. The browser tests serve the example in Vite's `test`
mode for it, and assert it through `testMode()` of `comb/testing`; the bundle check fails a
bundle that carries it. In test mode the
engine traps on demand: `trapNextCall()` of `comb/testing` arms an export the bridge crate carries
only when built with its feature `test-mode`, and the next call of an `Engine` traps. The example's
Vite configuration hands that engine, from `packages/comb/wasm/test-mode/`, over in place of
`comb/engine.wasm` on the development server in test mode; the Bun test of the trap reads it in a
process of its own (`packages/comb/src/bridge/trap.fixture.ts`), since a trap loses the engine for
the process; and the bundle check fails an engine file that carries the export.

In test mode each example's Vite configuration also sends every response with the Content Security
Policy of Q-6, `default-src 'self'; script-src 'self' 'wasm-unsafe-eval'`, from the development
server and from `vite preview`, so every browser test runs under it. `e2e/policy.spec.ts` records
every request and `securitypolicyviolation` while the graph loads, is panned, and is zoomed, once
on the development server and once, tagged `@built`, on the example's production build, which
`vite preview` serves; that build runs without test mode, as a host application ships it. The
three servers of a run listen on ports the system had free when it began, which
`playwright.config.ts` chooses once and hands its workers in `COMB_TEST_PORTS`, so that runs in two
worktrees at once neither collide nor test each other's tree. Two such runs also fit the Dev
Container's process limit: `devcontainer.json` raises it with `--pids-limit=8192` from Podman's
default of 2048 tasks, threads included, and one run peaks at about 1400 tasks, most of them
Chromium's. Playwright and the benchmark start headless Chromium without the displays a Dev
Container forwards, so WebGL2 runs on SwiftShader instead of PixiJS falling back to Canvas 2D.

## How it runs

**Dragging a node.** `interaction` turns the pointer delta into world units and calls
`bridge.translate`, which moves the node with what it holds and its border nodes in the engine's
positions buffer and recomputes their edges and their place in the spatial index, or, for a border
node, `bridge.slide`, which moves it along its node's outline, a leader's companions with it; its
first move names in the
store's `dragged` the slots `removalOf` names and bumps `movesVersion` (`dragStarted`), as a resize
and a drag of a line between regions do, each later one bumps it too (`dragMoved`), and the release
clears `dragged` and bumps `positionsVersion` (`dragEnded`). The store notifies the scene, which
renders once per animation frame and keeps the query it drew at the press
(REN-moving-layer-follows-pinned-pixijs): the first frame leaves the dragged node's edges out of the
query's mesh, uploading its indices alone, and at the far level its particle; every frame asks the
engine for the mesh of the edges at the dragged nodes and of the edges that end on them (`meshAt`),
uploads it whole into the moving layer above the edges, and moves the dragged views, a container's
among them, or draws their particles in the moving layer, a container's in a moving layer of its own
above the containers' particles, and their edges' labels where they are now, so edges and labels
follow the nodes in the same frame. The release hands a drop over another container to the move into
it, or takes the drag back by `place`, and queries once. At the far level an edit of up to 256 slots
keeps the query too (REN-moving-layer-follows-pinned-pixijs): the scene reads from the store's
arrays
which slots were added or removed, draws the added nodes' particles and edges in the moving layer,
hides the removed ones in the query's mesh by the span of their indices, and queries anew past the
bound, for a slot filled in both by another object, or for a removal that ends a drag.

**Editing.** A method of `Comb` that changes the graph runs through one function of
`api/editors.ts`, which holds the order: it refuses once the engine is lost, reads the input once,
whole, into a snapshot, refuses what the store's map shows as it stands after the read, checks the
code units of identifiers the graph would hold, and hands the snapshot to the bridge, which checks
it and has the engine add, change, or remove the items in place; the store then takes the result and
records the change, and `api`, subscribed to the store, delivers it to `onChange` as a `GraphChange`
before the call returns, and the next frame draws it. What the bridge refuses of the data becomes a
`GraphDataError`; a `SlotError`, the shell's own mistake, an `Error` naming the slot. A user's
connection, deletion, and move into a container, which `interaction` hands to `api/editors.ts`,
are asked of their veto there, in one place: only an identifier `canConnect` returns connects, only
`true` from `canDelete` deletes and from `canMoveInto` moves, and a veto during whose call Comb
tells a change to `onChange` ends its gesture with nothing done and no error, whatever it returned
([API-edits-report-companion-moves](adr/API-edits-report-companion-moves.md)). Then the
connection and the deletion run through the same function, the deletion through `removeNodes` where
its `Deletion` names nodes, else through `removeEdges`, recorded as `by: "user"`, which every store
action whose change may be either's requires; a move into a container calls the bridge's `moveInto`
directly and records `nodeMoved` with the node's new container; a dragged node or label, a resized
node, and a dragged line between regions write the engine alone while they move and record
`nodeMoved`, `labelMoved`, `nodeResized`, or `regionsMoved` once, at release. The store keeps each
region in its slot as a view marked as a region, with its name, its line, and the direction it lies
in; `api` refuses a region named where a call names a node, an edge's end as `missingNode`,
`removeNodes` and `updateNode` as `unknownNode`, and leaves regions out of `nodesRemoved` and
`canDelete` ([ARCH-regions-are-container-slots](adr/ARCH-regions-are-container-slots.md)). The store
keeps a border node's `attachedTo` and a companion's `rides`, and the engine their side and
offset, which `api` reads as it delivers `nodeAdded`, `nodeUpdated`, and `nodeMoved`; `api` refuses
an `attachedTo` its map does not hold as a node as `missingNode`
([ARCH-border-nodes-and-companions](adr/ARCH-border-nodes-and-companions.md)); `updateNode` of a
leader tells, after its `nodeUpdated`, a `nodeMoved` by the host for each companion whose place
changed ([API-edits-report-companion-moves](adr/API-edits-report-companion-moves.md)).

**Panning and zooming.** `interaction` sets the store's viewport. While the viewport stays inside
the rectangle the scene last queried, and that rectangle within the viewport grown by twice the
culling margin, at a scale within a factor of 1.25 of the one it queried at and the same level of
detail, the world moves alone; beyond that the scene renders as above, so what leaves the
viewport and its margin returns its views to the pools and what enters takes them from there. The
mesh is flattened within a quarter pixel at the current zoom, so zoomed out it has fewer points. A
resize of the canvas renders too.

**Building.** `bun run build:engine` compiles `crates/engine-wasm` with wasm-pack into
`packages/comb/wasm/` (generated, not tracked), with glue that has no default path to the engine
file (`omit-default-module-path` in its `Cargo.toml`); the library imports the glue from there,
`comb` exports the file `wasm/engine_bg.wasm` as `comb/engine.wasm`, and Vite serves the example
from source. It compiles the crate again with the feature `test-mode` into
`packages/comb/wasm/test-mode/`, for the tests, with the same glue. `bun run build:lib` bundles the
library without PixiJS into `packages/comb/dist/`, without the WebAssembly, which the host
application hands over (API-host-hands-comb-engine); that bundle and the engine file are what the
budget of Q-3 measures, and the bundle check fails a bundle that inlines the engine.

**Loading the engine.** `createComb` settles the host application's promise, if it handed one
over, refuses what is missing, would be fetched, or is none of a `Response`, a module, and the
bytes, and passes the rest to the glue's initialiser, which compiles a `Response` while it streams
and instantiates a module or bytes. The glue instantiates once per page and returns that instance
to every later call, so a later `createComb` checks its engine but does not use it. The Bun tests
create the bridge from the bytes with `createBridgeSync`.

**Losing the engine.** The bridge passes every call of the engine through a guard: a
`WebAssembly.RuntimeError`, or the glue's refusal of an object a trapped call left borrowed, marks
the engine lost for the page and calls the listeners of `onEngineLost` once; from then on the guard,
`createComb`, and the calls of `Comb` that need the engine throw an `EngineLostError`
(API-trapped-engine-is-lost). The frame that finds the engine lost stops rendering and resolves its
waiters, and input handlers do nothing, so no trap escapes as a page error.

**Holding the shape.** `nuc gate` and the **Checks** workflow (`.github/workflows/checks.yml`)
run the list `nuc` carries for the template release: the documentation, budget, boundary, fixups,
GitHub adapter, traceability, comment width, shell mode, declared checks, and Dev Container rules,
the pin and the rules of the git hooks, the sensors, and the plain rules among them as a failing
check. Beside the list, `nuc gate` runs each check a `[[check]]` table of `nuc.toml` declares, all
of them Comb's own, since the template declares none. They are the plan modes, the workflow
permissions (OPS-tags-release-library-and-engine clause 6), the action references pinned by SHA
(SEC-actions-sha-held-by-nuc), the structural, the dependency, the
container, the overview, and the GitHub login checks below, ShellCheck on Comb's scripts and on the
library under `scripts/lib/` they source, the self-tests of each, of the engine, the bundle, the
commit, and the mutants checks, and `scripts/check-code.sh`, which runs the build, the lint, the
tests, and then the bundle check.
`nuc gate` runs every declared check on every run, with `--changed` too (NUC-checks-run-by-nuc §2),
and it holds a lock of its own in the git
directory. The workflow has one job, `checks`, which sets up the toolchain and runs
`nuc gate --ci` with the range of the pull request, on every pull request, on a push to `main`, on
demand, and weekly. The three workflows that measure what the gate cannot, the benchmark, the
mutation run, and the build of the Dev Container, are named under `not_gates` in `nuc.toml`
(OPS-no-gates-measure-or-publish). So is the **Release** workflow
(`.github/workflows/release.yml`): an annotated tag `vX.Y.Z` on `main`, the version of
`packages/comb/package.json`, makes its read-only job build the engine and the library bundle and
check the bundle with `scripts/check-bundle.sh`, and its release job, the only one with write
permission, which `.github/scripts/check-workflow-permissions.sh` holds, attach `comb.js`,
`engine_bg.wasm`, and `SHA256SUMS` to a
GitHub release whose notes are the tag's annotation (OPS-tags-release-library-and-engine,
OPS-no-gates-measure-or-publish). What
GitHub reads and the scripts that read it are the adapter, `.github/` with its scripts under
`.github/scripts/`; every other script needs no host (NUC-host-is-an-adapter). The git hooks under
`.githooks/` are the shims of `nuc`, pinned by
`.githooks/nuc.blobs`, which the rule `hooks/pin` compares them with; each hands its work to
`nuc hook <name>`, with the rules `nuc.toml` names (NUC-hooks-and-index-run-nuc). The ADR index
merges by the driver `nuc hook merge-adr-index`, which the Dev Container configures on every start.
The Dev Container installs `nuc` by its Feature, and the job of the workflow by the Action of
`hivevm/nuc-tools`, pinned by the commit SHA of its release like every other action
(SEC-actions-sha-held-by-nuc); each verifies the binary against the checksums of its release
(NUC-hooks-and-index-run-nuc §4). That the job installs `nuc` before the gate stays with review.
The `pre-commit` hook runs the documentation check, and all of
`nuc gate --changed` where it concludes a conflicted merge; the `pre-merge-commit` hook
runs the documentation check on the merged tree; the `pre-push` hook runs `nuc gate --changed`.
Without `nuc` the hooks guard `main` alone and run no check, as the Git hooks of CONTRIBUTING.md
say.
`scripts/check-commits.sh`, on a human's instruction before a branch integrates, runs the checks
but the browser tests and the examples' builds on each commit of the branch, each in a worktree of
its own (DEV-commit-checks-run-from-readme).
`scripts/check-engine.sh`, which `bun run test`, `bun run dev`, `bun run dev:uml`, and the bundle
check run first,
fails when `engine_bg.wasm` of `packages/comb/wasm/` or of `packages/comb/wasm/test-mode/` is
missing or older than a file under `crates/` other than those no build reads (the list of surviving
mutants, proptest's regressions, a run of cargo-mutants, editors' swap files), `Cargo.toml`, or
`Cargo.lock`, naming the file and `bun run build:engine`. `scripts/check-structure.sh` fails when
the engine's core names or, through `Cargo.lock`, reaches a crate that touches the browser, the
clock, randomness, or I/O, when a module other than the bridge imports the WebAssembly package, when
the render layer reaches the store instead of the action-free `GraphView`, or when an example
imports past the library's entries and its engine file or imports another example
(ARCH-one-workspace-per-example, API-host-hands-comb-engine), and when the render layer names
PixiJS's `Text`, `HTMLText`, or `SplitText` or the edges layer a `Graphics`
(REN-virtualized-nested-scene), and when its Canvas 2D fallback names `Graphics` outside its imports
and its one field (REN-webgl2-or-canvas-fallback). Its rule 6 holds the boundaries between modules
as rows of a table, each a set of files and the modules they must not import, read by one reader of
imports that knows every form of an import and a re-export, over one line or several: a render file
imports nothing from interaction, a boundary no ADR decides, which the check holds as its own rule
and this overview describes; no gesture imports another gesture's module, a boundary no ADR
decides either, which the check holds as its own rule too; and no diagram of the UML example
imports another's, what the diagrams share and the generic modules import none, and `main.ts`
takes a diagram's descriptor alone of a diagram's or a family's module (G-12). A row whose files
match none fails, naming the row; a finding ends in `[structure/boundary:imports]` or
`[structure/boundary:unread]`.
`scripts/check-overview.sh` fails, naming each, where this overview holds no code span of its own
for a method or property of the `Comb` interface, an option of
`CombOptions`, or a function or constant `comb/testing` exports (NUC-documents-are-fixed), and where
it reads no names from one of those sources. The rule `comments/width` of `nuc`, which `nuc.toml`
turns on, fails, naming the file and the line, on a comment line wider than 100 columns, the width
Prettier holds the code to, unless it cannot break, as a link on a line of its own or the
`# Inputs:` line of a self-test. It reads the comments of the Rust, TypeScript, and JavaScript
sources, of `devcontainer.json`, the shell scripts, the YAML and TOML files, the Dockerfile,
`CODEOWNERS`, and the files under `.githooks/`, but a file `.gitattributes` marks generated and the
hooks the blob list pins. The rule `traceability/citations` fails a `Verifies:` marker that names
one identifier twice, and one split over two lines. `scripts/check-bundle.sh` builds the
library and fails when its gzipped JavaScript and the engine file reach the 300 kB of Q-3, when no
engine file is measured, when the JavaScript inlines the engine (API-host-hands-comb-engine), and
when the bundle carries either seam of the bridge's test mode, each by a mark of its own the
bridge's source names once, `DETACHING_MARK` in the message of `detaching` and `TRAP_EXPORT`, the
name of the trap's export (API-bridge-counts-index-builds, API-trapped-engine-is-lost); it fails
too when it does not recognise each in the library built in test mode, and the trap in the engine of
`packages/comb/wasm/test-mode/`, and when that engine's generated glue differs from the production
engine's, which the example hands it over with. The benchmark and the browser test of the built
example fail where `testMode()` says the build runs the bridge in test mode.
`scripts/check-dependencies.sh` fails on a lockfile of another package manager beside `bun.lock`
(DEV-toolchain-declared-to-nuc), on tsify's default or `json` features or `serde_json` in the bridge
crate (API-bridge-counts-index-builds), in whatever form the entry takes, and on a listed state
library other than zustand in the library's dependency lists
(ARCH-store-helpers-serve-both-writers).
The rules `devcontainer/*` of `nuc` fail on a definition that is no JSON with comments, a host
Docker socket mounted, a Feature not referenced by its major tag alone, a lock that does not name
the Features, a workspace path other than the default, a container-management extension not pinned
to the host side in `.vscode/settings.json`, or a `postStartCommand` that does not set the git
hooks and their merge settings (NUC-container-hides-host-daemon), and on a definition without the
nuc Feature or with a lock that pins it below the `minimum` of `nuc.toml`
(NUC-hooks-and-index-run-nuc).
`scripts/check-devcontainer-gh-login.sh` fails on a container that no
longer mounts the host's `~/.config/gh` writable, no longer creates that source in
`initializeCommand`, or no longer runs `gh auth setup-git --force` on start
(DEV-gh-login-kept-on-host). `scripts/check-container.sh`
fails where the Dev Container does not build from its Dockerfile, where the Dockerfile names an
image without a digest, or where a Feature installs Node.js
(DEV-container-lints-every-script), on a Feature that brings a container engine or a Compose
file (SEC-no-container-engine), and where the
container does not reach the host by `--add-host=host.docker.internal:host-gateway` or does not
forward port 4173, which the benchmark on the host needs (PERF-benchmark-stands-in-on-host). It
also fails where `.devcontainer/install-shellcheck.sh`, the one place that names the ShellCheck
release, names no version, no SHA-256 beside each architecture, or no `sha256sum --check`, where
the Dockerfile does not run that script or installs ShellCheck from a package, where the Dockerfile
downloads anything by its own command, a URL outside `FROM` and `COPY`, `curl`, `wget`, or an `ADD`
of a repository, and where it marks an unsigned archive or package as trusted
(DEV-container-lints-every-script). It fails, too, on a tracked `*.sh` that no ShellCheck
`[[check]]` of `nuc.toml` names (DEV-container-lints-every-script §4). The workflow
`.github/workflows/devcontainer.yml` builds
the container and asserts the pinned Bun, Cargo with the WebAssembly target, the ShellCheck version
the install script names, and no Node.js inside it, and the job of
`.github/workflows/checks.yml` installs the same release with the same script
(DEV-container-lints-every-script). The type
checker does the rest for the render layer: `GraphView` has no action to call. ESLint forbids the
DOM markup sinks (Q-5) and `eval`, implied eval, and `new Function` (Q-6) in Comb's library sources,
outside its tests.
