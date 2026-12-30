# CE-016 physical presentation and suspension

[FR-03 task](../TASKS/CE-016-surface-resize-and-suspension.md) applying
[Q4](../DECISIONS.md) after [CE-007](ce-007-render-buffers.md),
[CE-013](ce-013-navigation.md) and [CE-015](ce-015-capture.md).
Clean worker base `a49500ff14366eb9f5d9ca43adffbe1ffd86e4ff`.
Verified clean source `ce471f0c3467c1813b406bcb304b1b4529333248`.
Integration review pending.

## Host behavior

The initial logical window request still uses the configured internal extent.
The host queries the actual physical client size at initialization and resume.
Resized and ScaleFactorChanged already supply physical dimensions. Duplicate
sizes are ignored. Zero dimensions, reported minimization and Suspended pause
the loop in Wait, skipping updates, redraw requests and queued presentation.
Pausing clears navigation input and requests release and pointer visibility.
A drawable restore creates or resizes the physical surface, resets the clock
and requests redraw. Navigation requires a new focused left press and
successful capture after suspension.

The CPU framebuffer, depth and projection retain the internal dimensions.
The locked pixels 0.13 default renderer floors scale and clamps to at least
one. Instead, `Presentation::present` uses `Pixels::render_with` to sample
the uploaded frame through a nearest sampler. A single triangle covers the
fitted viewport, mapping top left to UV (0,0). The pass clears the full target
black. The smaller physical/internal ratio determines both dimensions.
Sizes round to the nearest pixel with a minimum of one. Odd residual pixels
go in the right or bottom bar. No dependency changes were needed.

## Checks and limits

With `CARGO_TARGET_DIR` unset, `bash scripts/verify.sh` passed test formatting,
65 locked tests, Clippy, all-target checks and the debug build. Clippy reported
14 binary and 9 test warnings. Compilation reported 7 binary and 2 test warnings.
Existing unused code and lint warnings remain. `git diff --check` passed.
The four CE-016 cases cover fit and bars, fractional scaling and tiny sizes,
physical DPI dimensions and rapid resizing with unchanged CPU output,
zero startup, explicit suspension, reported minimization and fresh recapture.
A temporary rustc check linked the existing Naga 0.12.3 build and parsed
`src/present.wgsl` via `front::wgsl::parse_str`, then validated with all
validation flags and empty optional capabilities. Both passed.

Reference SHA-256 values checked via `sha256sum`:

- `assets/reference/scene.obj` — `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1`
- `assets/reference/orientation.png` — `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37`

Locked winit 0.28.7 returns None from Wayland `is_minimized`. Its X11 backend
queries the hidden window state. A session that supplies no minimize, suspend
or zero-size signal cannot be detected as minimized. Native scaling, actual
GPU rasterization, DPI and minimize/restore checks remain CE-022 work. No
native launch or gate acceptance is claimed. CE-017 owns display diagnostics
and bounded recovery. Returned surface errors currently cause an exit.
