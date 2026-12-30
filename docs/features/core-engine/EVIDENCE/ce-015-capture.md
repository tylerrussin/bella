# CE-015 capture acknowledgement

[FR-03 task](../TASKS/CE-015-pointer-capture-lifecycle.md) after
[CE-002 Q4](../DECISIONS.md) and [CE-014](ce-014-focus.md).
Clean worker base `2a1a5bbf5c537587725e5c9aa8ebc2f7e9e9bd9d`.
Verified the source and Cargo edits committed as
`9b02e7de71d8fbfc0500cf86ce0743b86e93ef9a`. Integration review pending.

## Capture contract

The host handles requests synchronously, checking a nonzero window and
relative motion capability before requesting Locked then, on error, Confined.
App records the mode returned successfully by winit. Only then does the
host request a hidden pointer. Failed attempts clear input, leave navigation
inactive, request visibility and report the cause or both grab errors with
left-click retry and Escape instructions. No automatic retry occurs.
Focus loss clears input, resets timing and requests release and visibility.
A release error here reports failure and exits with code 1. Explicit close
and Escape perform best-effort cleanup and exit successfully.

## Linux relative motion

Inspected the locked winit 0.28.7 source under `src/platform_impl/linux/`:

- `wayland/window/mod.rs` checks pointer constraints and queues the grab.
  `wayland/seat/pointer/mod.rs` binds a separate optional relative-pointer
  protocol. Its `handlers.rs` emits MouseMotion from unaccelerated deltas.
- `x11/window.rs` rejects Locked and attempts XGrabPointer for Confined.
  `x11/event_processor.rs` independently emits MouseMotion from XI_RawMotion.

Winit exposes only a raw Wayland display handle for this check. The approved
Linux-only direct dependency on already locked wayland-client 0.29.5 with
dlopen enables a safe second connection and registry roundtrip. Cargo.lock
only adds the Bella dependency edge. No versions changed. The host checks
the actual winit backend and, on Wayland, requires the advertised
`zwp_relative_pointer_manager_v1` interface. Probe errors, absence or an
inherited WAYLAND_SOCKET that cannot safely be queried this way leave the
pointer visible and navigation inactive. The query is synchronous on each
capture attempt. The second connection may have different permissions.

Neither advertised capability nor a successful winit call demonstrates
actual unbounded motion or compositor enforcement. No native run here.
CE-022 must check the selected backend, real capture/fallback, visibility,
release and continuous edge traversal on target. No gate passes here.

## Verification

A preliminary build caught the boolean caller during the mode API migration.
After updating callers, `unset CARGO_TARGET_DIR` and `bash scripts/verify.sh`
passed scoped formatting, 55 locked tests, Clippy, compiler checks and the
debug build. Six new cases cover fallback and recapture, both grab errors,
protocol availability, failed probes, release failure and stale requests.
Clippy reported 15 binary / 9 test warnings and compilation reported 8 binary /
2 test warnings. None pointed to changed files. `git diff --check` passed.

Reference SHA-256 values checked via `sha256sum`:

- `assets/reference/scene.obj` — `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1`
- `assets/reference/orientation.png` — `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37`
