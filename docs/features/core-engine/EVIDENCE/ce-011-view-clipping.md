# CE-011 view clipping evidence

2026-12-30. [Task](../TASKS/CE-011-far-plane-policy.md), FR-02.
Reviewed clean base `a49500ff14366eb9f5d9ca43adffbe1ffd86e4ff` includes CE-002
and CE-008. Verified uncommitted worker changes on that base, Git `src`
tree `ea024769ea8ed0146ea0855d6a1345e310896011`. Integration review pending.
No readiness gate acceptance.

## Decision and behavior

[Q3](../DECISIONS.md) selects inclusive near ≤ view z ≤ far.
The renderer clips to the configured near plane (+Z), then each surviving
piece to far (−Z), before projection. Each plane emits at most two pieces
per input, yielding up to four. Signed distance ≥0 is inside without an
epsilon. The shared plane clipper keeps position and UV pairs together
when correcting reversed winding. Only crossing triangles need temporary
classification vectors. Ordinary UVs interpolate before division, followed
by the existing perspective attributes through screen clipping. The
rasterizer still compares projected depths without a depth cutoff.

## Checks

With planes 2 and 4 and a 16×16 target, three CE-011 regressions cover

- All six vertex orders, inside/on/outside and one/two outside splits.
  Signed area checks enforce winding and retained area. For depths 1, 3,
  6, removing the near and far corners leaves 19/30 of the source area.
  Source UVs encode barycentric coordinates for reconstructing clipped
  positions. Position, UV.w, intensity, average Z and depth use 1e-5
  absolute tolerance.
- Triangles on near/far render at depth 0/1. Vertex-only and edge-only
  contacts with the rest outside leave both buffers clear.
- A 5×5 texture encodes column and row. Four surviving samples match exact
  texels and projected depths calculated independently from the original
  triangle, with two out-of-range samples remaining clear.

`unset CARGO_TARGET_DIR; bash scripts/verify.sh` passed scoped rustfmt,
64 tests including CE-010 guard checks, locked Clippy, all-target check and
debug build. Existing unused helpers/variables, approximate PI and style
warnings remain (Clippy 12 binary and 7 test warnings including duplicates).
No new warnings identified. Native appearance and performance were not tested.

Unchanged reference SHA-256 from `sha256sum`

- `assets/reference/scene.obj` — `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1`
- `assets/reference/orientation.png` — `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37`
