# CE-018 release protocol — owner approved

[FR-06 / Q5](../PRD.md): owner approved the proposed protocol and tolerances
in the structured reply on 2026-12-30 during orchestration. [Q1–4](../DECISIONS.md)
constrain this protocol. No timing results or readiness acceptance are implied.

## Freeze the workload

Use the Q1 i7-1265U, 32 GB class, Iris Xe/i915 system on Ubuntu GNOME
Wayland, AC power, balanced profile. Keep both displays in Q1 configuration.
Place a focused, fully visible 800×600 physical client on DP-3 (Dell P2723D,
2560×1440, scale 1, approximately 59.951 Hz). Use 800×600 internal pixels,
automatic adapter/API selection, default AutoVsync and no extra frame limiter.
Stop other builds, demos, profiling, recording and heavy background work.

From a clean frozen checkout at the repository root, record HEAD, status,
Cargo.lock hash, rustc -Vv and cargo -V. Run the following before collecting.

```bash
(cd assets/reference && sha256sum --check SHA256SUMS)
bash scripts/verify.sh
cargo build --release --locked
```

Use standard release settings without flags or profile overrides. CE-020 must
provide and record the exact opt-in replay invocation for that binary. There
is no replay command yet. Keep startup, logging and file writes outside timing.

Use [CE-003](../../../../assets/reference/README.md) unchanged. Record both
hashes, 16 input triangles, bounds X ±6, Y 0–5, Z 3–14 and one 32×32 RGBA8
texture (4096 decoded bytes). Use identity placement, full brightness, opaque
point sampling, vertical FOV 90°, near 0.1 and far 1000 per Q3. This tests the
small demo only. Larger editor workloads need separate agreement.

## Route reference-v1

Sample elapsed monotonic time at redraw start modulo 20 seconds. Linearly
interpolate each column between adjacent keys using elapsed fraction, with
eye Y fixed at 1.7 and angles in radians. Apply this absolute pose before
render, overriding live motion while preserving exit and lifecycle events.

| Seconds | X | Z | Yaw | Pitch |
| --- | ---: | ---: | ---: | ---: |
| 0 | 0 | 0 | 0 | 0 |
| 5 | 0 | 5 | 0 | -0.35 |
| 10 | 3 | 5 | 0.65 | -0.2 |
| 15 | -3 | 5 | -0.65 | -0.2 |
| 20 | 0 | 0 | 0 | 0 |

Run three fresh processes sequentially with identical settings. Start warmup
on the first focused, drawable, captured redraw. After at least 10 seconds,
restart the route clock at zero on the next redraw. Include every redraw
starting in [0,60) seconds. The first start at or after 60 closes the final
interval and ends capture. Keep the entire last interval, including overshoot.

## Capture and interpretation

Use monotonic Instant differences in integer nanoseconds. Preallocate at most
100,000 interval rows. For each start-to-next-start interval retain start
offset, duration, CPU render including clears, time inside pixels.render(),
submitted and post-clip triangle counts, and count and summed wall time of
update calls starting in that interval (including zero). Time route selection
and pose application as update work as well, without double counting. Cadence
includes event scheduling and waits. Presentation-call time includes CPU-side
blocking and neither it nor cadence proves GPU completion or scanout.

Record kernel, session, actual winit connection, GPU/API and driver from adapter
info plus system versions, monitor, refresh, scale, physical and internal
dimensions and requested presentation mode per run. Label unobservable effective
mode unknown. Do not infer the backend from installed software. Missing required
metadata, software fallback or target deviations block comparable evidence.
Abort and log interrupted attempts (focus/capture loss, resize, suspend,
display change, failed present, exit, clock anomaly, missing data or buffer
overflow). Repeat the entire affected run. Never trim slow frames or replace
a complete slow run.

Save raw rows, attempt log and metadata. Independently recompute each series
per run with count, arithmetic mean, median, p95, p99, maximum and count and
fraction strictly above 16,670,000 ns. Use sorted one-based rank ceil(p × N)
for all quantiles, including median. Report min–max across runs for each summary
and cadence rate N divided by summed interval seconds. Never pool for acceptance.

Approved near-60 cadence requires **every run** to have p95 ≤17,170,000 ns
and mean ≤16,840,000 ns before rounding. The 0.50 ms tail allowance covers
possible scheduling jitter. The tighter 0.17 ms mean allowance limits sustained
drift and catches rare long stalls. DP-3's nominal period is already about
16.680 ms. Report strict 16.67 ms results alongside this tolerance. The strict ≤16.67 ms alternative was offered; the owner selected the proposed
tolerances instead.

## Separate profiling and review

After clean timings, repeat the same route in separate CPU sampling and heap
tracing processes (e.g. perf and heaptrack). Mark capture boundaries, isolate
the measured window from startup, retain tool versions, commands, symbols,
sample losses, stack attribution, allocation/reallocation counts and requested
bytes per captured frame by site, and peak live bytes. Compare traced cadence
and counts with clean runs to describe overhead. Identify unresolved stacks
and coverage limits. Missing usable profiles block CE-021. Do not use traced
times for acceptance or assume clip allocations dominate.

A miss blocks G2 pending owner review of CE-021 evidence. Record affected runs,
costs and uncertainties, then either require remediation and a complete rerun
or record an explicit scoped exception with follow-up and residual risk.
An exception cannot establish the performance target. Missing measurements
leave FR-06 open regardless. CE-022 still requires independent gate review.
