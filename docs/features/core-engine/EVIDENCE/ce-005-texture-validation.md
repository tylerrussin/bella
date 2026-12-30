# CE-005 validated texture evidence

Date: 2026-12-30. Status: **complete — task acceptance checks passed**.
FR-01 / FR-04, M1 / G1. No readiness gate passes.

## Reviewed scope and decisions

Base HEAD: `c501b5e5467422af18c992bf141cf5d299c0b85f`. The checkout was already
substantially dirty, including App/main/loader code; tests and documentation were
untracked. CE-004 was present. HEAD alone does not reproduce these results.
Existing art, dependencies and unrelated work were preserved; no staging or commit.

CE-001 prerequisite evidence is present. Per the plan's dependency rules, CE-005
may choose narrow technical validation limits without selecting unresolved
product semantics. Architecture proposal §4.1 requires bounded validated imports;
this implementation chooses 16 MiB encoded input, 4096 pixels per edge, 64 MiB
published RGBA8 and a 128 MiB native decoder/output budget. Codec workspace
accounting is enforced where supported by the locked image crate; it is not a
universal peak-process-memory guarantee. The full
[texture contract](../../../architecture.md#validated-texture-contract--ce-005)
records behavior, exact limits, format treatment and limitations.

CE-005 adds `src/loader/texture.rs` and its module declaration, replaces App's
separate width/height/pixel fields with a privately stored immutable validated
Texture, and adapts the active image-loading path to propagate texture errors.
The initial caller adaptation made App fallible for texture errors and main
print/exit unsuccessfully after best-effort pointer cleanup. Concurrent CE-006
work subsequently revised these same App/main paths into atomic reference
startup; those changes were preserved and are not attributed to CE-005.
No renderer sampling, geometry, source art or automatic downsampling changed here.

Reviewed SHA-256 identities:

| File | Hash |
| --- | --- |
| `src/loader/texture.rs` | `436dffeabe8dc3d8c29a7737a46e38f106a4ea7b3708831d8ea6aa40a6fc6698` |
| `src/tests.rs` (includes concurrent startup tests) | `96d1c92df1ced1106a58f22aa25c5eba5ba2634f902dcb1093105ac78742a972` |

## Acceptance results

| Criterion | Actual evidence |
| --- | --- |
| Exact valid dimensions/RGBA storage | Reference PNG loads through filesystem and in-memory readers with exact dimensions and every RGBA byte preserved. Content guessing accepts unknown/misleading extensions. Generated 2×1 RGB and RGBA PNGs verify conversion and retained alpha independently. |
| Preserve source art and sampling | Reference source bytes unchanged after load. Generated 257×1 PNG retains exact dimensions and every byte, proving the experimental 256px downsampling rule is absent. Rendering code is untouched. |
| Missing/unreadable | Isolated missing path reports open/NotFound. Injected read/PermissionDenied fails immediately and after a complete valid PNG prefix; no texture is published. Path, operation, source chain and corrective advice are asserted without relying on OS permission bits. |
| Corrupt/empty/zero-size | Empty/corrupt/truncated PNG bytes fail with contextual decode errors and re-export advice. Zero-size encoded input fails; independent synthetic width/height zero cases return ZeroDimension. |
| Inconsistent storage | Synthetic 1×1 RGBA vectors with 0, 3, 5 or 8 bytes fail with exact expected/actual counts; exact 4-byte storage succeeds unchanged. |
| Checked arithmetic and dimensions | u32::MAX squared RGBA dimensions return SizeOverflow without allocation. Over-limit edges fail using empty vectors. Exact 4096² RGBA dimensions validate to 64 MiB without allocating pixels. Tiny over-limit PPM headers return decoder Limits errors before pixel data is read. |
| Encoded/native allocation limits | Exact 16 MiB encoded PNG input (including trailing bytes) succeeds. An endless injected reader stops at limit+1 bytes and returns TooLarge before decode. A tiny 4096² RGB32F HDR header exceeds the 128 MiB native budget and returns Limits before allocating its 192 MiB pixel output. |
| Ordinary asset errors return Result | Loader, decoder and raw constructor have contextual structured error variants and no panic/expect calls. App uses validated texture construction and propagates errors to main; immutable accessors prevent invalidating the published storage contract. |

## Checks actually run

- `cargo test --locked texture_`: final run **8 passed**, 24 filtered out.
- `bash scripts/verify.sh`: final run **passed**: test-file rustfmt, locked
  all-target tests (**32 passed**, including two concurrent startup tests),
  Clippy, all-target check and debug build.
- `rustfmt --edition 2024 --check src/loader/texture.rs src/tests.rs`: passed.
- `git diff --check -- src/loader/mod.rs src/app.rs src/main.rs`: passed.

An initial compile caught the legacy renderer's `&Vec<u8>` API; the immutable
accessor was adapted without cloning or changing rendering signatures. An earlier
full verification attempt encountered a concurrent CE-006 compile error moving
`demo.world` from a shared reference. That task's subsequent edits resolved it;
the passing script above ran against the integrated shared tree.

The baseline three unused-variable warnings remain. In the passing integrated
check, concurrent startup rendering changes also leave an unused `render_screen`
re-export and five unused renderer/math functions: compiler reports 9 warnings
for the binary, 3 for tests; Clippy reports 26 for the binary, 20 for tests.
No warning points into the texture module or its new tests. This is not a
whole-project formatting or zero-warning gate.

## Limits and disposition

CE-005 acceptance criteria are satisfied. Native window/smoke testing was not
performed for this texture-boundary task; native startup evidence and default
scene selection belong to concurrent CE-006. The decode budget limits native
output before pixel allocation and supported codec workspace, but arbitrary
codec metadata/workspace allocations are not universally bounded by image's
best-effort allocation limit. Encoded, native and converted RGBA buffers can
coexist; documented limits do not promise recovery from general system OOM.
Full native/readiness/performance gates remain separate. New files remain
unstaged and must be included in a later reviewed source snapshot.
