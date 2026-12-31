# Bella

A Rust CPU renderer with a 3D brush editor for architectural levels. Run from the repository root:

```sh
cargo run --release                                  # reopen untitled.bbrush; demo if absent
cargo run --release -- --builder architecture.bbrush # bundled editable architectural demo
cargo run --release -- --builder my-room.bbrush      # chosen file; demo if absent
cargo run --release -- --builder old-map.bella        # import BELLA_LEVEL 1 geometry and spawn
cargo run --release -- --reference                   # original reference demo
```

The editor runs with a 60 FPS cap and opens in a normal, resizable 1280×960 window. Its framebuffer follows the physical window size (minimum 800×600), so larger windows provide more rendered detail and construction area. The views, toolbar, palette and footer reflow; fonts and handles retain their pixel size. Small windows use nearest-scaled letterboxing. The reference/timing renderer retains its fixed 800×600 framebuffer. Perspective is the primary workspace; the right panel exposes workplanes, sketches, extrusion, cuts, chamfers, groups and visible Undo/Redo. **WASD** always moves the Perspective camera, **Q/E** moves vertically, and **Shift** moves faster. Hold WASD while scrolling the wheel to adjust movement speed; release movement keys to use the wheel for zoom. **Right-drag** looks around and **middle-drag** pans. Numeric fields and active geometry drags pause movement. **F4** switches to the preserved four-view layout; **F6** toggles the panel. Top, front and side views share a construction center. Press **Space** to cycle through **Perspective → Top → Front → Side → all four views**, then back to Perspective. Each individual view fills the workspace; the cycle works regardless of mouse position. **F1** opens the in-app control/command reference. **F2** opens a typed command bar; **Enter** executes and **Escape** cancels it. Top-row buttons provide New, Open, Save and Save As.

## Build and edit

| Key / action | Result |
| --- | --- |
| **1** / Select | Click a brush; repeated clicks at the same pixel cycle overlapping candidates by depth, then stable ID |
| **Ctrl+click**, **Ctrl+A**, **X** | Add/toggle a brush, select all, clear selection |
| **V** | Enter/leave Perspective Vertex mode; click a brush, then click a visible corner; **Shift-click** adds/removes corners |
| **Drag a selected corner** / **X/Y/Z gizmo** | Translate selected corners in a camera-facing plane / along a world axis; uses the current snap spacing |
| **F** or BRUSH/FACE | Toggle brush versus individual face editing; selection clicks identify the hit face |
| **2** / Box | In Perspective, drag a footprint on the floor or chosen workplane; `depth` sets height. Also works in flat views. |
| **3** / Wedge | Drag a footprint in a flat view; thickness/base comes from `depth` |
| **4** / Move | In Perspective, drag an object freely or use X/Y/Z handles; flat views move along their two visible axes |
| **5** / Resize | Drag an object to resize about its center, or drag an orange corner to keep the opposite corner fixed. Perspective also has X/Y/Z handles. |
| **6** / Rotate | In Perspective, drag left/right around Y, or use colored X/Y/Z rings. Architecture uses 90° steps; props use 5°. Flat views retain their 5° controls. |
| **7** / Clip | Drag a line in an orthographic view, release to preview; **X** flips the retained side, **Enter** commits |
| **8** / Spawn | Click/drag the preview eye position; in Top, height is base + 1.7 |
| **Ctrl+D**, **Delete** | Duplicate with a snap offset; delete selection |
| **Home** | Frame selection, or all brushes when nothing is selected |
| **Middle drag**, **wheel** | Pan any view, including while drawing rectangles/polygons; wheel zooms the hovered view |
| **[ / ]** | Halve/double snap spacing (0.0625–64 units) |
| **Right drag** in perspective | Mouse look without editing geometry |
| **WASD**, **Q/E**, **Shift** | Move the Perspective camera without switching modes; Q/E moves down/up and Shift moves faster |
| **WASD + wheel** | Adjust camera movement speed; wheel without WASD retains zoom |
| **Undo / Redo** buttons, **Ctrl+Z / Ctrl+Y** | Cancel unfinished operations then undo/redo document edits, up to 100 snapshots within a 64 MiB history budget |

In Perspective, Move, Resize and Rotate can select an object as you begin dragging it. A box uses the floor at the configured base unless a workplane is selected. Set its height and base through **F2**, for example `depth 3 0`, then drag its footprint. Colored handles use **red X**, **green Y**, and **blue Z**. Press **Escape** to cancel a drag.

While drawing a **Rectangle** or **Line Segments**, hold the mouse wheel (middle button) and drag to pan. Release it to continue placing points. Existing sketch points stay fixed in the world; panning adds no points or undo steps. **Escape** during a pan stops panning and keeps the sketch.

