# CE-019 frame timing implementation and checks

CE-019 implements buffered telemetry for FR-06 under the
[CE-018 protocol](performance-protocol.md), Q1–Q5 and the existing display
and navigation policies. The implementation is awaiting native release smoke
and review. No readiness or performance gate has been evaluated here.

## Run a capture

Run these commands from the repository root on the target graphical session.

```bash
unset CARGO_TARGET_DIR
(cd assets/reference && sha256sum --check SHA256SUMS)
cargo build --release --locked
capture_root=$(mktemp -d)
BELLA_TIMING_CAPTURE="$capture_root/ce019-smoke" BELLA_TIMING_SMOKE=1 target/release/bella
```

The smoke mode uses 1 second of warmup and 2 seconds of measurement. For a
full-duration **live-navigation** timing capture, leave `BELLA_TIMING_SMOKE`
unset and use a fresh directory.

```bash
env -u BELLA_TIMING_SMOKE BELLA_TIMING_CAPTURE="$capture_root/ce019-live" target/release/bella
```

Full duration uses 10 seconds of warmup and 60 seconds of measurement. Both
modes use live navigation and are labeled instrumentation in the output.
[CE-020](../TASKS/CE-020-repeatable-camera-route.md) owns the route and the
invocation for comparable measurements. With `BELLA_TIMING_CAPTURE` unset the
demo performs no telemetry I/O, preallocates no sample rows and uses the
ordinary renderer without triangle accounting.

The capture path must be new and its parent must exist. Focus the drawable
window and allow normal cursor capture, using the usual click if recapture
is required. Leave the window focused and stationary until the console
reports the result. The demo stays open after a completed or aborted attempt
and retains its usual Escape and close behavior. Each new process can make
one attempt. The files are:

- `attempt.txt` records the started state, terminal outcome and reason for
  abort, or row count, summed cadence and cadence rate for completion.
- `metadata.txt` records build, runtime, assets and display observations.
  It uses key-value lines with Rust-debug-quoted strings and escaped controls.
- `frames.csv` stores raw rows. `summary.csv` reports count, mean, nearest-rank
  median/p95/p99, max and count and fraction strictly above 16,670,000 ns for
  interval, update sum, CPU render and CPU-side presentation call. Retain raw
  rows for independent recomputation. A terminal complete record identifies
  available results if an output write leaves partial files.

## Timing and exclusions

Warmup starts on the first focused, drawable, captured redraw. The first
redraw after at least the requested warmup establishes offset zero. Each row
covers a redraw start through the next redraw start and includes all host
`App::update` calls starting in that interval, including a count and summed
wall time of zero where applicable. CPU render covers frame validation, color
and depth clears, and the CPU render pipeline. The presentation timer starts
immediately before `pixels::render_with` and ends when it returns. It measures
CPU-side wall time, including blocking, and does not measure GPU completion
or scanout. Submitted triangles count the source mesh draw inputs. Post-clip
triangles count rasterizer inputs after face culling and all clipping, before
any rasterizer rejection.

The first redraw start at or after the measurement duration closes the previous
row with its full interval and ends capture. Up to 100,000 rows are reserved
before warmup. No sample is printed or written inside the measured interval.
Known focus/capture loss, actual resize, scale change, move, occlusion,
suspension, unsuccessful presentation, incomplete frame, exit, clock anomaly,
metadata failure and buffer limits abort the attempt. Aborted rows are
discarded. An interrupted process with no terminal record has no usable
capture. pixels 0.13 retries initial surface acquisition internally; only
unsuccessful returns and host-observable failures can be classified as failures.

Descriptive native metadata is collected before row zero. The active redraw
path compares the cached winit monitor identity, size, refresh and scale,
together with the window scale, the host's cached physical surface size and
the acknowledged cursor capture mode. The check starts when a complete
monitor observation becomes available during warmup and runs through the
redraw that closes the last measured interval. Any observed change aborts
before completing the affected row, even if the output would later be
restored. Winit's public Wayland monitor getter clones its cached output
list. The comparison uses no external commands or file I/O. This overhead
is part of observed cadence and is outside the update, CPU-render and
presentation-call timers.

