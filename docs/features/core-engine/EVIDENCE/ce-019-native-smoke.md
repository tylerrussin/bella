# CE-019 integrated native release smoke

2026-12-30. Integrated source `8dffea9965821853c812578f6cf8ac9effa455fc`,
clean checkout. `bash scripts/verify.sh` passed98 tests, scoped rustfmt including
the new inline-test probe module, Clippy, all-target checks and debug build.
Controlled `cargo build --release --locked` passed; no CARGO_PROFILE_*, RUSTFLAGS,
CARGO_ENCODED_RUSTFLAGS or CARGO_TARGET_DIR overrides were present.

Native command from repository root, with authorized host GPU/display access:
`BELLA_TIMING_CAPTURE=<new-directory> BELLA_TIMING_SMOKE=1 target/release/bella`.
An initial9-second run stayed waiting for manual activation and produced no
samples; it is not a successful capture. The subsequent90-second-bounded run
was activated by the owner and exited normally with status0 after Escape.
The owner selected “Completed: scene appeared and Escape closed it”. No monitor
choice was supplied by the owner; program metadata identifies Dell P2723D.

Actual completed smoke:1-second warmup,2-second measurement,120 rows,
2,001,772,828 ns summed intervals. All raw rows, metadata, summary and log are
in [ce-019-native-smoke/](ce-019-native-smoke/attempt.txt). This is a live smoke,
not the approved comparable CE-020 route or three-run performance acceptance.
No allocation/CPU profile or G1 gate approval is implied.

Actual native observations: Wayland, Vulkan, Intel Iris Xe ADL GT2 (8086:46a8),
Mesa26.0.8-1ubuntu0.3, internal/physical800×600, Locked capture, Dell P2723D
2560×1440,59950 mHz,scale1, requested AutoVsync/effective mode unknown.
Release opt level3,debugfalse,empty encoded flags. Loaded executable SHA256
`525148224d3382175b99828527f9e33d5647fc6338d495710a650d8e15b18675`;
compile-input SHA256
`a7b08b50f793d2850cba90adc1dd5ba166c2529b67b57927fcb7d1b270513b1f`.
Reference hashes match CE-003. The process log contains only successful capture
output; the old registry queue warning is absent.

The isolated private registry mode additionally returned dedicated support
status40 with zero stdout/stderr against the live compositor. Independent
review resolved executable pinning, and focused tests cover unlink and timeout
cleanup. Full focus/key-hold/recapture/edge traversal,resize/downscale/DPI/minimize
and native close remain CE-022 checks. Wayland minimize/grab observability and
extreme-coordinate exact-diagonal limitations remain recorded.