One drag makes one undo step. Geometry previews update during a drag; release commits. **Escape cancels an active operation before closing a panel or requesting exit.** Focus loss, suspension, and entry to Preview cancel unfinished gestures and clips. Rejected geometry leaves the document/history intact. Camera navigation is never an undoable document edit. Finish/cancel a drag or clip before using another tool or saving.

In **Vertex mode**, one active brush shows constant-size visible corner handles in Perspective. Selected corners stay together: dragging snaps their shared translation from pointer-down, so off-grid corners do not jump. The colored **X/Y/Z** gizmo gives depth control; a nearly view-aligned axis is unavailable until you turn the camera. Hidden corners cannot be picked through another surface. **V**, **F**, the BRUSH/FACE button, or an orthographic tool leaves Vertex mode.

**Splice:** In Vertex mode, press **Alt+S** or click **Splice**, select a brush, and click a visible edge. A green cross previews the snapped insertion point. The new vertex is selected and can be dragged with the usual controls. Press **Alt+S** to return to ordinary vertex editing. Each insertion is one undo step. Every vertex you have not selected stays fixed when you drag another vertex, including original corners and newly spliced points. Connected faces bend around those fixed points, allowing inward bends. Existing maps still load.

Vertex edits preserve every unselected vertex. Spliced or inward-bent objects retain connected surface triangles, so moving a nearby original corner cannot silently erase a splice. Faces may divide into triangles as they bend; materials and UV settings are inherited. Collapsed faces, merged vertices and excessive folds are rejected. Invalid positions show a reason and retain the last valid preview; releasing at an invalid position cancels the entire drag. **Escape**, focus loss, suspension, resize, layout/tool changes and Preview entry cancel unfinished vertex edits. Finish or cancel before saving. A completed drag is one undo step. Connected surfaces save in V4, untouched edge insertions in V3, and ordinary convex brushes in V2; V1–V4 maps can be opened.

Choose **Face Plane** or **World XZ/XY/ZY**, then click **Draw Mode**. Choose **Rectangle** (two opposite-corner clicks) or **Line Segments** (successive clicks, including inward corners). Click the starting point to connect the final segment and close a polygon. After closing a rectangle or polygon, click elsewhere on the plane to start another outline in the same Draw mode. Switch between Rectangle and Line Segments without losing completed outlines. In Draw mode, existing corners and midpoints can be reused to start or finish another shape; clicking them places points. Gentle snapping uses nearby sketch corners, mesh vertices on the plane, and the midpoints of mesh/outline segments. Horizontal and vertical alignment follows the drawing plane’s own axes, with glowing guides and reference markers. Equal-size inference also gently matches rectangle width and height independently to parallel reference edges, and line lengths to parallel segments on the same plane. Rectangles also snap gently to equal width/height without any reference shape, highlighting all four sides with equality marks and a **SQUARE** label. Nearby references take priority; green edge highlights and equality ticks identify the match. **SAME SIZE** appears when both dimensions match a single rectangle or rectangular mesh face; independent matches from different shapes are labeled **WIDTH + HEIGHT MATCH**. Existing point/midpoint and positional alignment snaps keep priority. **Alt** temporarily bypasses these inferences and retains ordinary grid snapping. Off-lattice references are highlighted without forcing invalid architectural geometry; explicit Prop mode permits exact off-grid points. Select and edit existing outlines after leaving Draw mode. Points snap anywhere on the infinite workplane, including beyond the source face. Draw mode stays active until **Done / Enter**; Done is disabled until a valid shape is closed. For exact rectangle dimensions, enter Start U/V and Width/Height, then press Enter to complete the rectangle. Backspace reopens a polygon or removes its last point; Escape cancels. Completed outlines remain visible and selectable after Done/Apply. Confirming an extrusion removes the source outlines; Cut Opening retains them. In Select mode, click an outline edge or corner to select it; **Shift-click** toggles additional outlines in the selection. Extrude New and Cut Opening apply one shared distance to every selected outline in one undo step. Previewing, canceling, or entering invalid distances keeps the source sketches; confirming an extrusion deletes only the sketches used. Numeric outline fields edit the active outline. Changing views, panning, Escape, and undo/redo keep the completed outlines; choosing a different face plane or world plane clears them. Outlines are session workplane guides and are not stored in level files. Then **Extrude New** a signed distance to create a solid; concave outlines create grouped convex pieces in one undo step. **Cut Opening** subtracts the same profile extrusion from explicitly selected targets, producing solid fragments for doorways, windows and recesses. Right-angled concave outlines, including staircases, use rectangular cut pieces to avoid off-grid fragments from triangulation diagonals. **Push/Pull** offsets an entire face; **Chamfer Edge** bevels one visible exterior edge by equal face setback. During Extrude, Cut Opening, Push/Pull and Chamfer previews, **A decreases distance** by one snap step and **D increases it**. The **wheel zooms** the hovered view. Exact numeric entry and dragging the distance ruler remain available; **Apply / Enter** commits the preview. **Group/Ungroup** organizes compound solids. Selecting a group face combines all same-facing faces on the same plane, including faces separated by gaps. The blue outline shows the combined boundary and preserves holes. **Push/Pull**, face material/UV edits, and **Face Plane** use that combined face; Push/Pull commits the whole change as one undo step. **Member** mode permits individual face/member edits. **Shift-click** adds or removes faces on separate objects or different sides of one object, even on different planes. Extrude New, Cut Opening, and Push/Pull operate on the full face selection with a shared distance, following each face’s own normal. Face-based Cut Opening cuts each selected face’s source object; no sketch is required. Face material/UV edits also use the selected set. Group faces still expand to their coplanar members unless Member mode is on. Face Plane uses the active (last selected) face. See the [authoring walkthrough](docs/brush-editor.md).

