# CE-025 selective reuse assessment

Reviewed 2026-12-30 at clean base `17f88a2af5f2f363e75b64169456d6ceb6006f8c`
on `agent/CE-025`. Scope covers [FR-08](../PRD.md), [Q4](../DECISIONS.md),
[Q6/Q7](../WORLD-CONTRACT.md) and [Q8](../EDITOR-INTEGRATION.md).

**Keep all four files inactive.** Port the useful operations individually
with tests in their destination tasks. The highest risks are silently lost or
misassigned geometry, incorrect terrain and spawn placement, and hidden controls
for unsaved work. The cases below are static traces against this revision.

## Reachability and dependencies

From the worktree root, `cargo metadata --locked --no-deps --format-version 1`
reported one binary, [main.rs](../../../../src/main.rs#L1). Inspected its
module declarations including the test harness and searched src for module
declarations, path overrides and include macros. No active path reaches level,
scene or editor. Editor declares ui, consumes winit events and imports Level
and the experiment's Texture. Level imports Scene and Texture. Scene in turn
uses image, camera, math, geometry and renderer code. Existing dependencies in
[Cargo.toml](../../../../Cargo.toml) do not connect these modules.

[scene.rs lines 7 and 64–73](../../../../src/scene.rs#L64) import reset_screen
and call render_mesh with separate buffers, dimensions, raw texture storage
and a matrix. The [renderer exports](../../../../src/renderer/mod.rs#L1) lack
reset_screen. The [active signature](../../../../src/renderer/renderer.rs#L18)
requires RenderTarget, Projection and TextureView. Resolve this mismatch in
the new batch path. No isolated build or native usability run was performed.
Compilation of the experiments and behavior in a window remain unverified.

## Scene and materials

- **Reject positional binding.** [scene.rs 58–74](../../../../src/scene.rs#L58)
  zips parallel slices. With two populated meshes and one texture the second
  mesh disappears. Swapping two textures changes both materials without an
  error. [level.rs 124–135](../../../../src/level.rs#L124) directly indexes
  batches by stored slot, so a smaller supplied count can also panic.
- **Reject whole-pack loading.** [scene.rs 9–55](../../../../src/scene.rs#L9)
  recursively collects lowercase PNGs and sorts paths. Lossy relative paths
  become names and whitespace is rejected. Inserting an earlier filename
  shifts slots. Full decode precedes a nearest resize to a maximum edge of
  256 (512×128 becomes 256×64). That loses detail and limits neither initial
  decode nor aggregate pack memory. Use the [validated loader](../../../../src/loader/texture.rs)
  for explicitly selected resources.
- **Reuse the draw sequence in CE-026.** Clear color and depth once, share
  depth and use identity for world-space geometry. Bind each mesh to its own
  transform and revision-valid handle resolved by exact case-sensitive key.
  Test missing, duplicate and stale references, reorder, empty batches and
  two-material occlusion in both orders. CE-029 must stage level, resources,
  geometry and spawn together, then publish one revision at a frame boundary.
  Inject a failed rebuild and verify the prior view and data survive.

## Level, geometry and documents

- **Replace the data model in CE-027.** [level.rs 8–53](../../../../src/level.rs#L8)
  hardcodes 16×16, 2-unit tiles and 3-unit walls. Starter paths default to
  slot zero on lookup failure. Reuse separate layer presence and the initial
  spawn bounds/open-floor checks. The cell (1,1) maps to (3,1.7,3) instead
  of fixture feet (1.5,0,1.5). A cell pair cannot encode subcell feet, surface
  identity or yaw. Test independent 1–64 dimensions, 1 m cells, exposed floor
  Y, finite pose and exact keys even on covered floors. G3 owns body checks.
- **Rework conversion in CE-028.** [level.rs 124–155](../../../../src/level.rs#L124)
  offers a two-triangle quad split with ordinary UVs. It emits every floor
  at zero including covered ones, all wall sides and tops, and no bottoms.
  Replace that enumeration with exposed boundaries of terrain [−9,h] and
  blocks [b,b+2.5]. Test half-metre heights in [−8,+8], shared b=h and
  independent block-only bases. The raised fixture needs a 0.5 m riser at
  X=3 and two exposed segments at X=4 beside the block. Check outward
  winding, UV orientation, open edge and hole in headless and native views.
- **Reject the encoding, adapt the save sequence in the future editor.**
  [level.rs 55–121](../../../../src/level.rs#L55) validates before encoding,
  writes texture names and resolves the first matching slot on decode.
  Reopening unique names after reorder can work, but the live indices remain
  unstable. The whitespace format lacks dimensions, heights, precise feet and
  yaw. Keep line diagnostics, duplicate checks and version rejection. Bound
  file reads. Keep exclusive sibling creation, complete write, sync and rename.
  A fixed extension can collide with another save or equal the target itself
  for a .bella-saving destination. Use a distinct temporary file. Test exact
  round trips, malformed input, canceled Save As, overwrite confirmation and
  failed replacement preserving both file and draft.

## Editor commands and host

[editor/mod.rs 19–132](../../../../src/editor/mod.rs#L19) separates a saved
snapshot from 100 undo states and clears redo after new edits. Reuse those
semantics and successful-load history reset. Rework snapshot storage for
4096 cells and separate provisional from committed edits. Key handling and
exit finish the stroke. Repeat exit or reload can discard unsaved work.
Replace these shortcuts with Q8 Save/Discard/Cancel on New, Open and exit.
Test dirty state after undo, history eviction and failed Open.

[Lines 134–205](../../../../src/editor/mod.rs#L134) interpolate fast drags.
Retain interpolation, track all visited cells and roll back interrupted strokes.
Leaving resets only last_cell. Revisiting a cell with both layers in one erase
drag can remove wall then floor. Replace wall-first erase and protected spawn
edits with selected-layer operations and flagged invalid drafts. Add coupled
height changes, standalone base changes and subcell spawn/yaw. Test one command
per complete stroke, cancellation, late releases and blocked save/preview.

[Help text 246–257](../../../../src/editor/mod.rs#L246) supplies no working
mode transition. The future host needs explicit Preview click, validation,
capture confirmation and coherent publication. Test failed entry retaining
authoring, Escape/focus loss/minimize releasing capture, fresh input after
restore and no stale movement. CE-038 separately owns conditional walking.

## 800×600 layout and drawing

**Replace the layout.** Compared [constants](../../../../src/editor/mod.rs#L11),
[hit zones](../../../../src/editor/mod.rs#L193) and [drawing](../../../../src/editor/mod.rs#L208)
against the half-open internal image. Increasing physical size alone preserves
this clipping under Q4.

| Static calculation | Consequence |
| --- | --- |
| Grid [24,536) × [120,632), 16 × 32 px per axis | Last row starts at 600 and is entirely inaccessible. |
| Six palette columns from 568 to 952 exclusive | Three full hit columns, 40 px of the fourth, two hidden. |
| Next page [784,952), label starts at 796 | Only 16 px of the button remain. |
| Last help line Y=604, dirty label Y=648, status Y=672 | Exit warnings and errors cannot be read there. |

Use scrollable clipped panels and identical draw/hit regions. Invert the
actual centered fit once after DPI conversion. Test bars at 1000×600,
downscaling at 400×300, scrolling to the last cell and resizing mid-stroke.

**Rework drawing primitives.** [editor/ui.rs 10–65](../../../../src/editor/ui.rs#L10)
clips rectangles and thumbnail loops to the frame. Keep that idea but validate
buffer lengths, dimensions and arithmetic before slicing. Clip to panels too.
Uppercasing text makes distinct keys such as wall and Wall look identical.
Use case-preserving labels and test long keys, fallback glyphs, empty palettes
and native legibility. [Editor indexing](../../../../src/editor/mod.rs#L245)
also assumes a valid selection even if no textures exist.

These are follow-up checks for [the plan](../PLAN.md). No prototype assets were loaded
and no implementation or gate approval follows from this inspection.
