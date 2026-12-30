# CE-017 display failures and exit

[FR-03 task](../TASKS/CE-017-display-errors-and-exit.md) following
[CE-006](ce-006-startup.md), [CE-015](ce-015-capture.md) and
[CE-016](ce-016-presentation.md). Applies [Q4](../DECISIONS.md).
Clean worker base `b8e4cfec4edaced7bf0355b546705adb7f76dd88`.
Verified clean source `eef91db0cbb3732f696336c0a86ac2c6b09ce583`.
Integration review pending.

## Behavior

The host counts returned presentation failures. Locked pixels 0.13.0
`render_with` already reconfigures and retries acquisition once internally.
Timeout drops the frame. Lost and Outdated query the latest physical size
and call public surface resize once if drawable. A zero size or reported
minimization pauses instead. The first two consecutive recoverable errors
schedule a retry at least 16 ms after failure. WaitUntil still processes
events while gating redraw requests and queued frames. Suspended windows
wait without drawing or clearing the count. Success clears the streak.
The host reports dropped frames at most once per second.

The third consecutive failed redraw, failed reconfiguration, OutOfMemory
or other unexpected returned error exits with status 1. Diagnostics identify
the operation, window backend, internal and available physical dimensions,
cause chain and corrective action. Window creation has no physical client
size yet. Once a window exists the host deactivates navigation and requests
release and pointer visibility on fatal display errors. Escape or close still
exits successfully with best-effort cleanup during recovery or suspension.

The locked winit 0.28.7 Linux constructor has no fallible public counterpart.
The wgpu 0.16.3 backend can panic inside Surface::configure, including on the
pixels acquisition retry. At native call boundaries, known startup and
configuration panic prefixes become contextual fatal failures. Unrelated
panics propagate. The default panic hook may still emit low-level details.
This handling depends on the locked messages and unwinding. Aborts, other
backend panics and general device recreation are outside its scope.

## Checks

After unsetting `CARGO_TARGET_DIR`, `bash scripts/verify.sh` passed scoped
formatting, all 75 locked tests, Clippy, compiler checks and debug build.
Clippy reported 12 binary and 7 test warnings. Compilation reported 7 binary
and 2 test warnings. No warnings pointed to changed files. `git diff --check`
passed. Seven new headless cases use injected failures, synthetic timestamps
and fake cursor effects to exercise timing, counts, suspension, recovery,
terminal diagnostics, cleanup and exit actions. No native run or real GPU
failure was attempted. Actual exits remain CE-022 checks. No gate passes here.

Reference SHA-256 values checked via `sha256sum`:

- `assets/reference/scene.obj` — `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1`
- `assets/reference/orientation.png` — `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37`

## Independent review follow-up

Review found that fatal device failures during surface acquisition and
presentation could bypass cleanup. Inspection of wgpu 0.16.3
`src/backend/direct.rs` and wgpu-core 0.16.1 `src/present.rs` confirmed
these paths. The locked pixels builder also calls wgpu's environment
adapter selection, which panics when WGPU_ADAPTER_NAME matches no adapter.

Source `eca6f0cea544f1466159937cb4f226ad38c96e28` handles the
Surface::get_current_texture_view and Surface::present panic prefixes only
when the final cause is exactly `Not enough memory left` or
`Parent device is lost`. The exact missing-adapter override message is handled only during
pixels creation. Other acquire/present validation panics propagate. The
default hook and unwinding limitations above still apply.

With `CARGO_TARGET_DIR` unset, `bash scripts/verify.sh` passed again with 77
tests, unchanged warning counts and no new dependency. The two additional
headless tests inject panic messages, verify fatal cleanup and distinguish
unrelated errors. No native display or actual device failure was exercised.
