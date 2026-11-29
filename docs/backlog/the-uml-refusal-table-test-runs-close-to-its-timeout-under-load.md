# The UML test of the table of refusals runs close to its timeout under load

- **Observed:** the end-to-end test "a connection the table of refusals holds is refused and the
  sidebar says why; another pair connects" drives every row of `CONNECTIONS`, each a drag from one
  connector to another, in one test under the default timeout of 30 s. On 2026-11-29, with a load
  average of 70 to 150 from parallel sessions, it took 11.6 s to 36.4 s on the same code, `main`
  and the branch of ticket 01 of backlog-2026-11-29 alike. On that branch it failed by its timeout
  in a full run of `scripts/check-all.sh --changed` and in three runs of its own. A test whose
  outcome depends on the machine's load is a defect
  ([`AGENTS.md` §5](../../AGENTS.md#5-quality-bar--definition-of-done)). Found by ticket 01 of
  backlog-2026-11-29.
- **Where:** `examples/uml/e2e/state-edit.spec.ts`, the test of that name and its helper
  `connectWorld`; the timeout of `playwright.config.ts`.
