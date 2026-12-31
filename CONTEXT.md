# Bella — concise handoff

Updated 2026-12-31. Read source/current instructions before editing. All discussed features are implemented; no pending work.

## Repository

Rust 2024 desktop editor/CPU renderer (`winit`, `pixels`). Normal resizable **1280×960** startup, 60 FPS; framebuffer minimum 800×600.

Run `cargo run --release`; optionally `-- --builder architecture.bbrush` or `-- --reference`. Level filenames resolve under `assets/levels/`.

**Preserve modified/untracked files and assets; no reset/clean. No commits made.** README has full controls; do not automatically recreate its missing `docs/` links.

## Current behavior

- **Navigation:** WASD, Q/E vertical, Shift fast; RMB look, MMB pan without losing drawings. Wheel zooms; WASD+wheel changes speed. Typing/drags pause movement. No Edit Navigate mode. Tab/Escape enter/leave captured Preview; G flight/walking.
- **Layout:** Perspective primary; Space cycles Perspective/Top/Front/Side/four views. F4 layout, F6 sidebar. Perspective Box/Move/Resize/Rotate supported. Wedge button removed; shortcut 3 retained.
- **Drawing:** Choose Face Plane or World XZ/XY/ZY; Draw defaults to XZ. Rectangle uses two opposite-corner clicks; Line Segments closes by clicking its start. Simple concave polygons supported, 3–30 corners. Draw persists until Done, which requires completed geometry. Enter in numeric sketch fields completes dimensions; Backspace reopens/removes the last polygon point.
- **Multiple outlines:** Close one and start another, including directly on existing corners/midpoints. Draw always places points; select outlines after Done. Outlines survive Apply, pan/layout changes and cancellation until a different plane/offset or document is chosen. Same-plane reselection preserves them. They are **session-only, not saved**. Shift-click toggles outline selection. Confirmed Extrude consumes only used sketches; cancel/invalid previews and Cut retain them. Undo does not restore consumed sketches. Concave extrusion creates grouped convex pieces. Right-angled concave cuts use rectangular partitions to avoid off-grid diagonal fragments (staircase regression).
- **Faces:** Blue selected-face boundaries persist until deselection. Shift-click selects faces across objects/planes or multiple sides of one object. Group faces expand to same-facing coplanar members with union outlines preserving holes/gaps; Member mode opts out. Extrude/Cut/Push-Pull operate on the full selection along each face’s normal; no sketch required. Face-based Cut affects each owner’s fragments only. Face material/UV edits use all selected faces; Face Plane uses the active face/group plane.
- **Distances:** Extrude/Push-Pull default **+1**, Cut **−1**, Chamfer **0.25**. **A decreases, D increases** one snap step, including focused fields; neither strafes during previews. Wheel zooms; mouse buttons keep their controls. Numeric fields accept digits, decimal points and signs only. Apply/Enter commits; ruler dragging remains.
- **Inference:** Coplanar mesh/sketch corners, splice-aware midpoints and plane U/V alignment snap gently (7 px points, 5 px axes). Glowing guides/diamond midpoint markers identify references. **Alt bypasses inference, retaining grid snapping**. Off-lattice references highlight; exact off-grid placement requires Prop.
- **Equal sizes:** Rectangle width/height independently match parallel edges; lines match parallel segments, including reverse direction. Standalone rectangles also snap/highlight **SQUARE** (equal width/height), with no reference required. Nearby sources win; 5 px size attraction. Existing point/alignment snaps take priority. Green edges/equality ticks indicate matches; SAME SIZE requires one actual matching rectangle/rectangular mesh face, while mixed sources show WIDTH + HEIGHT MATCH. Irregular faces supply real edge lengths, not invented bounding-box dimensions.
- **Visual grids:** Faded edges; world defaults doubled in width/height. Face grids extend beyond the union boundary by **max(8 base display increments, 40% of shorter face span)**. Drawing grids encompass all outlines/current previews with padding. Large grids coarsen display only; phase/snapping stay unchanged. Box grids remain depth-tested; mesh wires render above construction grids.

## Preserve these invariants

- Geometry is f64; camera/rendering f32. Architecture uses the document-origin lattice (default **1/16**, editing snap **1/4**). Never round finished geometry or silently classify Prop; explicit Props permit off-grid geometry.
- Splices are real vertices; **unselected vertices stay fixed**. Connected surfaces must remain closed, non-crossing and star-shaped. Invalid geometry/grid results reject the whole operation.
- Immutable-source previews; one commit/undo step. Invalid final drags restore source; cancel/no-op preserves redo. History: 100 snapshots/64 MiB. Save blocks unfinished work. Preserve Preview capture.
- Textures follow translation via UV-offset compensation. Keep `matrix_look_direction`; reconstructing direction through `camera + direction` caused overhead disappearance.
- Preserve legacy/V1–V4 compatibility and atomic `.brush-saving` saves; never delete occupied staging files. Limits: 2048 brushes, ±4096 world, 16 MiB files. Demo brush 33 is off-grid.

## Source / verification

Recent code: `src/brush_editor/{modeling,face,workplane,grid_visual,drawing_snap,drawing_size}.rs`; selection/input in `brush_editor.rs`. Geometry in `src/brush/`; persistence in `brush_io.rs`; host lifecycle in `app.rs`/`builder.rs`/`input.rs`/`main.rs`.

Latest: **281 passed, 0 failed, 1 filtered**:

```sh
cargo test --quiet -- --skip reference_setup_from_isolated_snapshot_preserves_occupied_destinations
```

Filtered test needs missing `scripts/setup-reference-assets.sh`; unfiltered suite is not green. `cargo check --quiet` passes with existing warnings. Verification used tests/framebuffers, not live UI. Use targeted rustfmt (`skip_children=true`).
