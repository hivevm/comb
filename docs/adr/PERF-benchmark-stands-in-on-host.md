# PERF-benchmark-stands-in-on-host: The benchmark can measure in a Chrome on the host, its page's CPU slowed by a factor its record names, as the reference machine's stand-in

- **Status:** 🟢 accepted
- **Date:** 2026-11-02
- **Deciders:** Markus Brigl
- **Applies to:** `bench/run.ts` and its tests under `bench/`, `bench/compare.ts`, `.devcontainer/devcontainer.json`, and the **Benchmark** part of `README.md`

## Context

Q-1 and Q-2 are measured on the reference machine: a laptop with four cores and an integrated GPU
of the class of Intel Iris Xe or AMD Radeon 680M, in current stable Chrome. The specification lets
a machine whose GPU is no stronger than that class stand in for it. The benchmark then slows the
machine's processor to the class, and its record names the factor. The maintainer's machine is
such a stand-in: an Intel UHD Graphics 770, weaker than the class, beside an Intel Core i7-13700.

`bun run bench` launches Playwright's Chromium where it runs
([DEV-bun-vite-wasm-pack](DEV-bun-vite-wasm-pack.md)). The maintainer works in the Dev Container,
which has no display and no GPU. It sees no `/dev/dri`, and Chromium in it renders on SwiftShader,
whose frame times are raster-bound and say nothing about a GPU. A launched browser measures a GPU
only outside the container, with Bun, Rust, and the WebAssembly target set up on the host a second
time.

A Chrome on the host draws with the host's GPU and its drivers, which is what Q-1 and Q-2 ask:

- Playwright attaches to a running Chromium-based browser through the DevTools protocol
  (`connectOverCDP`).
- Chrome serves that protocol on a debugging port bound to `127.0.0.1` of the host, which the
  container does not reach. Since Chrome 136 it serves it only for a profile other than the
  default one.
- Chrome refuses a request to that port whose Host header is a name other than `localhost`. The
  run therefore resolves the host's name and attaches by its address (`bench/options.ts`).
- On Linux, Docker gives a container the host's address on its bridge as `host.docker.internal`
  where the container starts with `--add-host=host.docker.internal:host-gateway`.
- VS Code forwards a port the container serves to `localhost` of the host.

The host's processor runs too fast for the reference. The i7-13700 is a desktop processor of
sixteen cores. By the maintainer's estimate, one of its cores is about one and a half to two times
one of a laptop processor of the Iris Xe's generation. No reference laptop has been measured to
set the gap by. A GPU-bound frame on the host judges Q-1 more strictly than the reference would.
The load, the first frame, and the WebAssembly of every gesture run on the page's main thread, and
the host judges them too kindly. Chrome slows a page's CPU by a factor through the DevTools
protocol, `Emulation.setCPUThrottlingRate`. It slows the page, not the GPU process.

The host's baselines, `bench/baselines/13th-gen-intel-r-core-tm-i7-13700.json` and its `.shaped`
twin, are runs of an attached Chrome 158 with the page's CPU slowed by 2
([PERF-benchmark-judges-q1-q2](PERF-benchmark-judges-q1-q2.md)).

## Decision

We will let `bun run bench` attach to a Chrome on the host and slow the measured page's CPU by a
factor its record names. The maintainer then measures from the Dev Container on a machine that
stands in for the reference machine.

- **The browser:**
  - Given `BENCH_CDP` with the address where a Chrome serves the DevTools protocol, the run
    attaches to that Chrome instead of launching Chromium.
  - Without `BENCH_CDP`, the run launches Chromium.
- **On the host, for a measurement only:**
  - The maintainer starts Chrome with `--remote-debugging-port=9222` and a `--user-data-dir` of a
    fresh, empty directory. That directory is never the maintainer's own profile.
  - The maintainer starts
    `socat TCP-LISTEN:9223,bind=<the Docker bridge's address>,fork TCP:127.0.0.1:9222`. It listens
    on the bridge alone, not on the network.
  - Both end with the measurement.
- **The container:**
  - `devcontainer.json` adds `--add-host=host.docker.internal:host-gateway` to its run arguments.
  - `devcontainer.json` forwards 4173, where the benchmark's preview server listens.
  - Nothing else of the container changes, and the container reaches no container engine
    ([NUC-container-hides-host-daemon](NUC-container-hides-host-daemon.md),
    [SEC-no-container-engine](SEC-no-container-engine.md)).
- **The attached run:**
  - With `BENCH_CDP=http://host.docker.internal:9223`, the run attaches to that browser.
  - It opens its pages in a context of its own, at the size it launches with.
  - It loads the example from `http://localhost:4173`, which VS Code forwards to the host.
  - It closes only what it opened.
- **The slowdown:**
  - Given `BENCH_CPU_THROTTLE`, the run slows the CPU of the page it measures by that factor,
    through `Emulation.setCPUThrottlingRate`.
  - The factor must be a finite number of at least 1. The run refuses any other value before it
    measures.
  - Without the variable, the run slows nothing.
  - The slowdown holds for the whole run: the load, the first frame, every gesture, and the
    reference workload. So every number of one run is slowed alike.
  - The maintainer measures by the factor 2 on their machine.
- **The record:**
  - A run records whether it measured an attached browser. An attached run records the browser's
    version and the GPU its WebGL reports, beside the CPU model.
  - A run records `cpuThrottle`, 1 where nothing was slowed.
  - `bench/compare.ts` compares a run only with baselines of the same factor. It refuses a run of
    another factor and names both factors.
