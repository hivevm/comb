# Ticket: The UML example's names and outer rectangles go with their border node

## What to build

The UML example names each companion's leader by `rides`: the name of an entry or exit point, of a
connection point reference, and of a pin rides that border node, and an expansion node's two outer
rectangles ride the middle one. When the user slides any of these leaders along its owner's
outline, round a corner too, what goes with it follows in the same frame. The example drops what
it computed for companions where the engine now does it, and keeps what it still needs.

## Acceptance criteria

- [ ] Given the activity diagram, when the user drags a pin with a name round its action's corner,
      then inspection shows the name beside the pin on the new side.
- [ ] Given that pin, when the user drags its name along the side, then the name moves and the pin
      stays.
- [ ] Given the activity diagram's expansion region, when the user drags an expansion node's middle
      rectangle along the region's outline, then the two outer rectangles stay beside it on its
      side.
- [ ] Given the state diagram, when the user drags an entry point with a name, then the name goes
      with it.
- [ ] Given the example's deletion of a pin, a point, or an expansion node, when the user deletes
      it, then everything that went with it before still goes, and the example's browser tests of
      editing stay green.
- [ ] Given the sidebar, when a name is given to or taken from a pin or a point, then the name's
      border node is added with `rides` or removed.

## Read first

- Touches: `examples/uml/src/diagram.ts`, `examples/uml/src/activity.ts`,
  `examples/uml/src/state-diagram.ts`, `examples/uml/src/shared.ts`, `examples/uml/e2e/`
- ARCH-border-nodes-and-companions, API-edits-report-companion-moves (`rides`),
  ARCH-one-workspace-per-example; the glossary's *Companion* and *Leader*.
- Golden path: `companionsOf` and `nodesOf` of the example, which place companions today.
- Seam: the example's browser tests of the activity and the state diagram and of editing.

## Blocked by

- docs/plan/border-node-companions/02-a-companion-keeps-to-its-leaders-side-and-goes-with-it.md
- docs/plan/border-node-companions/03-an-update-or-a-resize-takes-the-companions-along.md

## Mode

unattended:

- A browser test decides each criterion.
- It touches only `examples/uml/`, no protected part, and a wrong result costs one revert.
- It fits under the cap of DEV-implementer-and-fresh-reviewer once tickets 02 and 03 have merged.
- A red browser test of the example, or a change that a criterion would need outside
  `examples/uml/`, is noticed by the checks and undone by a revert. The criteria green in
  `scripts/check-all.sh` prove it right.
- Stop: when a criterion needs a change outside `examples/uml/`, or after three attempts at the
  same red test, the session leaves its state in this file and hands off.
