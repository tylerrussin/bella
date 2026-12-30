# CE-015 Wayland registry probe cleanup

2026-12-30. Clean worker base `55420f0626286c4f5bb95adf14cf2ef2222ccf30`.
Verified source commit `2fc3f19fe68e49db19a7da5d1f64800c274ebee2` on
`agent/CE-015-cleanup`. This follows the [CE-015 capture evidence](ce-015-capture.md).

## Failure and change

The integrator's bounded host startup at `d2dcab7` emitted
`destroyed while proxies still attached: wl_registry#2 still attached`.
Inspection of locked wayland-client 0.29.5 showed that `GlobalManager`
puts a registry proxy on the custom event queue, with no public destructor
for the proxy. Rust handle drops clean up wrappers. The owning display
disconnects the socket afterward, while the Rust registry callback data
allocated by the binding lacks a destructor event or request to free it.
Reordering the local Rust drops cannot clean up the registry.

The Wayland capture check now launches the current Bella executable with the
sole private argument `--bella-internal-wayland-relative-pointer-probe`. The
argument is handled before normal startup, including asset, window and timing
initialization. The helper uses the same locked Wayland query and exits while
its registry and queue are live. Process termination releases the connection
and child memory. Bella's window process creates no probe registry.

The parent uses fixed exit statuses and discards all three child standard
streams. Only the dedicated support status, 40, permits the existing grab
attempt. Other statuses carry distinct parent-side messages for unsupported
capability, connection or registry failure, inherited socket, missing runtime
directory, missing library or unexpected child termination. An ordinary zero
exit cannot authorize capture. The selected backend check and inherited-socket
guard still precede the probe. The child environment omits `WAYLAND_SOCKET`
and direct probe invocation rejects it when present.

The parent polls up to 500 ms after spawn for the result. On timeout or
wait failure it requests termination and polls for reaping for up to 100 ms.
If the child still has no reaped exit, a background waiter can finish the
cleanup while the window event thread returns. Scheduling and executable
launch can add latency. The existing visible-pointer and left-click retry
behavior handles all probe errors. The capability result describes what the
separate Wayland client was advertised.

## Checks

`env -u CARGO_TARGET_DIR bash scripts/verify.sh` passed in the isolated worker
target on Ubuntu 26.04.1 LTS, x86_64, with Rust and Cargo 1.95.0. It ran scoped
formatting, 89 locked all-target tests, Clippy, the all-target compiler check and
the locked debug build. Clippy reported 11 binary warnings and 6 test warnings.
Compilation reported 7 binary warnings and 2 test warnings. These counts match
the verified starting source. `git diff --check` also passed.

The headless tests cover supported and unsupported protocol identification,
versions below one, recognized status diagnostics, unknown exit and signal
handling, and a zero-deadline timeout against a fixture child blocked on input.
The timeout test observes the input socket closing as the child terminates.
The first version of that test's receive deadline hit a sandbox socket option
denial. The final test uses a channel deadline and passed.

The debug executable SHA-256 was
`6d0256709da2862f0e83243f54faffe88cb4a8b8a8a603f93614d2f02c2956dc`.
A separate Python subprocess harness invoked that absolute debug path from an
asset-free temporary directory with a three-second timeout per launch. It
removed `DISPLAY` and used `WINIT_UNIX_BACKEND=forced-invalid`. The private
probe cases had empty stdout and stderr.

| Launch | Exit status | Observed result |
| --- | --- | --- |
| Private flag, fresh runtime directory and missing Wayland socket | 42 | Connection failure |
| Private flag, `XDG_RUNTIME_DIR` removed | 45 | Runtime directory required |
| Private flag, `WAYLAND_SOCKET=not-an-fd` | 44 | Inherited socket refused |
| Private flag plus an extra argument | 1 | Ordinary startup reported the missing OBJ |

Binding a local Unix listener for a simulated compositor returned
`Operation not permitted` in this sandbox. The successful live registry path
and warning disappearance therefore remain for a serial host smoke check. No
window was opened in this worker. Actual capture, pointer visibility, edge-free
motion, native exit behavior and gate acceptance remain CE-022 and G1 work.

## Executable pinning after independent review

The independent reviewer reproduced a recapture failure after the executing
file's original pathname had been unlinked. The initial probe launch resolved
that pathname via `std::env::current_exe()`. During an update the name can
disappear or refer to a different image. Source
`a5819ab05f52e527f0004ee3962d3c46b6855c90` passes Linux's
`/proc/self/exe` link directly to the probe command, so the kernel executes
the image already running even after an unlink. An inaccessible proc link
produces the existing launch-failure diagnostic and inactive capture.

The regression starts a second process through a temporary hard link to the
test executable. That process unlinks its own launch name before re-executing
through the same command builder used in production. The nested process must
return the reserved support status. Temporarily restoring the
`current_exe()` command made the regression fail. Restoring the live link
made it pass.

With `CARGO_TARGET_DIR` unset, the full verifier passed 90 tests and the
required checks. Warning counts matched the first verification. Explicit
`rustfmt --edition 2024 --check src/relative_motion.rs src/tests.rs` and
`git diff --check` passed. The pinned build's debug executable SHA-256 was
`8cd76595e9e2db370c13957299e30613a98a3ccfa63a9a8bdf331d8d6f20030e`.
The regression exercised process execution without a compositor or window.
A successful live registry query and the absence of the original warning
still require host observation.