The implementation records the actual winit connection and wgpu adapter,
the session environment and the locked stack's `WGPU_BACKEND`,
`WGPU_ADAPTER_NAME`, `WGPU_POWER_PREF` and `WINIT_UNIX_BACKEND` overrides.
It records physical and internal dimensions, window and monitor scale, the
process-local winit monitor ID, monitor name, size and refresh, requested
AutoVsync and unknown effective mode. Winit's Wayland monitor name is model/make.
The connector assignment and the Q1 display layout, full visibility, power
settings and background load remain operator observations. A compositor change
that occurs and reverts between redraws without a relevant winit event, or a
grab loss winit does not report through focus or lifecycle events, cannot be
detected here. Keep the target display configuration fixed during capture.
Missing required native metadata or a reported software adapter aborts.
An adapter API whose driver fields are absent cannot supply valid capture metadata.

## Provenance and headless verification

This worktree started clean at
`f8a199d9c66332532f2a5c0d4b47870c6aa6cd9e`. Initial implementation source was
`a643a2adaa1abaa9f380abca174b8d26c4345ce3`. This report describes the
review follow-up at `f58a9dc9b22dfa9fc109e333737cbb446a53aff9`. The source
was tested and built before its focused commit, with identical compile inputs
between the verified build and that commit. This report is a later documentation
change. Integrator re-review and the required target-native smoke remain pending.

- `bash scripts/verify.sh` with `CARGO_TARGET_DIR` unset passed 94 headless
  tests, scoped rustfmt, Clippy, all-target check and debug build. The new tests
  cover warmup, update attribution, zero updates, full final interval, row cap,
  suspension, incomplete frames, backwards observations, synthetic quantiles,
  post-clip counts, transient monitor changes followed by restore (including a
  change at the closing redraw), and graphics-selection override metadata.
  Existing unused and dead code, approximate projection constant, indexed range
  loop, unnecessary binding and module naming warnings remain.
- `cargo build --release --locked` with private target passed with existing
  warnings. rustc was 1.95.0 (59807616e 2026-04-14), Cargo 1.95.0
  (f2d3ce0bd 2026-03-21), profile `release`, opt level 3, release debug false,
  target `x86_64-unknown-linux-gnu` and empty encoded Rust flags.
- The embedded build-input SHA-256 was
  `7d2e2772044a69de28fb8fccf95b57abafc732fed361f456abfb1f284c179265`.
  The release binary SHA-256 was
  `3e40d0d8c7abb9e349ad7f1c80b581ae11ffdcb86e6d011658b9c3895b6bb613`.
  Cargo.lock SHA-256 was
  `776d6e223846dc4b8b2a8a177c713b13cf356f2d24c378ad018054642bb7a485`.
- `(cd assets/reference && sha256sum --check SHA256SUMS)` verified
  `scene.obj` (`50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1`)
  and `orientation.png` (`d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37`).

Cargo runs `build.rs` before compiling the binary. It hashes a filename-sorted
GNU sha256sum manifest covering every entry under `src/`, including WGSL and
inactive Rust source, plus `build.rs`, `Cargo.toml` and `Cargo.lock`. Recompute
the fingerprint from the same input tree with:

```bash
{ printf '%s\0' Cargo.toml Cargo.lock build.rs; find src -type f -print0; } |
  LC_ALL=C sort -z | xargs -0 sha256sum -- | sha256sum
```

The fingerprint preserves paths and content within that input set. It does
not enumerate external Cargo configuration or cached dependency source.
Use the locked release build in a frozen checkout with standard release settings
and no external configuration or environment override of settings such as LTO.
The recorded Cargo profile variables do not enumerate every effective compiler
option. The embedded fingerprint, Cargo/compiler/profile metadata and runtime
executable SHA-256 distinguish the built artifact and its compile inputs
from the separately reported runtime Git HEAD, status and lock digest.
Executable hashing uses `/proc/<Bella PID>/exe` on Linux to identify the
loaded executable even if the command's pathname has been replaced. Asset hashes
are taken before loading and confirmed after loading. Keep assets immutable
for the attempt. The full required smoke and comparable run evidence must
come from the selected target session.
