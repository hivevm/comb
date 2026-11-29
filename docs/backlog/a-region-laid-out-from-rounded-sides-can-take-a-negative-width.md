# A region laid out from rounded sides can take a negative width

- **Observed:** `laid_parts` rounds each region's low side to `f32`, then takes its extent from
  that rounded side to the end of what it divides. A node 0.1 × `WORLD_LIMIT` wide, divided
  across into regions of 0.1 × `WORLD_LIMIT` and 10, gives its last region a width of about
  -2.97e28: its low side rounds up past the node's far side. `within_world` accepts a negative
  size, since such a far side lies before the limit. The second review of ticket 01 of
  revision-2026-11-28 found it; the ticket left it alone, since the rounding predates the ticket,
  in the layout `laid_parts` took over from `lay_out_regions`.
- **Where:** `laid_parts` and `lay_out_in` in `crates/engine/src/graph/regions.rs`, which
  `arrange` writes; `within_world` in `crates/engine-wasm/src/graph_data/checks.rs`.
