# CE-008 projection evidence

2026-12-30. [Task](../TASKS/CE-008-shared-projection-config.md), FR-02 and FR-04.
Clean base `bcc4d34247da78a1ed928ce62966d965ff17ad08` includes CE-007.
Reviewed and verified uncommitted worker changes on that base with Git
`src` tree `3d2aa0c44836d26f6b4ed370847cb66397823bc7`.
Integration review pending. No readiness gate acceptance.

## Behavior

Under [Q4](../DECISIONS.md), App derives height/width from the configured
internal extent. DemoConfig supplies vertical degrees, near and far with
reference values 90, 0.1 and 1000. Projection owns the private matrix and
planes together. App rejects invalid configuration before loading resources.

All inputs must be finite, 0 < FOV < 180, aspect > 0 and 0 < near < far.
The original f32 operation order and 3.14159 constant are unchanged.
The constructed matrix must have finite coefficients and positive X/Y
scales. The near reciprocal must be finite for perspective interpolation.
The projected endpoint depths must be within 1e-5 of 0 and 1 respectively.
This catches arithmetic collapse even with finite coefficients. Clipping
still uses exact inclusive classification at the configured near plane.
Far affects the matrix only until CE-011 implements Q3.

## Verification

`unset CARGO_TARGET_DIR; bash scripts/verify.sh` passed scoped rustfmt, all
44 locked tests, Clippy, all-target check and debug build. Three CE-008
tests cover invalid inputs, overflow and underflow, App rejection, depths
at 2 and 32, viewport samples at 800×600 and 600×800 within 0.001 pixel,
and full mesh rendering at near 1, 1.5 and 2.5 with the same triangle.
Existing reference-pixel and depth checks passed. Existing unused code,
approximate PI and style warnings remain (Clippy 18 binary and 12 test
warnings including duplicates). No new warning identified.
No native run or visual, performance or lifecycle acceptance claimed.

Unchanged reference SHA-256 from `sha256sum`

- `assets/reference/scene.obj` — `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1`
- `assets/reference/orientation.png` — `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37`
