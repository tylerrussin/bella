# Profiling capability preflight

## Initial restricted-environment check

2026-12-30, read-only investigation by specification agent
(gpt-6.3-astra / low) at integration revision `39ab78c`. No timings, native
launch, settings changes, or package installs. This is capability evidence,
not CE-021 completion.

`perf --version`: 7.0.14. Both `perf stat -e cycles -- true` and
`perf stat -e task-clock:u -- true` failed with restricted access.
`perf_event_paranoid=4`, effective capabilities zero, seccomp mode 2. CPU
sampling needs an authorized environment that permits profiling.

`heaptrack`, `heaptrack_print`, Valgrind, and Google perftools were absent.
`bpftrace` 0.25.0, `strace` 6.19, and GDB 17.1 were installed, but no usable
trace with allocation site counts, bytes, and peak live memory was established.
No substitute allocation result was claimed.

Visible target: Ubuntu 26.04.1, i7-1265U, Intel 8086:46a8/i915, Mesa 26.0.8,
AC power, connected/enabled DP-3 and eDP-1. `/dev/dri` was missing. Wayland/X11
sockets existed; Mutter `GetCurrentState` and `powerprofilesctl get` returned
permission errors. Current refresh, scale, balanced profile, actual
adapter/backend, and client placement remained unverified at this stage.

## Authorized host update

2026-12-30. The root-authorized host still denies
`perf stat -e task-clock:u -- true` with `perf_event_paranoid=4`. On the host,
`powerprofilesctl get` returned `balanced`.

Authorized native capture has since succeeded. The owner confirmed that the
scene appeared and Escape closed it; the process exited with status 0. Recorded
metadata identifies Wayland, Vulkan, Intel Iris Xe ADL GT2 (8086:46a8), Mesa
26.0.8-1ubuntu0.3, Dell P2723D at 2560×1440, 59950 mHz, scale 1, and 120 timing
rows. See the [CE-019 integrated native release smoke](ce-019-native-smoke.md)
and its committed [capture metadata](ce-019-native-smoke/metadata.txt). This
successful native smoke does not establish the comparable CE-020 route,
performance acceptance, or an allocation/CPU profile.

The sandbox still lacks GPU access; the authorized host GPU is available. Do
not treat GPU access as universally unavailable. Full native event coverage,
monitor connector/operator conditions, and the approved performance route remain
unverified.

Further read-only exploration confirmed that `bpftrace` is capability-denied.
Installed GDB snapshots, `strace`, and `gprof` do not provide the required
combination of CPU sampling and allocation profiling. Apt metadata lists
`heaptrack` version `1.5.0+dfsg1-6ubuntu1`, but its package payload and required
Boost filesystem/program-options 1.90 and `libheaptrack` packages are absent.
No network access, package download/install, or settings change was attempted.

These are profiling blockers, not measurements and not gate acceptance. An
approved run still needs CE-020's comparable route, a frozen verified build,
and authorized profiling capability. CPU and allocation profiling must isolate
capture from startup and retain symbols, boundaries, overhead, and coverage.
FR-06 and G1 remain open while required target evidence is missing.
