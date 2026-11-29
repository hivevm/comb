# A gesture cuts at the world's limit what an edit refuses

- **Observed:** a load, `addNode`, and `updateNode` refuse a box past the world's limit, a moved
  node's and a riding border node's among them, before anything changes (ticket 01 of
  revision-2026-11-28, the human's decisions of 2026-11-28). The gestures stop at the limit
  instead, by ARCH-one-workspace-per-example's rule that a move stops where its far side meets
  the limit:
  - a resize (`Graph::resize`), whose `refit` and `arrange` can move what a region holds;
  - the drag of a line between regions (`move_line`);
  - a move (`translate`, `place`).

  `Graph::place` cuts each node they move, and `position_border` each border node that rides one.
  The human kept the gestures as they are on 2026-11-28.
- **Where:** `resize` in `crates/engine/src/graph/resize.rs`, `move_line` and `refit` in
  `crates/engine/src/graph/regions.rs`, `shift` and `within_world` in
  `crates/engine/src/graph/nodes.rs`, and `position_border` in
  `crates/engine/src/graph/borders.rs`.
