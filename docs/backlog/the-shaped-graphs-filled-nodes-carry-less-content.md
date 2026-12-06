# The shaped graph's filled nodes carry less content than the metric tree's

- **Observed:** The shaped graph (PERF-benchmark-measures-named-graph) holds 57,156 texts, the
  metric tree 100,020, at 50,010 nodes each. Its baselines of 2026-12-06, the host's and the AMD
  EPYC 9V74's, take that in. Fewer texts make a load and a frame cheaper, which may hide what the
  shaped graph's edge placement, docking on outlines and loops, costs. Whether to fill its nodes
  as the metric tree's are is open; a change of its content moves its baselines.

  This was an observation of the backlog entry on the shaped graph's baselines, which the
  baselines of 2026-12-06 closed.
- **Where:** `bench/` (the shaped graph's generator), `bench/baselines/*.shaped.json`.
