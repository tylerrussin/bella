# Profiling capability preflight

2026-12-30, read-only investigation by specification agent (gpt-6.3-astra/low)
at integration revision39ab78c. No timings, native launch, settings changes or
package installs. This is capability evidence, not CE-021 completion.

`perf --version`:7.0.14. Both `perf stat -e cycles -- true` and
`perf stat -e task-clock:u -- true` failed with restricted access.
`perf_event_paranoid=4`, effective capabilities zero, seccomp mode2.
CPU sampling needs an authorized environment that permits profiling.

heaptrack,heaptrack_print,Valgrind and Google perftools absent. bpftrace0.25.0,
strace6.19 and GDB17.1 installed, but no usable trace with allocation site counts,
bytes and peak live memory established. No substitute allocation result claimed.

Visible target:Ubuntu26.04.1,i7-1265U,Intel8086:46a8/i915,Mesa26.0.8,AC power,
connected/enabled DP-3 and eDP-1. `/dev/dri` missing. Wayland/X11 sockets exist;
Mutter GetCurrentState and powerprofilesctl get returned permission errors.
Current refresh,scale,balanced profile,actual adapter/backend and client placement
remain unverified. Approved clean runs still need CE-019/020, a frozen verified
build and authorized native access. Separate CPU and allocation profiling must
isolate capture from startup and retain symbols,boundaries,overhead and coverage.
FR-06 and G1 remain open when required target evidence is missing.
