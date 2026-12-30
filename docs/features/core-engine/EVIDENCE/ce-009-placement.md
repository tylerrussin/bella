# CE-009 explicit placement evidence

2026-12-30. [Task](../TASKS/CE-009-explicit-placement-and-math.md), FR-04.
Clean base `2a1a5bbf5c537587725e5c9aa8ebc2f7e9e9bd9d` includes CE-007/008.
Reviewed and verified uncommitted worker changes with Git `src` tree
`c3cbc76cf041e3728346c57da9fde6d1323eea3d`. Integration review pending.
No gate acceptance.

## Placement and conventions

App clears frame and depth once. Every `render_mesh` call uses its supplied
world matrix and shares prior draws on that target. The [Q2](../DECISIONS.md)
reference bundle remains at identity. The legacy local mesh placement is
available through `DemoConfig::legacy_world(theta)`. For a row vector p,
the result is p × Rx(theta) × Rz(theta/2) × T(0,0,16). Rotations and camera
angles use radians. Vertical projection FOV uses degrees.

At zero pose +X is right, +Y up and +Z forward. A positive quarter turn
around X maps +Y to +Z, and one around Z maps +X to +Y. Translation
affects points (w=1) and leaves directions (w=0) unchanged. Arithmetic
retains the left/input w. The quick camera inverse requires an orthonormal
basis and translation, excluding scale and shear.

Three CE-009 tests check these axes, composition and homogeneous semantics,
compare a nonzero explicit demo rotation to independently computed vertex
positions (exact RGBA and depth within 1e-5), and draw two meshes in both
orders with a single clear. At identity the expected center depth of 24/31
for view z=4 and planes 1 and 32 detects an extra offset. Existing inverse,
reference color, depth and repeat-frame regressions remain active.

Unchanged reference SHA-256 from `sha256sum`

- `assets/reference/scene.obj` — `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1`
- `assets/reference/orientation.png` — `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37`

## Checks and limits

`unset CARGO_TARGET_DIR; bash scripts/verify.sh` passed scoped rustfmt,
52 tests, locked Clippy, all-target check and debug build. Clippy reported
14 binary and 9 test warnings including duplicates. Optional `legacy_world`
is unused in the reference binary, replacing the former unused wrapper
warning. Existing unused math helpers, lighting variables, approximate PI
and style warnings remain. No native graphical session was available for
visual comparison. No native or performance result is claimed.
