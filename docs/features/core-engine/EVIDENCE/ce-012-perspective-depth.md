# CE-012 perspective and opaque depth evidence

2026-12-30. [FR-02 task](../TASKS/CE-012-perspective-depth-regressions.md).
The original test commit `3b1935ff409025d4943c2c3160d21187b1de57a7`
used base `b8e4cfec4edaced7bf0355b546705adb7f76dd88`. The integrator
reported no blocking findings in independent review of the frozen six tests.
After the [CE-011 correction](ce-011-numeric-followup.md) and CE-017,
the integrator rebased the tests onto `0414b1d5aa60607d5dd6a420ef4394ac93a7acc7`,
including CE-009 through CE-011. Final verification used clean source
`5708128b15193af5713a837292ed0b4f5c8c27b9`, Git `src` tree
`6075c5bdd26c900e89f9fc6455dacbc75685da6f`. The extracted ce012 module
matched across commits (SHA-256
`934c6e07961d62e01643fbe5e17ee02074c5543358ef44c5730ca2d135936d55`).

## Independent expectations

The 16×16 tests use 90° FOV and planes 2 and 16 under [Q3](../DECISIONS.md).
A 9×9 texture encodes column and row with zero source alpha. The expected
output is opaque. The original triangle projects approximately to (2,14),
(8,2), (cx,14) with cx=14 or 22 and view depths (az,4,8), az=3 or 1.
At each selected center (x,y), solve b=(14−y)/12, c=(x−2−6b)/(cx−2),
a=1−b−c, and r=a/az+b/4+c/8. Expected UVs are (c/8,b/4)/r. Truncate
eight times each coordinate to obtain the exact texel. Depth is
8/7 × (1−2r), within 1e−5 absolute for f32 and the legacy PI approximation.
Samples avoid texel boundaries. Rotating the mesh and corresponding sample
centers exercises each screen plane alone and after near clipping.

Guarded color and depth slices cover both draw orders, nearer and equal
depths, clearing a rendered scene, empty and degenerate meshes, invalid
reciprocal w and finite attributes that overflow during UV recovery.

## Mutation and restored-source verification

Ran `cargo test --locked --all-targets ce012` with CARGO_TARGET_DIR unset.
All six passed on the rebased source. Each temporary change below compiled
and failed assertions (exit 101). Each file was restored before the next run.

| Temporary change | Failed cases | Example observed → expected texel |
| --- | --- | --- |
| Skip both UV divisions by interpolated reciprocal w | All four perspective tests and invalid recovery, 5 total | (0,1) → (1,4) |
| Copy start UV instead of f64 view-plane interpolation | Near and near+screen, 2 total | (0,7) → (0,3) |
| Copy start UV instead of screen interpolation | Screen and near+screen, 2 total | (0,8) → (3,4) |
| Copy start reciprocal w at screen intersections | Screen and near+screen, 2 total | (1,2) → (2,3) |

`git diff --exit-code -- src/renderer` confirmed restoration. With the
isolated target, `bash scripts/verify.sh` passed scoped rustfmt, 86 tests,
locked Clippy, all-target check and debug build. Existing unused variables,
unused helpers, approximate PI and style warnings remain (Clippy 11 binary
and 6 test warnings including duplicates). No new warnings identified.
A subsequent `git diff --exit-code HEAD -- src` also passed.

The [independent CE-011 review](ce-011-independent-review.md) records a
remaining extreme-coordinate limit of 14 missed samples exactly on a
projected diagonal, with no interior misses in that case. These tests
do not establish exact coverage for every floating-point boundary. No
native visual, performance or gate result is claimed.

Reference SHA-256 values from `sha256sum`

- `assets/reference/scene.obj` — `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1`
- `assets/reference/orientation.png` — `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37`
