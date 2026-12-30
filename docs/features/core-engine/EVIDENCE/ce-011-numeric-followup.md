# CE-011 numerical follow-up

2026-12-30. [Task](../TASKS/CE-011-far-plane-policy.md), FR-02 and
[Q3](../DECISIONS.md). Clean base `38f11d2e5c7d4ec571f0654a9776f7e66cf3061b`.
Verified worker changes before commit, Git `src` tree
`18465662389a6effa20bb3695736fe9a62d67901`. Independent re-review pending.

## Reproduction

With CARGO_TARGET_DIR unset, `cargo test --locked --all-targets ce011_numeric`
failed all three new regressions on the original renderer (exit 101). The
fixtures reproduce the independent review inputs with a 128×128 target,
identity placement, zero camera, 90° vertical FOV and planes 0.1 and 1000.
The vertices are (0,0,Z), (0.05,Y,0) and (−0.05,Y,0).

- At Z=1200, Y=−0.04921875, the lower edge lies at screen y≈95.4974.
  Pixel (64,95) should stay clear because its center lies at y=95.5.
  The original path wrote depth −8.192315e−5.
- At Z=4194304, Y=−0.05, the generated near depth became zero. This
  produced invalid projection w and discarded visible geometry at (64,80).

## Correction

Computing start + t × (end − start) in f32 loses the small residual on
long edges when t approaches one. The view-plane path assigns the configured
z exactly and weights x, y, u, v and UV.w by opposite endpoint distances in
f64, rounding back to f32 for storage. This preserves small UV contributions
even when t would round to one. Classification, winding, projection,
screen-space interpolation and depth comparison keep their existing rules.

The same command passed all three tests after the correction. At Z=1200
and 50, (64,94) is covered and (64,95) stays clear. At Z=4194304 the
interior sample has valid depth. Generated depths match the planes exactly.
The apex-only U weight must match z/Z within two f32 epsilons relative,
allowing rounding across both clips. V uses 1e-5 absolute and UV.w stays 1.

## Verification and limits

`unset CARGO_TARGET_DIR; bash scripts/verify.sh` passed scoped rustfmt,
71 tests, locked Clippy, all-target check and debug build. Existing unused
variables/helpers, approximate PI and style warnings remain (Clippy 11
binary and 6 test warnings including duplicates). No new warning identified.
No native or performance run. These checks cover the reproduced crossings
and do not promise arbitrary unbounded inputs or gate acceptance.

The reference SHA-256 values from `sha256sum` match the
[initial CE-011 evidence](ce-011-view-clipping.md).