Architecture must keep every corner on a fixed **1/16** global lattice. Flat views, Perspective boxes, sketches and splices share the document grid origin and active snap increment. Move and vertex drags snap their translation, preserving existing point positions until moved. Display lines may be coarser for readability, but remain whole multiples of the same increment. Visible grids fade smoothly at their edges. Face workplanes follow the actual attached face or combined group boundary with a visible faded border extending slightly beyond it. World XZ/XY/ZY grids start at twice their earlier width and height, with the same spacing and snapping. Drawing grids grow around all retained outlines, unfinished segments, and rectangle previews with padding; large drawings coarsen display lines without changing snapping. The default edit increment is **0.25**, independently adjustable with brackets. Incompatible operations are rejected, including arbitrary rotations. The explicit **Prop** flag exempts actual props. Old files retain exact geometry and show migration diagnostics; unresolved architectural violations block V2 saving. **Grid Issues** selects affected brushes. The bundled V1 demo has an off-grid rotated wall (brush 33) requiring deliberate repair/replacement/deletion; it is never silently rounded or exempted.

## Precise edits and files

Press **F2**, type a command, then **Enter**. Coordinates are world units. Transform commands affect selected brushes; scaling/rotation use the center of their combined bounds.

```text
new
open architecture.bbrush
save
saveas my-room.bbrush
demo
box -8 -0.5 -8 8 0 8
wedge 3 0 0 6 3 6
depth 3 0
snap 0.25
move 0 2 0
size 4 3 6
scale 1 2 1
rotate y 90
clip 1 0 1 4 -
spawn 0 1.7 -5
group Roof
ungroup
class architecture
```

`box`/`wedge` take minimum XYZ followed by maximum XYZ. `depth thickness base` controls Perspective box height/base and the hidden axis of a flat-view box/wedge (Top: Y, Front: Z, Side: X). `size` sets the combined selection's width/height/depth; scales must be positive. `rotate` accepts x/y/z. `clip nx ny nz distance [-|+]` defines `normal · position = distance`, previews the cut, and keeps the `<=` side by default; `+` keeps the other side. Distances use the supplied, unnormalized normal. Use Enter/X/Escape to finish the preview. `spawn` sets the eye position directly.

Filenames are single, non-dot-leading names inside `assets/levels/`; no operating-system picker is needed. **F5** saves; **F9** prepares an Open command for the current filename. New/Open/Demo require repeating the same command when discarding unsaved work. Escape/close likewise requires a second request when dirty. A denied close from Preview returns to Edit so the warning is visible. Successful New/Open starts fresh history; saving retains history. Failed Open/Save preserves current work and history.

Opening a legacy `BELLA_LEVEL 1` file converts its floors, walls and spawn and marks the result unsaved. Saving defaults to a separate `.bbrush` destination, choosing a numeric suffix if that destination exists. New also chooses an unoccupied default name. The source is preserved unless you explicitly use Save As with its filename. Save As explicitly replaces the named destination.

Saving validates, writes and synchronizes an exclusively created sibling `.brush-saving` file, then renames it over the destination. An occupied staging file blocks saving: inspect it before removing it. There is no directory fsync or recovery journal; undo history is session-only.

## Materials

**F3** opens a full-workspace material palette; wheel through pages and click a material to make it current. **F2 → `search orange`** filters by stable material path; `search` clears the filter. Close the palette with F3/Escape. **Alt+A** applies the current material to selected brushes, or to the selected face in Face mode. **I** picks the last selected face's material. Newly created brushes and new Cut/Chamfer faces use the current material; Source Mat explicitly chooses the active face material. Legacy Clip inherits the clipped brush's first face material. Selection feedback shows the hit face's material and mapping.

