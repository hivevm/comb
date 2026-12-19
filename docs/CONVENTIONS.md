# Conventions — Comb

> How this project writes code and tests **where no check decides it**: the judgement calls. What
> a module may know, what a test asserts and never does, the shape of an error, how a thing is
> named when the glossary has no word for it. Whoever settles a convention updates this file
> inline, an agent included, in the same change as the review or code that settled it. The
> reviewer always has it ([NUC-documents-are-fixed §6](adr/NUC-documents-are-fixed.md)).

An entry says in a sentence or two what is done and why; the why tells a convention from a habit.
A convention a check can decide is the check, not an entry. One that constrains future choices is
an ADR. What the golden path already shows needs none. Few entries that hold beat many that are
skimmed. The design revision drops what prevented nothing
([`AGENTS.md` §5](../AGENTS.md#5-quality-bar--definition-of-done)).

- **A rule changes everywhere it is stated** — a change to a rule, a step, or a name searches
  the tree for its old wording and for every citation of its anchor, and corrects them in the
  same change. A link check sees the anchor, never a sentence that restates it. A ticket under
  `docs/plan/` whose premise the change makes false, a refusal it adds or a step it already
  takes, is rewritten or withdrawn in the same change: named in a hand-off only, it is claimed and
  worked against a tree that no longer has its problem.
- **A self-test asserts what it builds** — it takes its fixtures from the tree it copies or writes
  them itself, never from the template's own ADRs, scripts, or numbers, so it holds in a derived
  project and after a normalization.
- **Break the feature once, and watch its test fail.** Before a test that verifies a criterion
  lands, the author removes or breaks the behaviour it claims (drops the dashes, skips the
  rebuild, returns every slot) and sees the test go red; the pull request names the breakage.
  A test that passes either way verifies nothing, and reading it rarely shows that. The breakage
  is the one the test claims to decide, not a neighbour of it: a test named for one function's
  refusal is run with that refusal removed. A test that admits more than one outcome fails under
  the breakage in each, or it pins the one outcome the fixed code gives, since an outcome that
  holds either way decides nothing.
- **A random test counts the cases each clause rests on.** A property test over random inputs
  counts, per clause it decides, the cases where that clause and no earlier one settles the result,
  and asserts a floor on each count. A seed, a size, or a spread that leaves no case then fails,
  instead of leaving the clause unchecked silently. It asserts the floors once, after the run, not
  inside a case, where shrinking may never reach them. A floor lies far below the least count of
  many runs, and a comment beside it gives that spread, as `END_FLOOR` of
  `crates/engine-wasm/src/properties.rs` does: a floor at the least count of a few runs fails on a
  rare seed, as the floor of patches beyond the world's limit once did.
- **An oracle owes nothing to the code it judges.** A test computes its expected value from the
  inputs, by brute force or by hand, never from a cache, buffer, or helper of the module under
  test; an oracle that reads the engine's own state agrees with the engine's mistakes. Nor does
  it take its cases from that code: a case the code under test picks is skipped exactly where the
  code errs.
- **Host code may change the graph.** A getter of the host's input, a listener of `onChange`, and
  a veto are the host application's code, and each may call `Comb` again. Read the host's input
  whole before the first look at the store or the engine, and after a veto or a listener returns,
  decide from the graph as it stands then, not from what was found before the call: a slot looked
  up before host code ran may hold another item after it. A veto during whose call Comb tells a
  change to `onChange` ends its gesture with nothing done, a rule `api/editors.ts` writes once for
  every veto ([API-edits-report-companion-moves](adr/API-edits-report-companion-moves.md)).
- **A refusal added at the bridge is traced to the shell's callers.** Before an export refuses a
  value it took until now, each caller in the shell that can hand it that value from inputs the
  host may give, such as an extreme viewport, either guards it or handles the refusal. A browser
  test drives one such input and asserts no page error. An export's refusal that an input event
  reaches is an uncaught error on the host's page.
- **Hostile host code in a test answers within bounds.** A test that hands Comb a getter or a
  `Proxy` whose answers change, as a host application's code may, answers a finite value it
  counts, such as a length that grows once to a few more than the limit, never one that grows on
  every read: under the bug it looks for, the reading loops, and a timeout does not end a loop
  that never yields, so the test hangs instead of failing.
- **Hand the host copies.** What a change or a method gives the host application is a copy, never
  an object the store keeps, since a host that writes into it changes the graph past every check.
  A test of `packages/comb/src/api/changes.test.ts` checks it for every kind of change `onChange`
  delivers, for the arguments of each veto, and for the selection `onSelectionChange` tells, and
  `packages/comb/src/api/boxes.test.ts` for what `boxOf` returns; what any other method returns has
  no such check.
- **Work that should not happen is pinned by a count, never by a time.** A layer, a hand-over to
  the engine, or a probe that should do nothing while the pointer moves or the view pans has a test
  that counts it across such a move (`work()` of `comb/testing`, or a count of its calls), because
  a frame that redoes it still draws the right picture and no other test sees the cost. Where a
  test asserts that something is refused before it crosses into the engine, it counts the
  crossings (`bridgeCalls(name)` of `comb/testing`): a comparison of two timings holds only while
  the work either side happens to cost what it did, and fails on the same code another day.
- **A fault is sprung at a step Comb orders.** A test springs a fault, such as an engine's trap,
  at a step of Comb's own code, such as placing the canvas, not at a step inside PixiJS. A change
  of Comb moves PixiJS's steps, and the test then decides another case, as the lost engine's
  `createComb` test did once Comb made its renderer while the engine loaded.
- **A test's timeout is sized to its work.** A test that runs many edits or gestures takes one of
  two remedies. It sets a timeout of its own, with headroom for a loaded machine, as `HEAVY` of
  `packages/comb/src/api/changes.test.ts` does. Or, where its cases are independent and share no
  costly setup, it runs each case as a test of its own, as the tests of `canDelete` in
  `examples/metric-tree/e2e/delete.spec.ts` do. A default timeout that a loaded machine runs past
  fails on the same code another day. Speed is the benchmark's to measure.
- **A number says where it was taken.** A test or a measurement whose verdict depends on the
  environment (the renderer, the GPU, the display) asserts that environment before it records
  anything, and fails rather than measure a fallback: a silent fallback looks like a result.
- **Geometry is tested on its awkward cases.** A test of paths, bounds, or strokes includes edges
  that run backwards (target left of source), level edges, edges shorter than their arrowhead,
  and edges far from the world's origin and far longer than the viewport, where `f32` rounds by
  more than a pixel; distances are measured to the segment, not to its line. The easy forward
  curve near the origin hides the errors that matter. A new kind of node or end, such as a node
  shape or a dock, is crossed with every rule already reading its neighbours: each dock and the
  loop on each node shape, and the hit test at the near and middle level on the thinnest node it
  allows, a bar 8 high among them. A loop that ignored the node shape and a bar whose connectors
  covered its centre each reached a later ticket because no test crossed them.
- **A bulk path is tried at the limits of a load.** A format or a path that carries a whole load,
  a column, a buffer, a budget's count, is run once at the most a load may hold (the counts,
  lengths, and budgets the bridge crate states), not only at the benchmark's size, before its
  ADR is accepted: what fits 50,010 nodes can pass a length an engine allows at 1,000,000, and the
  load then fails for a host application whose graph the bridge accepts.
- **Check a value as the engine keeps it.** Graph data is judged in the type the engine stores it
  in, not the type it arrived in: `1e300` is a finite `f64` and an infinite `f32`, so a check of
  the wider type lets through what the engine then holds as infinity. Narrow first, then check.
  Clippy's `cast_possible_truncation`, denied outside the tests, makes each narrowing say why it
  holds, by a checked conversion or an `expect` whose reason names what bounds the value, since a
  narrowing written without a look at its range can lose what Q-4 or Q-7 needs. The lint makes the
  author look; it does not check the value after the narrowing, which this entry still asks.
- **A graph mutation's failure is handled.** Where a mutation of the graph returns a `Result`, the
  caller refuses the call with it, or calls `unreachable!` with the reason the mutation cannot
  fail there, such as a slot just built. Clippy's `let_underscore_must_use`, denied in the
  workspace, refuses a result dropped by `let _ =`, since a dropped one hides the failure from
  every test that does not look at its effect. The lint does not see `.ok()` or `drop`, which
  this entry still forbids.
- **Cite the clause a test decides.** A `Verifies:` names the ADR or criterion whose text says what
  the test asserts, read in that text, not the one nearest the code; a test or check that decides
  none says so. A citation of a neighbour passes the traceability check and tells the next reader
  that a decision holds which nothing tests. While a successor ADR is proposed, only the tests and
  text of the clauses it changes or adds cite it. The rest keep citing the accepted ADR. The change
  that accepts the successor moves them.
- **A check fails on what it cannot read.** A check that reads its subjects from a source (names
  from an interface, files under a root, marks from the bridge) fails, naming the source, where it
  reads none or meets a shape it does not know, and its self-test plays that case; a check that
  reads nothing passes everything.
- **The UML example tells a relationship by its kind's family of colour.** A kind of relationship
  is told by its family of colour, its dash, and its arrowhead, as
  `examples/uml/src/relationships.ts` lists it; where those leave two kinds alike, the label names
  the kind, since Comb has no diamond and no arrowhead at the source. Each colour carries white
  label text at a contrast of at least 4.5.
- **The UML example draws a state diagram in UML's node shapes.** Each kind takes the node shape
  UML gives it, so that a reader who knows UML reads the kind from the shape and no label names it.
  A pseudostate has no content and is as small as its node shape allows, a mark on the path and
  never a state. A transition the user connects docks on the outline at both ends, as the seeded
  ones do, not in the middle of one side (API-edges-dock-nodes-or-edges).
- **The UML example draws an activity diagram in the building blocks settled for it.**
  `ACTIVITY_SHAPES` in `examples/uml/src/activity.ts` is the one source of each kind's building
  block, shared by a load and the notation diagram, as tickets 12 and 14 of uml-diagrams settled
  them with the human. A drop the example refuses says in the sidebar why, and, where it can,
  where to drop instead.
- **The UML example draws a use case diagram in the building blocks settled for it.**
  `USE_CASE_SHAPES` in `examples/uml/src/use-case-diagram.ts` is the one source of each kind's
  building block, read by a load, a drop, and the veto of a move alike, as ticket 13 of
  uml-diagrams settled them with the human.
- **The UML example's rules of connection are a table of what they refuse.** `allows` and
  `refusal` in `examples/uml/src/rules.ts` answer from the kinds of the two ends and of the
  relationship, against a table of refused combinations, each with why, the first that holds
  saying it; `examples/uml/src/rules.test.ts` writes that table out, not read from the rules. The
  sidebar says why where the table refuses a user's connection, and offers only the kinds it
  allows. A diagram that adds kinds of node adds its refusals, each with its reason, to the table
  and to its test.
- **What stays is pinned by assertions, not by unchanged files.** A spec's *Existing behaviour*
  or a ticket's criterion that existing tests run unchanged names the assertions that must hold,
  and expects a test that only follows a new field, argument, or signature to change with it;
  such a change is listed in the hand-off with its reason. A promise that test files stay as they
  are breaks at the first new field, and its criterion closes disputed while the behaviour held.
- **A ticket names its paths in full.** *What to build* and *Acceptance criteria* write every path
  from the repository root, `packages/comb/src/api/editors.ts` and not `api/editors.ts`, so that
  `scripts/host/github/check-plan-modes.sh` reads each one against the protected parts of
  [DEV-implementer-and-fresh-reviewer](adr/DEV-implementer-and-fresh-reviewer.md); a short form
  passes that check unread.
- **A premise is read in the code.** An ADR or a ticket that states how the system behaves today,
  such as the order the scene draws in or what a counter signals, names the function, the test, or
  the ADR it read that in. A premise written from memory reads as true to the reviewer, who has no
  reason to open the engine, and a decision built on a false one decides the wrong problem. A
  spec or a ticket that asks for a refusal names, in the same way, the gesture or the call that
  can hand over what it refuses, and what Comb refuses of it already: a criterion that refuses
  what Comb refuses first, such as an edge of a node with itself where the host application does
  not allow loops (`selfEdge`), or what no gesture produces, cannot arise, and its ticket closes
  with the criterion disputed. A hand-off that names a speed-up for the human points to the line
  of the code that does the work it would remove, beside the profile that shows its cost. A
  profile shows where time goes, not why. One hand-off named a map that `edges_of` would stop
  building twice. The code builds it once, and the session sent to remove it found that out.
- **A host application's copy follows what Comb took.** The UML example, like any host
  application that keeps its own copy of the graph, writes into that copy only after Comb took the
  change, from what `onChange` tells or after the call returned, never before the call: Comb may
  refuse it, as a text past its limits, and the copy then holds what the canvas does not show. It
  takes each change into its graph through `applyChange`
  ([API-export-apply-change](adr/API-export-apply-change.md)). After the load, it writes nothing
  else into its graph, only into its own records beside it. It
  stores a node's kind and never works it out again from a text the user edits, such as a
  stereotype, which once turned a class into a package.
- **A check's cases are a table** — a new or changed case goes into the table before the code
  that meets it. A case expects a key, a rule identifier and a reason word that the message ends
  in, such as `[docs/adr-index:twice]`, and the data of the finding, never its wording, so that
  rewording a message breaks no port. That a check has a table and its self-test reads it is the
  rule `docs/check-tables` of `scripts/check-docs.sh`.
- **A self-test decides by what it sees, never by the clock** — a case asserts an output, a file,
  or a process, since a case timed in seconds breaks on a loaded runner, as one of the runner's did
  (#78). A time bound only fails a run that hangs.
- **A skill points at the runner's sensor line** — a skill reads a sensor from its line in
  `scripts/check-all.sh --verbose`, and names its script only to pass another option, to run it on
  instruction, to read its report apart from the runner's, as the plain-rules sensor is (#104), or
  to read it in a loop where a run of the runner costs many times the sensor's, as the dispatcher
  reads the frontier once per wave.
- **A boundary between modules is a row of one reader.** Which module must not import which is a
  row of rule 6 of `scripts/check-structure.sh`: a set of files, the modules they must not import,
  and the names they may import of them. A test does not read imports for a boundary with a
  pattern of its own: each such pattern sees a different set of the forms an import is written in.
  A set names its files by globs, so a new file falls into it; a helper beside them is taken out by
  name.
