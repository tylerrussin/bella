# CE-006 startup evidence

Recorded 2026-12-30 against base HEAD
`c501b5e5467422af18c992bf141cf5d299c0b85f` plus the existing dirty working tree
and this task's changes. HEAD alone does not reproduce this source state. No
commit, staging, local-art replacement or dependency change was performed.

Scope: FR-01 / CE-006. Decisions used: CE-002 Q2 (original reference assets)
and CE-003's documented identity pose and resource selection. CE-004's validated
OBJ parser and CE-005's validated texture implementation/tests were present in
the starting tree, despite stale planned task labels. They were exercised by
the verification run; this task does not claim their separate review completed.

## Implementation and criterion results

- Root `cargo run --locked` selects `assets/reference/scene.obj` and
  `orientation.png`. Neither ignored room.obj nor personal art is consulted.
- `DemoConfig` makes paths, camera position/yaw/pitch and world placement explicit.
  Both assets validate before App's runtime state is constructed. Errors expose
  no App and retain their typed underlying source. The executable prints an
  actionable diagnostic and exits 1 before window creation/cursor capture.
- App clears once and uses the existing `render_mesh` with identity placement.
  The old wrapper and its +16 Z behavior remain for CE-009 and existing tests;
  no clipping, projection, navigation or lifecycle semantics were redesigned.
- Local alternatives require an explicit code-level config; README documents
  the former local pose. There is no automatic fallback or CLI framework.
- `Mat4x4` gains Clone so App owns its configured matrix without exposing storage.

Reference identities (rechecked with sha256sum):

| File | SHA-256 |
| --- | --- |
| scene.obj | `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1` |
| orientation.png | `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37` |

## Actual verification

`bash scripts/verify.sh`: passed test-file rustfmt, all 32 headless tests,
Clippy, all-target check and debug build. The two new tests cover construction
from a temporary reference bundle, agreed-pose pixels, repeated frame clearing,
owned resources after source removal, missing/invalid OBJ, missing/corrupt PNG,
resource/cause/remedy diagnostics and successful reconstruction after repairing
the second resource. Initial compile/test iterations caught matrix ownership
and an incorrect expected block sample; both were corrected before the passing
full verification.

Four isolated temporary working directories were used to launch the built
native executable with missing OBJ, invalid OBJ, missing PNG and corrupt PNG.
Every process exited 1, printed the failing path/cause and restoration/root
instructions, and produced no panic. Personal artwork was untouched. These
negative paths terminate before attempting display initialization.

Positive `cargo run --locked` in the sandbox reached winit but failed with
`NoCompositorListening` / `XOpenDisplayFailed`; no `/dev/dri` was exposed there.
Repeating with approved host display/GPU access ran without a diagnostic until
the deliberate five-second timeout (recorded status 124). An earlier bounded
eight-second host launch likewise produced no startup error. Environment exposed
Wayland `wayland-0` and XWayland `:0` on the selected Ubuntu computer. The actual
chosen winit backend, GPU/API, monitor and visual appearance were not inspected;
process survival is evidence of a native startup smoke run, not visual acceptance
or a performance measurement. Termination was by timeout, not an Escape/close
lifecycle test. The host has no supported native screenshot/control surface in
this session. Visual confirmation remains for the native G1 review.

## Warnings and remaining limits

The full check is not warning-free: Clippy reports 26 warnings for the native
binary and 20 for tests; normal compilation reports nine native warnings and
three test warnings. Existing unused variables and legacy lint debt remain.
Switching App to explicit rendering additionally leaves the wrapper, its reexport
and its four transform helpers unused in the non-test binary. These are retained
for the existing tests and scoped CE-009 extraction, without new lint exceptions.

`git diff --check` reports existing trailing whitespace in the untouched
`src/renderer/rasterizer.rs:28`; task-touched tracked files pass the focused check.
No full-project formatting, clean-checkout launch, visual navigation, native
close/capture recovery or performance acceptance is claimed. Existing native
window/pixels panic handling and lifecycle behavior remain CE-014–017 work.
CE-007/008 own validated render extent/projection; this task uses the existing
800×600 and 90° / 0.1 / 1000 values. No readiness gate passes here.