- **The README** says the steps on the host, the commands above among them.

**Out of scope:**

- slowing the GPU;
- deriving the factor from a measurement of a reference laptop, which a later change takes up when
  one exists;
- which machine is the reference, and which stands in for it, which the specification decides.

## Latitude

None.

## Alternatives considered

The way to a GPU:

- **The GPU into the container** — `--device=/dev/dri`, the render groups, a Mesa driver in the
  image, and the host's X11 or Wayland socket for a window. Chromium runs where the benchmark does.
  But the socket hands the container the host's desktop, its input and its screen, and the image
  grows by a graphics stack.
- **`--network=host`** — the container reaches the debugging port, and Chrome reaches the preview
  server, with no forwarder. But the container then sees every port of the host the whole time,
  not only during a measurement.
- **A script in the repository that the host runs** — one command starts Chrome and the forwarder
  and stops both. But code of the repository then runs on the host, outside the container's
  boundary, which nothing else of the work does.
- **The measurement outside the container** — no change, but the toolchain is set up a second time
  on the host and kept in step with the container's by hand.

The processor:

- **No throttling** — the numbers as the machine gives them. Q-2 then stays indicative only on a
  processor this much faster.
- **A factor derived from the reference workload** — slowing until its JavaScript and WebAssembly
  loops take what a reference laptop takes. It is exact where such a laptop has been measured, and
  none has.
- **Throttling the load and the first frame alone** — Q-2 slowed, Q-1 not. But the gestures run
  WebAssembly on the same thread, and a run whose numbers are slowed unevenly compares with
  nothing.

## Sources / Prior art

- Playwright, `browserType.connectOverCDP`: Chromium-based browsers only, and "significantly lower
  fidelity than the Playwright protocol connection" —
  <https://playwright.dev/docs/api/class-browsertype>.
- Chrome 136 refuses remote debugging on the default profile directory —
  <https://groups.google.com/a/chromium.org/g/chromium-dev/c/Hk-7w9j0j3I>,
  <https://github.com/trycua/cua/issues/2916> (both checked 2026-11-02).
- Docker, `--add-host=host.docker.internal:host-gateway` on Linux, Docker 20.10 and later.
- Chrome DevTools Protocol, `Emulation.setCPUThrottlingRate`, "a slowdown factor (1 is no
  throttle, 2 is 2x slowdown)", as Playwright 1.x types it in
  `playwright-core/types/protocol.d.ts` (checked 2026-11-02).
- The maintainer's machine as the container sees it, 2026-11-02: a Dell Precision 3460, Intel Core
  i7-13700, Intel UHD Graphics 770 (PCI 8086:a780), no `/dev/dri` in the container.
- The host's baselines under `bench/baselines/`, recorded in pull requests #141 and #147.

## Consequences

- Positive: Q-1 and Q-2 are measured from the container in current stable Chrome on the host's
  GPU, as the specification names the browser, with no second toolchain on the host.
- Positive: the container gains one host name and one forwarded port. The bridge and the
  debugging port exist only while a measurement runs.
- Positive: Q-2 and the CPU part of Q-1 are judged on a processor closer to the reference's. The
  record holds the factor for a later correction.
- Negative / trade-offs: while a measurement runs, any process on the host or in a container on
  the bridge that reaches the port controls that Chrome. The throwaway profile holds nothing worth
  taking.
- Negative / trade-offs: an attached browser is driven with less fidelity than one Playwright
  launches, and with other arguments than the benchmark's launch passes. The record says which
  measured, so a run of one kind is compared with the baselines of that kind only.
- Negative / trade-offs: the steps on the host, Chrome's flags and socat, are the maintainer's to
  run by hand.
- Negative / trade-offs: the factor is an estimate. A run slowed by 2 that holds Q-2 says that
  Q-2 holds on a laptop half as fast per core as the i7-13700, nothing about one slower still.
- Negative / trade-offs: the protocol slows the page's threads in time slices, not as a slower core
  would. Caches and memory stay as fast as the machine's.
- Follow-ups: the factor, once a reference laptop has been measured.

## Enforcement

Each test below cites this ADR with `Verifies: PERF-benchmark-stands-in-on-host`.

- **The browser and the slowdown:** tests in `bench/options.test.ts` assert:
  - that the run launches Chromium without `BENCH_CDP`, and attaches to the address it gives;
  - that the address attached to names the host by its IP address;
  - that a `BENCH_CDP` that names no `http` address with a host and a number is refused;
  - that `BENCH_CPU_THROTTLE` slows by its factor, 1 without it, and refuses a factor below 1 or
    not finite.
- **The record:** tests in `bench/compare.test.ts` assert:
  - that the median of attached, slowed runs keeps both, so that a baseline taken from it
    compares;
  - that a run of an attached browser is not compared with a baseline of a launched one;
  - that runs of an attached browser that differ only in its version compare and median together;
  - that a run of a CPU slowed by another factor than the baseline's is not compared.
- **The container:** `scripts/test-check-container.sh` asserts that `scripts/check-container.sh`
  fails where `devcontainer.json` names no `--add-host=host.docker.internal:host-gateway`, or does
  not forward 4173.

**Not mechanically decidable:** that the attached Chrome runs on the host with a throwaway profile,
and that the forwarder listens on the bridge alone. The README's steps say so, and the record names
the browser and the GPU it measured.
