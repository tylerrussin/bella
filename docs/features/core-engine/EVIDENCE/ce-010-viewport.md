# CE-010 viewport coverage evidence

2026-12-30. [Task](../TASKS/CE-010-viewport-edge-coverage.md), FR-02.
Clean base `17f88a2af5f2f363e75b64169456d6ceb6006f8c` includes CE-007/008
and CE-009. Reviewed and verified worker changes before committing, Git
`src` tree `d9f85358f86481c62133df492285e30d99509b40`. Integration review
pending. No gate acceptance.

## Regression and correction

The [Q4](../DECISIONS.md) internal extent defines the geometric clip
rectangle [0,width] × [0,height]. Only the right and bottom planes changed.
Raster indices still stop at width−1 and height−1. Centers remain at
(x+0.5,y+0.5). Inclusive edge weights, smaller-depth wins, equal-depth
first write, point sampling and lighting are unchanged.

- With the three tests added to the original renderer, ran
  `cargo test --locked --all-targets ce010` after unsetting CARGO_TARGET_DIR.
  Exit 101, two failed and one passed. The covering triangle reached 24/35
  samples on a 7×5 target. Column 6 and row 4 stayed clear. The isolated
  right crossing also missed (7,4) at 8×8. The degenerate test passed.
- After the correction, full mesh rendering from local z=0 through +2 Z
  world translation, projection, clipping and rasterization covered every
  sample at 7×5, 1×1, 1×4, 3×1 and 2×2. Each isolated crossing covered
  the expected edge sample at 8×8. A collinear triangle left 2×3 clear.
  All cases checked both guards on each buffer, exact RGBA and projected
  depth 2/3 within 1e-5 or untouched opaque black and infinite depth.

Reference SHA-256 from `sha256sum` on the unchanged inputs

- `assets/reference/scene.obj` — `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1`
- `assets/reference/orientation.png` — `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37`

## Verification and limits

`unset CARGO_TARGET_DIR; bash scripts/verify.sh` passed scoped rustfmt, 55
tests, locked Clippy, all-target check and debug build. Existing unused
helpers and variables, approximate PI and style warnings remain (Clippy
14 binary and 9 test warnings including duplicates). No new warnings
identified. Native appearance and performance were not checked.
