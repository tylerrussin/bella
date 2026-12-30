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

Native metadata is read immediately before the sample window and checked again
after closing it. The implementation reports the actual winit connection and
wgpu adapter separately from session environment and build information.
It records physical and internal dimensions, app scale, the winit monitor
name, monitor size and refresh, requested AutoVsync and unknown effective mode.
winit's Wayland monitor name is model/make. The connector assignment and the
Q1 display layout, full visibility, power settings and background load remain
operator observations. Winit 0.28 does not expose every compositor transition.
A transient same-scale output change reverted between boundary observations can
escape detection if it raises no relevant window event. Keep the target
display configuration fixed during capture. Missing required native metadata
or a reported software adapter aborts. An adapter API whose driver fields
are absent cannot supply valid capture metadata.

## Provenance and headless verification

This worktree started clean at
`f8a199d9c66332532f2a5c0d4b47870c6aa6cd9e`. The implementation source commit
is `a643a2adaa1abaa9f380abca174b8d26c4345ce3`. The source was tested and built
before its focused commit, with no changes to the compile inputs between the
verified build and that commit. This report is a later documentation change.
Integrator review and the required target-native smoke remain pending.

- `bash scripts/verify.sh` with `CARGO_TARGET_DIR` unset passed 92 headless
  tests, scoped rustfmt, Clippy, all-target check and debug build. The new tests
  cover warmup, update attribution, zero updates, full final interval, row cap,
  suspension, incomplete frames, backwards observations, synthetic quantiles
  and post-clip counts. Existing unused/dead code, approximate projection
  constant, manual range loop, let-return and module naming warnings remain.
- `cargo build --release --locked` with private target passed with existing
  warnings. rustc was 1.95.0 (59807616e 2026-04-14), Cargo 1.95.0
  (f2d3ce0bd 2026-03-21), profile `release`, opt level 3, release debug false,
  target `x86_64-unknown-linux-gnu` and empty encoded Rust flags.
- The embedded build-input SHA-256 was
  `29dfcc91a50639ca789164722c6ab51d563fc0a692ccbbc1bdc94215ced277d1`.
  The release binary SHA-256 was
  `f47780ce16b8c5521eade9747190245d4d8f00638c35602dddf8e33a4730f50e`.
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
Use the locked release build in a frozen checkout without custom toolchain
wrappers or build overrides. The embedded fingerprint, Cargo/compiler/profile
metadata and runtime executable SHA-256 distinguish the built artifact and
its compile inputs from the separately reported runtime Git HEAD, status and
lock digest. Executable hashing uses `/proc/<pid>/exe` on Linux. Asset hashes
are taken before loading and confirmed after loading. Keep assets immutable
for the attempt. The full required smoke and comparable run evidence must
come from the selected target session.
