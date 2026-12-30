# CE-020 reference-v1 replay

CE-020 implements the camera route in the
[owner-approved release protocol](performance-protocol.md) for FR-06 under Q1–Q5.
The implementation and headless checks are recorded here. Independent review
and a native release replay remain pending.

## Run from the repository root

Build on the protocol target in a clean checkout with standard release
settings. The reference asset checks and build commands are:

```bash
unset CARGO_TARGET_DIR
(cd assets/reference && sha256sum --check SHA256SUMS)
bash scripts/verify.sh
cargo build --release --locked
run_root=$(mktemp -d)
```

Run the documented 10-second warmup and 60-second measurement with:

```bash
env -u BELLA_TIMING_SMOKE BELLA_TIMING_CAPTURE="$run_root/reference-v1-1" \
  BELLA_TIMING_REPLAY=reference-v1 target/release/bella
```

The protocol calls for three fresh processes with distinct output paths
(`reference-v1-1`, `reference-v1-2` and `reference-v1-3`) and identical
target settings. Use a focused 800×600 physical client on DP-3, verify
visibility and the environment in the protocol, and review each terminal
attempt status. Each complete run retains raw rows, summaries, metadata and
the attempt log. CE-021 owns the evidence review and acceptance calculations.

For a native plumbing smoke, use a new path and explicitly request the
1-second warmup and 2-second measurement:

```bash
BELLA_TIMING_CAPTURE="$run_root/replay-smoke" BELLA_TIMING_REPLAY=reference-v1 \
  BELLA_TIMING_SMOKE=1 target/release/bella
```

The smoke is identified as `smoke-replay`. The full-duration replay is
identified as `protocol-replay`. `BELLA_TIMING_REPLAY` takes only
`reference-v1` and requires a new output directory selected by
`BELLA_TIMING_CAPTURE`. With the replay variable unset, the previous demo
and live timing invocations retain their controls and behavior.

## Workload and lifecycle

The typed [route artifact](../../../../src/replay.rs) contains the five approved
keys. It interpolates X, Z, yaw and pitch linearly in absolute elapsed time
modulo 20 seconds. Eye Y stays at 1.7. Warmup starts on the first focused,
drawable, captured redraw. The replay resets its origin to the same monotonic
redraw timestamp that creates measurement row zero. The last interval closes
at the first start at or after the capture duration, with its full overshoot.
There is no extra recorded route step at that closing redraw.

The reference OBJ and PNG are read once into bounded byte snapshots. The
release path checks their byte lengths and SHA-256 hashes against the agreed
bundle, then parses and decodes those verified snapshots. Later changes to
the on-disk paths cannot change the loaded workload. The replay uses the
ordinary reference scene configuration and renderer. Metadata records
`route=reference-v1`, route artifact, keys, period, eye Y and interpolation,
projection and world placement, verified asset identities, decoded
metrics, build/source provenance and the actual display observation.
The compile-input fingerprint covers the typed route artifact.

Keyboard movement and raw mouse look are suppressed during replay. The usual
click-to-capture, Escape, window close, focus and display lifecycle paths
remain active. The route calculation and absolute pose application are charged
as one update in the row they belong to. The host omits its live update in
replay mode, so an update is counted once per measured redraw. Warmup pose
application does not enter reported timings. On completion the process saves
the files, releases capture, shows the cursor and exits with status 0 when
output and release succeed. Output or release failure at completion exits
with status 1.

Replay startup failures prevent the window from starting. Runtime interruption
uses the CE-019 abort and display policy. An interrupted attempt writes its
reason and discards incomplete rows, with the demo still available for normal
Escape or window close unless the underlying host error already requires exit.
The cursor and display may change in ways the locked native APIs do not
report. The [CE-019 timing evidence](ce-019-frame-timing.md) describes those
observation limits.

## Verified source and checks

- Worker base was `7b8f46a60246c93582830ff251c32ab31a8ed907`.
  The verified source commit is `3e5d9daf0f64eee0a9fee20db6f25415490405e7`.
- `bash scripts/verify.sh` with `CARGO_TARGET_DIR` unset passed the scoped
  formatting check, 103 headless tests, Clippy, all-target check and locked
  debug build. The replay tests cover all key poses, intermediate poses,
  wrap, invalid options, equal-length asset substitutions, use of verified
  bytes after paths are removed, live and replay input, phase reset,
  per-row update attribution and the closing interval.
- `cargo build --release --locked` passed with the existing unused/dead
  code warnings. Clippy retained the existing approximate projection
  constant, unnecessary binding, module naming and indexed loop warnings.
- The built executable SHA-256 was
  `b47f5d394d14d08bd0e084330ad12137c3e196db37219b0cad6981266a0fccd1`.
  The embedded compile-input SHA-256 was
  `81178c359e65d41d4a66b5189053fc9bf8a3cfbef649ef7ea24b9da2f1488ba8`,
  which matched a separate sorted source-manifest recomputation.
  The Cargo.lock SHA-256 was
  `776d6e223846dc4b8b2a8a177c713b13cf356f2d24c378ad018054642bb7a485`.
- The shell checksum check independently verified
  `scene.obj` (`50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1`)
  and `orientation.png` (`d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37`).
- Four release launches exercised startup failures with no display variables
  and a disposable asset directory. Missing output selection, an unknown
  route and an invalid smoke selector all exited with status 1 before
  creating an output directory. An equal-length mutation of the PNG
  exited with status 1 and wrote an aborted attempt with a SHA-256 mismatch,
  route metadata and no frame rows.
- No native window was opened by this worker. Replay movement, output and
  cursor cleanup in the native session require the pending release replay.
