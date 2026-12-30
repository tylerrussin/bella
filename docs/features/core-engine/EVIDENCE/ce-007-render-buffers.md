# CE-007 render buffer evidence

2026-12-30. [Task](../TASKS/CE-007-render-buffer-contracts.md), FR-02 and FR-04.
Reviewed clean base `ce8b024a51ca8ab3f8a67be0852772193d2abdc4` includes CE-001
and [Q4](../DECISIONS.md). Verification used the uncommitted worker changes
on that base, Git `src` tree `2a586bf86968842b5fa57061fabe7f43d1a00e4c`.
Integration review remains pending. No gate acceptance.

## Contract and checks

- `Extent::default()` selects 800×600 for App, projection aspect, retained depth,
  pixels and the initial requested window size. Physical resize never feeds
  internal extent construction. Nonzero u32 edges must yield checked usize
  pixel and RGBA counts within Rust's single-slice byte limit. This checks
  representability only. Large valid allocations still need available memory.
- `App::new(extent, &demo)` rejects nonfinite pose and world components.
  `App::render(frame)` constructs a mutable RenderTarget and immutable
  TextureView once before clearing. Wrong frame, depth or texture lengths
  return LayoutError. Both mesh and triangle draws reuse those borrows.
  Invalid perspective denominators, nonfinite raster attributes, depth or
  recovered UVs cannot commit color or depth. Finite degenerate triangles
  remain no-ops.
- Five `ce007_` tests exercise zero edges, count overflow, short and long
  buffers, unchanged storage on failure, startup and raster rejection,
  and guarded clear/draw on 1×1, 2×2 and 3×1 targets. Existing reference
  pixels, depth order, clearing and full pipeline assertions still pass.
  Direct raster coverage here does not establish final-edge mesh clipping,
  which remains CE-010 work.

Ran `unset CARGO_TARGET_DIR; bash scripts/verify.sh` in the worker root.
Scoped rustfmt passed, 37 tests passed, locked Clippy, all-target check and
debug build succeeded. Existing unused import, lighting variables, dead code,
approximate PI and style warnings remain. Clippy reported 18 binary and 12
test warnings including duplicates. No new warning identified.
No native run, display behavior, performance or lifecycle acceptance claimed.

Reference SHA-256 from `sha256sum` on the unchanged inputs

- `assets/reference/scene.obj` — `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1`
- `assets/reference/orientation.png` — `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37`
