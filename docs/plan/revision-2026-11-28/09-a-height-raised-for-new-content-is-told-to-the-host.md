# Ticket: A height the engine raises for new content is told to the host application

## What to build

A host application that keeps its copy of the graph through `applyChange` holds each node's height
as the engine holds it, also after an edit of the node's content. Today an `updateNode` whose patch
gives a node new content that needs more than its height has the engine raise the height
(REN-node-content-and-hits), but the `nodeUpdated` that `onChange` tells carries a `height` only
where the patch named one: `NODE_PATCH_READS` of `packages/comb/src/api/changes.ts` reads each
field the patch changed, and content alone leaves `height` out. The copy keeps the old height, and
a load of the copy raises it again. Ticket 07 of revision-2026-11-28 named it under *Unsure*, its
test's fixture avoids it, and the human decided on 2026-11-29 that it becomes this ticket.

A `nodeUpdated` whose patch changes the content of a node with a given height also tells the
node's height as the engine holds it after the edit, so that `applyChange` keeps the copy's height
current. By the human's decision of 2026-11-29, the ticket covers every edit that raises a given
height without telling it: the session finds each, such as a font hand-over or a resize below the
content's height, and makes each tell the height, with a test.

## Acceptance criteria

- [ ] Given a node with a given height and a copy kept by `applyChange` from `onChange`, when the
      host updates the node's content to content that needs more than that height, then the
      `nodeUpdated` told carries the raised height and the copy's height equals the engine's.
- [ ] Given the same edit with content that fits the given height, when it is told, then the
      height told, if any, equals the height the engine holds, and the copy is unchanged in height.
- [ ] Given a node the host added without a height, when its content changes, then the copy holds
      no height for it, as API-export-apply-change decides.
- [ ] Given the copy test of `packages/comb/src/api/changes.test.ts` ("a copy applyChange keeps
      from onChange alone equals, after every edit, the graph Comb holds, field by field"), when
      its `DRIVES` gain an edit of content that raises a given height, then it passes, and fails
      with the height left out of the delivery.
- [ ] Given each other edit the session finds that raises a given height, when it is told, then
      the copy kept by `applyChange` holds the height the engine holds, and a test drives it.

## Read first

- Touches: `packages/comb/src/api/changes.ts`, `packages/comb/src/api/changes.test.ts`,
  `docs/adr/API-export-apply-change.md`
- API-export-apply-change (*Decision*, the sentences on heights), API-edits-report-division-moves
  (*Delivery*), REN-node-content-and-hits (*The height a host application asks*).
- `docs/CONVENTIONS.md`: *A host application's copy follows what Comb took*, *Break the feature
  once, and watch its test fail*.

## Blocked by

- None (can start immediately)

## Mode

with the human: what `onChange` tells is the public interface the maintainer reviews, and the
sentences of API-export-apply-change on heights may need a revision, which the human reviews
before the implementation.