```text
material normal/orange/orange_texture1_text.png
uv 0.25 0.5 2 0.5 45
uvreset
```

`material` selects an exact material name and applies it to the current selection. `uv offsetU offsetV scaleU scaleV rotationDegrees` edits selected brushes' faces or the individual selected face. Offsets are texture repeats; scales multiply texture size. Negative nonzero scales mirror. `uvreset` restores zero offsets/rotation and unit scale.

Default mapping uses planar projection: **one texture repeat per two world units**, with repeating sampling. Dominant Y normals use X/Z, dominant X normals use Z/−Y, and dominant Z normals use X/−Y. Texture rotation is applied before scale and offset. Moving or duplicating an object compensates each face's UV offset so its texture stays attached, including custom texture rotations, scales and mirroring. This works during drag previews, after release, through undo/redo, and after saving/reopening. Resizing retains the existing world texture density, and rotating across a dominant-axis boundary can change the projection basis. Face IDs and material names are preserved.

The bundled 136 PNGs use the existing bounded, validated image decoder, then runtime thumbnails of at most 256×256. Files store material names relative to `assets/textures/prototype/`, never runtime indices. There is no lighting editor or gameplay/entity authoring beyond preview spawn.

## Inspect the level

**Tab** enters first-person Preview at spawn. **WASD + mouse** navigates continuously. **Q/E** flies down/up; forward flight follows pitch. **G** toggles free flight/walking; **Space** jumps while grounded in walking mode; **Escape** returns to Edit. Navigation capture, focus release, click-to-resume, failed-capture retry and window coordinate mapping retain the existing host behavior. Release/repress movement after capture/focus interruptions.

Flight is the default and can cross solids for inspection. **Walking automatically climbs ramps up to 45° and stairs up to 0.5 units per riser**, including the demo staircase and its final rise onto the walkway. It requires nearby ground support before stepping; holding movement against a tall wall or while airborne cannot lift the player. Nearby descending ramps/steps follow the ground by up to 0.5 units while moving; larger unsupported drops accelerate under gravity (20 units/s², capped at 30 units/s). Space jumps from the ground with a 6.5 units/s impulse. Steeper ramps, taller steps and insufficient headroom remain blocked; **G** returns to flight when needed.

Walking uses convex brush planes or a decomposition of the actual connected surface, with a conservative axis-aligned body (0.22 horizontal half-width, 1.65 below the eye and 0.05 above). Horizontal substeps are no larger than 0.08 units, and continuous sweeps check the full movement path, including a stair step’s up/forward/down motion, so thin walls and ceilings remain solid. Passages under stacked geometry still work. Walking cannot be enabled while the body overlaps a solid.

The bundled [architecture.bbrush](assets/levels/architecture.bbrush) has two rooms connected through doorways/corridor, a ramp, eight stairs, a pillar, rotated wall, ceilings, and a raised walkway with a passage beneath it. Four named materials and one adjusted floor face demonstrate mapping. Use the `demo` command to create the generated version. Both retain the legacy rotated wall and require resolving its grid violation before V2 Save. The bundled version also contains one extra cuboid; that fixture difference is checked explicitly.

## Format, architecture and verification

See [brush editor internals and format](docs/brush-editor.md) for the plane representation, validation, file records and module boundaries. Limits: 2048 brushes, 4–32 faces per convex brush or up to 512 triangles / 256 vertices per connected surface, world coordinates ±4096, 16 MiB input/output text. Small/degenerate faces and volumes, unbounded solids, duplicate identities, unknown materials and nonfinite values are rejected before committing/replacing a document.

```sh
cargo build --locked
cargo test --locked
cargo test --locked brush_
cargo test --locked builder_ # retained grid/presentation/reference integration regressions
```

Verification results and measured limits are recorded in [implementation notes](docs/editor-implementation.md). Native interaction requires a working desktop; this environment reports `NoCompositorListening` / `XOpenDisplayFailed`.

Reference timing/replay remains available (use a fresh capture directory):

```sh
BELLA_TIMING_CAPTURE=/tmp/bella-replay \
BELLA_TIMING_REPLAY=reference-v1 BELLA_TIMING_SMOKE=1 \
cargo run --release -- --reference
```

Timing environment variables continue to select the reference scene even without `--reference`. Omit `BELLA_TIMING_SMOKE` for the full protocol. See [reference asset documentation](assets/reference/README.md) for its unchanged asset identities. Native replay capture remains unverified without a display.
