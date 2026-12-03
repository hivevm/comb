# REN-node-shapes-cover-uml names four content node shapes, and its own rules give eight

- **Observed:** The *Content and node shape* part of the Decision says that the *content node
  shapes* are `rectangle`, `rounded-rectangle`, `ellipse`, and `diamond`. The list under that
  same sentence gives an inner rectangle to `pentagon`, `notched-rectangle`, `note`, and `frame`
  as well.
  - The *Height* and *Drawing* rules speak of content node shapes only. Read strictly, the four
    later shapes have no rule for their height, their fill, or their border.
  - The engine treats all eight alike. In `crates/engine/src/shape.rs`, `holds_content` is true
    for every node shape that is neither filled nor captioned, and `outlined` and `height` follow
    it.
  - The sentence predates the normalization: G-18 added the four node shapes to the list, and
    the sentence above it kept naming four. The review of the normalization found it.
- **Where:** `docs/adr/REN-node-shapes-cover-uml.md` (*Content and node shape*),
  `crates/engine/src/shape.rs` (`holds_content`, `outlined`, `height`).
