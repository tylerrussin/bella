# Isolated native startup failure review

2026-12-30. Verified clean integrated source
`f8a199d9c66332532f2a5c0d4b47870c6aa6cd9e` on
`agent/native-negative-checks`. The worktree was clean at checkout and after
building and running the checks, before writing this report. This supplements
[CE-006 asset startup](ce-006-startup.md),
[CE-017 display diagnostics](ce-017-display.md), and the
[integration evidence](orchestration-integrations.md).

## Environment and identities

Ubuntu 26.04.1 LTS, Linux 7.0.0-48-generic, x86_64.
Rust 1.95.0 (`59807616e`) and Cargo 1.95.0 (`f2d3ce0bd`).
The local debug executable came from the locked build in the verification
script. Native backend selection was exercised through locked winit 0.28.7.

| File | SHA-256 |
| --- | --- |
| `target/debug/bella` | `3ff1b9baa00b9fc981d009bdc53f212fa29b22af0774b13e249d08a94ef6c484` |
| `assets/reference/scene.obj` | `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1` |
| `assets/reference/orientation.png` | `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37` |

Each case started in an isolated temporary working directory with verified copies
of the reference bundle. The harness invoked the absolute `target/debug/bella`
path with Python `subprocess.run`, a five-second timeout and separate stdout
and stderr capture capped at 8 KiB each. The child environment omitted
`DISPLAY`, `WAYLAND_SOCKET` and `WAYLAND_DISPLAY` and set
`XDG_RUNTIME_DIR` to a fresh private directory, `LC_ALL=C` and
`RUST_BACKTRACE=0`. All launches used
`WINIT_UNIX_BACKEND=bella-negative-check-invalid` except the last, which used
`WINIT_UNIX_BACKEND=wayland` and
`WAYLAND_DISPLAY=bella-negative-no-compositor`. The selected socket was absent
from the private runtime directory. The source asset hashes matched before and
after all launches.

## Process results

Each process exited with status 1 before the timeout and wrote zero bytes to
stdout. All four resource failures printed a `Startup failed` diagnostic on
stderr with the affected path, underlying cause and resource-specific remedy,
followed by instructions to restore the reference assets and run from the
repository root. None emitted a panic hook or event-loop diagnostic.

| Working-directory input | Observed stderr cause and remedy | Stderr |
| --- | --- | --- |
| Missing OBJ, valid PNG | `OBJ ./assets/reference/scene.obj: open: No such file or directory (os error 2)`. Check the OBJ path and read access and use the supported triangular v/vt import format. | 318 B |
| Invalid OBJ, valid PNG | Appended the bytes `\nf 0/1 1/1 2/1\n` to the verified OBJ. `OBJ ./assets/reference/scene.obj:64: position index '0' must be positive and in range 1..=32`. Check the OBJ path and read access and use the supported triangular v/vt import format. | 332 B |
| Valid OBJ, missing PNG | `texture ./assets/reference/orientation.png: open: No such file or directory (os error 2)`. Check the path and read access. | 284 B |
| Valid OBJ, corrupt PNG | Replaced the PNG with its eight-byte signature (`89504e470d0a1a0a`). `texture ./assets/reference/orientation.png: decode: unexpected end of file`. Re-export a valid image within the documented texture limits. | 300 B |
| Restored PNG, invalid selector | `Unknown environment variable value for WINIT_UNIX_BACKEND`, with `x11` and `wayland` named as valid values. | 571 B |
| Restored PNG, unavailable Wayland | `Failed to initialize Wayland backend: NoCompositorListening`. | 519 B |

For the last two launches, the original PNG was copied back into the corrupt
case's directory and both resource hashes were rechecked. Both launches passed
resource initialization and reached event-loop creation. In each case the
default panic hook printed winit's low-level panic text. Bella then printed
the contextual diagnostic and explicitly exited 1. The diagnostic identified
the operation as `Window event loop creation`, backend as `winit`, physical
extent as `unavailable`, and internal extent as `800x600`. It preserved the
underlying cause and advised checking the display session, graphics driver and
backend settings before relaunch. No visible window was opened.

## Verification and limits

`env -u CARGO_TARGET_DIR bash scripts/verify.sh` passed test-file formatting,
all 86 locked all-target tests, Clippy, all-target compiler checks and the debug
build. Clippy reported 11 binary and 6 test warnings. Compilation reported
7 binary and 2 test warnings. The warning-level lint policy remains in effect.

This review covers resource failure ordering and startup diagnostics before a
native window exists. Positive window startup, visual output, actual GPU or
surface loss, capture and cleanup on a live window, and Escape and close
interaction remain outside these observations. CE-022 and G1 remain open.
