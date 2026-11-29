# Ticket: Regions, the spatial grid, and addNode hold at extreme sizes in f32

## What to build

The engine keeps positions and sizes as `f32`, and three findings show where that rounding
breaks a box at sizes near the world's limit or spanning many orders of magnitude. This ticket
makes every box the engine keeps hold at such sizes, or refuses the edit before anything changes.

- **A region of negative width.** `laid_parts` and `lay_out_in` in
  `crates/engine/src/graph/regions.rs` round each region's low side to `f32`, then take its extent
  from that rounded side to the end of what it divides. A node 0.1 × `WORLD_LIMIT` wide, divided
  across into regions of 0.1 × `WORLD_LIMIT` and 10, gives its last region a width of about
  -2.97e28: its low side rounds up past the node's far side. `within_world` in
  `crates/engine-wasm/src/graph_data/checks.rs` accepts a negative size, since such a far side
  lies before the limit. The second review of ticket 01 of revision-2026-11-28 found it.
- **A grid span whose first row lies after its last.** `Span::cells` in
  `crates/engine/src/spatial.rs` computes `(c1 - c0 + 1) * (r1 - r0 + 1)` in `usize`. A region
  tree whose sizes span about 1e2 to 1e33 keeps a region's position as an `f32` that rounds past
  the far side of its box, so `r0 > r1`. A debug build panics on the subtraction; a release build
  wraps it and counts a wrong number of cells. The review of ticket 07 of revision-2026-11-20
  found it, in `lay_out_regions`, which `laid_parts` has since taken over. Whether graph data the
  bridge accepts reaches it is unconfirmed: the session first decides that with a test through a
  load.
- **addNode sums a nested position from a rounded one.** A load sums a nested node's world
  position along its chain of containers in `f64` and rounds it once (`world_of` in
  `crates/engine-wasm/src/graph_data/load.rs`). `add_node_to` in the same file adds the node's
  relative position to its container's world position, which the engine keeps in `f32`, already
  rounded. The two differ by up to a unit in the last place, and a region's extent with them. The
  property of ticket 12 of revision-2026-11-20 compares their boxes within two such units for
  that reason (`alike` in `crates/engine-wasm/src/properties.rs`). A sum in `f64` from the
  container's `f32` position does not close the gap at depth 2 and more.

Design choices that are open, which the session settles with the human before it implements:

1. A region whose rounded low side passes the far side of what it divides: lay it out from the
   `f64` sides and round both ends, keep its extent at 0 or more, or refuse the division as
   ARCH-one-workspace-per-example refuses an edit past the world's limit rather than cut it.
2. Whether `within_world` refuses a box of negative size.
3. Whether `Span` orders or clamps its rows and columns, or only the cause in the regions is
   fixed and the grid asserts the order.
4. Whether `addNode` sums the chain of relative positions in `f64`, as a load does, so that the
   property compares boxes exactly, or the tolerance of two units stays and its reason is
   recorded where `alike` stands.

## Acceptance criteria

- [ ] Given a node 0.1 × `WORLD_LIMIT` wide divided across into regions of 0.1 × `WORLD_LIMIT`
      and 10, when a load, `addNode`, and `updateNode` lay it out, then either every region has a
      width of 0 or more and lies within the node's box, or the edit is refused before anything
      changes, as choice 1 settles.
- [ ] Given random region trees whose sizes span 1e0 to 1e33, when a load lays them out in a
      debug build, then no box the engine keeps has a negative width or height, no region passes
      the far side of what it divides, and nothing panics.
- [ ] Given bounds whose minimum rounds past their maximum on an axis, when the grid of
      `crates/engine/src/spatial.rs` places them, then it counts the cells they cover without an
      overflow, in a debug and in a release build.
- [ ] Given a node nested at depth 1, 2, and 3 below containers whose positions do not sum
      exactly in `f32`, when the node is added by `addNode` and when the same graph is loaded,
      then their boxes agree as choice 4 settles: exactly, with `alike` comparing exactly, or
      within the two units the property keeps, its reason recorded beside `alike`.

## Read first

- Touches: `crates/engine/src/graph/regions.rs`, `crates/engine/src/spatial.rs`,
  `crates/engine-wasm/src/graph_data/checks.rs`, `crates/engine-wasm/src/graph_data/load.rs`,
  `crates/engine-wasm/src/properties.rs`
- ARCH-regions-are-container-slots (*Division*), ARCH-one-workspace-per-example (*World*),
  ARCH-engine-edits-nested-graph (the sums along a chain of containers, *The spatial index*).
- `WORLD_LIMIT` in `crates/engine/src/geometry.rs`, and `kept` in
  `crates/engine/src/graph/regions.rs`.
- The seam: the properties of `crates/engine-wasm/src/properties.rs`, and the unit tests of
  `crates/engine/src/spatial.rs`.

## Blocked by

- None (can start immediately)

## Mode

with the human: it touches `crates/engine/src/graph/` and `crates/engine-wasm/`, parts the
maintainer reviews, and four design choices above are open.
