# Ticket: Each row of the UML refusal table is a test of its own

## What to build

The browser test "a connection the table of refusals holds is refused and the sidebar says why;
another pair connects" in `examples/uml/e2e/state-edit.spec.ts` drives every row of `CONNECTIONS`
in one test, under the default timeout of 30 s. Each row is a drag from one connector to another
through `connectWorld`. On 2026-11-29, with a load average of 70 to 150 from parallel sessions,
the test took 11.6 s to 36.4 s on the same code, `main` and the branch of ticket 01 of
backlog-2026-11-29 alike. It failed by its timeout in a full run of `scripts/check-all.sh
--changed` and in three runs of its own. A test whose outcome depends on the machine's load is a
defect ([`AGENTS.md` §5](../../../AGENTS.md#5-quality-bar--definition-of-done)).

Evidence: the backlog entry "The UML test of the table of refusals runs close to its timeout under
load", which this ticket replaces, and the *Doubts* of the pull request of `feat/2026-11-29-b`.

The rows are independent. Each refused row leaves the graph as it was, and the one allowed row
adds its own transition. None shares a costly setup: each needs only the page opened on the state
diagram. So the fix follows *A test's timeout is sized to its work* of `docs/CONVENTIONS.md` by its
second remedy. The test becomes one test per row of `CONNECTIONS`, each opening the page itself,
as the tests of `canDelete` in `examples/metric-tree/e2e/delete.spec.ts` do. Each test asserts what
the old test asserted of its row. `playwright.config.ts` and its timeout stay as they are.

## Acceptance criteria

- [ ] Given `examples/uml/e2e/state-edit.spec.ts`, when Playwright lists its tests, then each row
      of `CONNECTIONS` is a test of its own, named by its source and its target, and the old test
      that drove every row is gone.
- [ ] Given a refused row, when its test runs, then the graph is unchanged, and
      `#connection-refusal` is visible with the reason the row writes.
- [ ] Given the allowed row, when its test runs, then one transition from its source to its target
      is added, and `#connection-refusal` is hidden.
- [ ] Given the reason of a final state in `examples/uml/src/rules.ts`, "UML 2.5.1 lets no
      transition leave a final state (no_outgoing_transitions).", changed by one character, when
      the browser tests of `examples/uml/e2e/state-edit.spec.ts` run, then the test of the row from
      `refused` to `refusal` fails and the tests of the other rows pass. The session watches this
      once and reverts it.
- [ ] Given each new test, when it carries its `Verifies:` line, then the line names G-20 and G-3,
      as the old test's did, and the traceability check passes.
- [ ] Given the project `uml` of `playwright.config.ts`, when `bunx playwright test --project uml
      examples/uml/e2e/state-edit.spec.ts` runs, then every test passes, and the hand-off records
      the time of the slowest test of a row.

## Read first

- Touches: `examples/uml/e2e/state-edit.spec.ts`
- `docs/CONVENTIONS.md`: *A test's timeout is sized to its work*, *What stays is pinned by
  assertions, not by unchanged files*.
- The golden path: the `for` loop over `test` of `canDelete` in
  `examples/metric-tree/e2e/delete.spec.ts`.
- `connectWorld`, `connectorOf`, and `CONNECTIONS` in `examples/uml/e2e/state-edit.spec.ts`.

## Blocked by

- None (can start immediately)

## Mode

unattended:

- the tests decide it: the browser tests of criteria 1 to 3, and the mutation of criterion 4,
  watched fail once;
- it touches `examples/uml/e2e/state-edit.spec.ts` alone, no protected part, and a wrong result
  costs one revert;
- it touches no part the harness ADR, DEV-implementer-and-fresh-reviewer, keeps with the human, and
  fits under its cap of two open pieces of agent work;
- a wrong result shows as a red run of the project `uml`, or as a row that no test drives, which
  the reviewer checks against `CONNECTIONS`;
- the stop: where a row turns out to depend on the row before it, or a test of one row still runs
  past 30 s on an idle machine, the session stops and hands off with its state in this ticket.
