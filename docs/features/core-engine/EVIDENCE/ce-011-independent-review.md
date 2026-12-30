# Independent CE-011 review and follow-up

2026-12-30. Reviewer: specification agent, gpt-6.3-astra / low.
Initial detached source `8bc7f0d85bbff2e6361b593c25452f66a50bc9d6`, comparison
base `a49500ff14366eb9f5d9ca43adffbe1ffd86e4ff`.

## Finding and reproduction

Medium, high-confidence finding: inherited `start + t * (end - start)`
near-plane interpolation can cancel below the plane. At 128×128, near 0.1,
far 1000, identity view, triangle `(0,0,1200)`, `(0.05,-0.04921875,0)`,
`(-0.05,-0.04921875,0)` incorrectly writes pixel `(64,95)` at depth
`-0.00008192315`. The expected lower edge is about `95.4974`, so its pixel
center must stay clear. Actual writes: 1056; expected: 992.

A Z=50 case also reproduces. At Z=4194304, intersections collapse to zero
and visible geometry is lost. CE-011 acceptance was reopened and CE-012 paused.

An independent standalone Rust polygon reference used seed 3123, 125 depth
combinations, and 20,000 random cases in six orders each: 120,750 cases and
244,554 pieces. Initial moderate-range comparisons passed area, winding, and
affine UV criteria at 1e-5, but separate long-edge reproductions exposed the
defect. Toolchain: rustc 1.95.0. Command:

```text
rustc --edition 2024 -Awarnings -O compare.rs -o compare
./compare
```

Initial scratch: `/tmp/ce011review.bT1mNN`. `compare.rs` SHA256:
`51ea916e992bc5b70a3ccf1176a1689a27de8fd7f4a2dd8dbdfc87329c1d6db4`.
Full-pipeline `confirm.rs` SHA256:
`da70785c941b7575d800160a358d4739fa357d8d8d9fd9165d7d324517c99053`.
The committed numeric regressions preserve the actual failures.

## Re-review

Re-review at `6a8355b81ea5897d2b5c11eab199911825fdeedd` resolved the finding.
At Z=1200, the result writes 992 pixels and leaves `(64,95)` clear. At
Z=4194304, visible geometry returns with depth 0.4844241 at `(64,80)`. All
120,750 comparisons and 12 point/edge-only contacts passed. Maximum area error
was 6.17e-7 and attribute error 3.70e-7.

A nonblocking extreme-coordinate limit remains: 14 samples exactly on a
projected left diagonal are excluded, with no interior samples missing.
Scratch: `/tmp/ce011fix.HSXVOk`. The reviewer ran no native or full-suite check;
worker and integrated full verification are recorded separately.
