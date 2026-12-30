# Bella architecture overview

Observed on 2026-12-30 in the current working tree. This page describes actual
code; proposed MVP boundaries are marked separately. This is the authoritative
observed-state guide, including current behavior, asset assumptions, and checks.
The [feature PRD](features/core-engine/PRD.md) defines future requirements; the
[architecture proposal](features/core-engine/ARCHITECTURE.md) recommends future
boundaries; the [plan](features/core-engine/PLAN.md) assigns scoped tasks. The
[CE-001 evidence](features/core-engine/EVIDENCE/baseline.md) records the inspected
source state, verification, and historical-document disposition. No readiness
gate is passed by these documents.

## Active executable and ownership

```mermaid
flowchart TD
    Main[main.rs: native entry point] --> Window[winit window and polling event loop]
    Main --> Pixels[pixels: RGBA buffer and GPU-backed presentation]
    Main --> App[App]
    Window --> Events[DeviceEvent / WindowEvent]
    Events --> App
    App --> Input[InputState: WASD and accumulated mouse motion]
    App --> Camera[Camera: position, yaw, pitch]
    App --> Assets[One OBJ Mesh and one decoded RGBA texture]
    App --> Buffers[Projection matrix and retained depth buffer]
    Window --> Update[MainEventsCleared: App::update]
    Update --> Redraw[request_redraw]
    Redraw --> Render[RedrawRequested: App::render]
    Render --> CPU[render_mesh / fill_triangle]
    CPU --> Pixels
```

`main` owns the window, event loop, pixels instance, physical `SurfaceState`,
`FrameClock`, and `App`. `App` owns the internal `Extent`, mesh, camera, input,
projection, depth, movement parameters, world matrix, and decoded texture. The
host gates updates/redraws while suspended and schedules bounded recovery after
returned presentation errors. pixels owns the CPU frame exposed through `frame_mut()` and
the presentation machinery. Rendering borrows frame/depth mutably and geometry/
texture read-only. There are no application-created render workers or shared
mutable world structures.

| Path | Main public responsibility |
| --- | --- |
| `src/main.rs` | 800×600 startup, cursor capture, event dispatch, redraw/presentation, exit |
| `src/app.rs` | Asset startup, navigation update, frame render orchestration |
| `src/input.rs` | WASD press/release state; consume accumulated raw mouse deltas |
| `src/camera.rs` | Yaw/pitch basis and horizontal movement directions |
| `src/math/` | Custom vector/matrix operations and plane intersections |
| `src/geometry/` | `Mesh { tris }` and owned-vertex `Triangle` |
| `src/loader/obj.rs` | Limited synchronous OBJ v/vt/f import |
| `src/loader/texture.rs` | Bounded image decode and immutable validated RGBA8 textures |
| `src/renderer/renderer.rs` | Clear/world setup and transform/cull/clip/project dispatch |
| `src/renderer/clipping.rs` | One-plane triangle clipping and attribute interpolation |
| `src/renderer/rasterizer.rs` | Coverage, depth, texture sample and RGBA writes |
| `src/renderer/lighting.rs` | Full-bright intensity with unused diffuse experiment |
| `src/tests.rs` | Headless behavior tests through the binary crate |

## Startup and frame sequence

Startup selects `DemoConfig::reference(".")`: `assets/reference/scene.obj`,
`assets/reference/orientation.png`, camera `(0,1.7,0)`, yaw/pitch zero and identity
world placement. `App::new(extent, &demo)` returns `Result<App,
StartupError>` and loads/validates both resources before constructing runtime
state. OBJ and texture errors retain their typed source; the host prints path,
cause and remedy and exits with status 1 before creating a window or capturing
the cursor. Paths resolve against the working directory; run from the root.
Local alternatives require explicit code-level paths, pose and world selection;
there is no fallback or CLI configuration system.

After App construction, startup creates an 800×600 logical-size native window,
checks the actual physical client size, and creates the pixels surface only when
drawable. Capture is attempted while focused and nonzero: Locked, then Confined
on error. Linux Wayland capture additionally requires the advertised relative
pointer protocol. The pointer is hidden and navigation activates only after a
successful grab. See the [capture and display evidence](features/core-engine/EVIDENCE/orchestration-integrations.md)
for headless review results and remaining native limitations.

The event loop uses `ControlFlow::Poll` while drawable, `Wait` during
suspension, and `WaitUntil` for bounded presentation recovery. Raw device motion and window keyboard
events update input; Escape press or close requests exit. On update, consumed
mouse motion changes orientation, then elapsed time controls movement. Redraw
clears and fills the CPU frame, followed by `pixels.render()`.

There is no fixed-step simulation or collision phase. Camera movement changes
camera position directly. No separate player, scene switching, editor state,
gameplay state, or runtime resource loading is active.

## Geometry-to-pixel flow

```mermaid
flowchart LR
    OBJ[OBJ positions / UV indices] --> Mesh[Flat owned triangles]
    Mesh --> World[Explicit App world matrix (reference identity)]
    World --> Cull[World face normal and backface test]
    Cull --> View[Camera rigid inverse]
    View --> Near[Inclusive configured near clip]
    Near --> Far[Inclusive configured far clip for every output]
    Far --> Project[Projection and perspective divide]
    Project --> Screen[Y flip and viewport mapping]
    Screen --> Clip[Four screen-edge clipping passes]
    Clip --> Raster[Pixel-center barycentric coverage]
    Raster --> Depth[Smaller projected depth wins]
    Depth --> Texture[Recover UV and sample texture]
    Texture --> Frame[Opaque RGBA write]
```

App clears buffers once and calls `render_mesh` with its configured world matrix
(identity for the reference). Every render entry receives explicit placement. The optional
`DemoConfig::legacy_world(theta)` constructs Rx(theta) * Rz(theta/2) * T(0,0,16)
for local meshes; theta is radians. Reference placement stays identity. App
clears frame/depth once and multiple mesh draws share retained depth.

Backfaces are rejected before view-space transformation. Near and far clipping can produce up to four outputs before projection.
Both planes interpolate ordinary UVs before perspective preparation and preserve
paired winding/attributes; signed distance >=0 is inside. Projected triangles accumulate in a temporary vector; each
then passes through four framebuffer planes using a temporary deque. There is
no sort despite `avg_z` and a sorting comment. The final raster stage scans each
clamped bounding box in row order and tests barycentric weights at `(x+0.5,y+0.5)`.

Coverage uses all three weights >=0, with no top-left ownership rule. Projected
area magnitude <1e-6 is rejected. Geometric screen clipping uses [0,width] × [0,height]. Integer raster sample
bounds remain width−1/height−1, with centers at x+0.5,y+0.5; this includes the
final row, column and pixel.

## Mathematical contracts

Sources: [vectors](../src/math/vec3.rs), [matrices](../src/math/mat4.rs),
[camera](../src/camera.rs).

| Concept | Implemented convention |
| --- | --- |
| Camera zero pose | Right +X, up +Y, look +Z |
| World units | No global physical-unit definition; speed 5 units/s, camera start eye y=1.7 |
| Vector storage | `Vec3 { x,y,z,w }`; default/new/point w=1, direction w=0 |
| Arithmetic | Operates on xyz and retains left/input w, including cross/normalize |
| Dot/length | xyz only; exact zero length returns unchanged vector |
| Matrix storage | Row-major `[f32;16]`, index row*4+column |
| Transform | Row vector times matrix; translation in row 3 |
| Composition | `p * (Rx * Rz * T)` for current world transform |
| Camera | Position plus yaw/pitch, no roll; point-at basis then rigid inverse |
| Angles | Rotation and camera radians; projection FOV degrees |
| Screen | X increases right, Y increases down after the explicit flip |
| Precision | f32 storage and ordinary pipeline math; view-plane clipping computes weighted intersection attributes in f64 before storing f32 |

For row-vector position p and matrix M:

```text
x' = x*M00 + y*M10 + z*M20 + w*M30
y' = x*M01 + y*M11 + z*M21 + w*M31
z' = x*M02 + y*M12 + z*M22 + w*M32
w' = x*M03 + y*M13 + z*M23 + w*M33
```

Camera look is `(-sin(yaw)*cos(pitch), sin(pitch), cos(yaw)*cos(pitch))`.
Positive yaw turns toward −X; positive pitch looks upward. Mouse rotation applies
negative dx/dy times sensitivity 0.0025. Forward discards look.y and normalizes;
right is `up × forward`. Pitch is clamped to ±1.5; no yaw wrapping occurs.

X rotation maps +Y toward +Z for positive angles; Z rotation maps +X toward +Y.
`matrix_point_at` computes normalized forward, removes forward's component from
up, normalizes the result, and forms right as up × forward. Its quick inverse
transposes the orthonormal basis and adjusts translation; it is not a general
matrix inverse for scaling/shear. Pitch limits avoid the active camera pointing
exactly parallel to its fixed up vector.

Projection uses vertical FOV 90°, aspect argument height/width, near 0.1, far 1000:

```text
f = 1 / tan(FOV_degrees * 0.5 / 180 * 3.14159)
x_clip = x_view * (height/width) * f
y_clip = y_view * f
z_clip = z_view * far/(far-near) - far*near/(far-near)
w_clip = z_view
z_depth = z_clip / w_clip
x_screen = (x_clip/w_clip + 1) * width/2
y_screen = (-y_clip/w_clip + 1) * height/2
```

`DemoConfig::reference()` selects vertical FOV 90°, near 0.1 and far 1000.
`Projection::new` validates finite FOV/aspect/planes, 0<FOV<180, positive aspect
and 0<near<far, finite matrix scales and reciprocal near, and endpoint depths
within 1e-5. App derives height/width from its internal Extent; invalid projection
returns StartupError::InvalidProjection. Near clipping reads the same validated
plane as the matrix. Every near output is clipped against the configured inclusive far plane before
projection. View-plane intersections assign z to the plane exactly and compute
weighted x/y/UV fields with f64 intermediates before rounding to f32 storage. This
prevents the reviewed long-edge cancellation/dropout cases; extreme-coordinate
exact-diagonal samples may still be excluded. No fragment-depth cutoff or clamp
substitutes for geometric clipping. Division of `Vec3` preserves its previous w;
saved w/UV attributes carry the perspective information through the remaining pipeline.

## Attributes, depth, and buffers

Before projection a triangle has ordinary u/v and UV.w=1. After projection it
has `(u/w_clip, v/w_clip, 1/w_clip)`. Screen clipping interpolates these values.
For barycentric weights b0/b1/b2, the rasterizer computes:

```text
depth = sum(bi * zi_after_divide)
u = sum(bi * ui_over_w) / sum(bi * reciprocal_wi)
v = sum(bi * vi_over_w) / sum(bi * reciprocal_wi)
```

Smaller depth wins; equal depth retains the first write. Depth initializes to
infinity. Geometric near/far clipping bounds the supported view region; small
f32 endpoint rounding may remain, without an artificial depth cutoff. Framebuffer layout is tightly packed RGBA8,
`(y*width+x)*4`. Depth layout is one f32 at `y*width+x`. Textures are decoded RGBA8
with row-major sampling; RGB is used and output alpha is forced to 255.

`Extent::default()` centrally selects the 800×600 internal render extent,
independent of physical presentation size. Its nonzero u32 dimensions have checked
pixel/RGBA counts within Rust single-slice limits. This validates representability,
not available allocation memory. `RenderTarget` validates exact frame/depth lengths;
`TextureView` validates exact RGBA texture storage. App constructs these borrowed
views once per frame, before clearing; draws reuse them without per-triangle layout
checks. `App::render(frame)` returns `Result<(), LayoutError>`; the host reports
invalid storage and exits unsuccessfully. App startup rejects nonfinite camera
and world components. Nonfinite raster attributes/depth/recovered UVs and invalid
perspective divisors cannot commit either color or depth.

The frame, depth, mesh, and texture survive between frames; transformed triangle
storage and clip temporaries do not. The projected list/deques and clip function's
classification vectors allocate during rendering. There is no explicit unsafe
code, custom memory arena, spatial acceleration structure, or retained render cache.

## Experimental files outside the active module tree

```mermaid
flowchart LR
    Editor[editor/: grid tools and bitmap UI] --> Level[level.rs: grid data and text persistence]
    Textures[scene.rs: PNG pack loading] --> Materials[Sorted named textures]
    Level --> Scene[Scene: one mesh per texture]
    Scene --> MeshRender[Existing render_mesh with identity world matrix]
    Materials --> Scene
```

This graph describes relationships in source, not a running feature. Cargo does
not compile these files through the current binary declarations.

The experiment uses a 16×16 array of cells, optional floor/wall texture indices,
fixed 2-unit tiles and 3-unit wall height, and a spawn cell. A text format stores
texture names. Generation produces flat floor quads and solid-block side/top
quads. The scene path clears once and draws texture batches with shared depth.
The editor has painting, undo/redo, texture selection, dirty state, and persistence
calls, but no connected preview/event lifecycle. No collision implementation is
present. Existing tests exercise only the active modules.

## Proposed boundaries for the agreed MVP

These are design guidance, not delivered systems or a prescribed framework:

```text
editor operations -> authoritative level data -> render geometry/material batches
                                      |
                                      +-> world support/solid/contact queries
input -> desired movement -> player state + collision/gravity -> camera eye pose
app -> editor/preview state, cursor lifecycle, timing, save/load, diagnostics
CPU renderer -> frame/depth -> pixels presentation
```

Level data should drive both visuals and collision. Keep grid occupancy out of
camera/input math, and keep collision decisions out of the rasterizer. A later
slope changes candidate surface/contact information and movement response; it
should not require replacing the rendering pipeline or rewriting editor event
handling. A small explicit world-query boundary can support that without a
general engine framework. Falling into holes/outside the map requires gravity and
an agreed recovery rule. The current 800×600 renderer remains the foundation,
with a 60 FPS target to validate on specified hardware.

## Current navigation, import, and asset contracts

The host owns `FrameClock` and passes `Duration` to `App::update`; the first
sample and samples after Suspended/Resumed reset are zero. Duration excludes
negative/nonfinite elapsed values; App caps each dt at 0.05 seconds, discards
excess and moves at 5 units/s. Opposite directions cancel through sequential
addition/subtraction; diagonals are not normalized (about 7.07 units/s with two
perpendicular keys). Mouse deltas accumulate until consumed once per update and
are independent of dt. The reference world matrix remains identity. Focus loss clears input and mouse deltas, discards inactive motion, requests
release/show and resets the host clock. Focus return alone stays inactive until
left-click capture succeeds. Held, inactive and synthetic presses require a real
release before a fresh active press; if a release was missed while away, one
extra press/release may be needed. Host focus events dispatch through the same
headless-tested state transitions. The host records Locked/Confined acknowledgement, checks actual Wayland relative-pointer
protocol availability before capture and reports probe/grab failures with visible
pointer and left-click retry. Linux X11 uses winit XI_RawMotion. A Linux-only direct
reference to already locked wayland-client 0.29.5 enables the safe registry query.
Inherited Wayland sockets are conservatively inactive because a separate display
cannot be verified; connection/registry query is synchronous and may add latency.
Advertised support does not prove observed edge-free motion. Release failure shows
the pointer and exits unsuccessfully; explicit exit best-effort releases. No native
capture, fallback, edge-traversal or display effects have been observed; these remain
CE-022 checks.
`SurfaceState` uses actual physical creation, resize and DPI recommendations
without resizing internal buffers. Zero size, explicit suspension and reported
minimization clear/release input, skip updates/redraw/presentation and wait. Restore
reconfigures only nonzero size, resets time and requires fresh capture. Presentation
uses `pixels::render_with`, nearest sampling and a centered fitted viewport with
black bars, including fractional downscaling. Fit rounds to physical pixels,
placing an odd residual in the bottom/right bar. Locked winit cannot report minimize on Wayland; actual minimize events, DPI
scaling and GPU output remain native checks.

The limited OBJ loader separates `load_obj(path)` filesystem opening from
`loader::obj::parse_obj(reader, path)` parsing. Both return `Result<Mesh, ObjError>`;
errors carry the resource path, a one-based record/read line where applicable,
and an I/O, invalid-record, empty-geometry or input-limit kind. I/O errors retain
the underlying standard error. Opening failures and empty geometry have no line.
For example, `OBJ scene.obj:7: UV index '0' must be positive and in range 1..=3`
identifies the field to correct; open/read errors identify the failing operation.

The supported UTF-8 subset is exactly three finite f32 xyz components per `v`,
exactly two finite f32 components per `vt`, and exactly three vertices per `f`.
Each face vertex must be `v/vt` or `v/vt/vn`. Position and UV indices must be
positive one-based integers referencing already defined records. Optional normal
indices must be positive usize integers, but are ignored and are not checked
against `vn` records; normals continue to come from geometry. Extra slash fields,
missing UVs/components, optional position w/third UV components, polygons,
relative/zero/overflowing/out-of-range indices, malformed/nonfinite attributes,
and meshes without faces are rejected. Finite zero-area triangles are accepted
and remain renderer no-ops. UVs are retained without clamping at import.

Blank lines, full/inline `#` comments and CRLF are supported; comments are removed
before field validation. Unknown records, including `vn`, object/group,
smoothing and MTL metadata, are ignored rather than interpreted. Input is limited
to 16 MiB (16,777,216 bytes, including comments), with at most one extra byte read
to detect overflow; this bounds text and derived geometry storage. No polygon
triangulation, material import, or general OBJ compatibility is promised. Any
syntax or read failure, including after valid faces, returns no mesh. App wraps OBJ failures in `StartupError`; the executable prints an actionable
diagnostic and exits unsuccessfully before native setup.

The active app loads one validated RGBA8 texture for every triangle; MTL files
and texture packs do not determine active materials. It uses CE-005's bounded
texture loader (16 MiB encoded input, dimensions at most 4096, 64 MiB RGBA,
128 MiB native decode/workspace budget where supported), with no downsampling.
The required reference files are included separately from ignored local artwork.

CE-003 now supplies separate original assets in
[`assets/reference/`](../assets/reference/README.md), under the repository MIT
license and CE-002 Q2 authorization. The 16-triangle OBJ and 32×32 nonuniform PNG
have documented hashes, bounds, pose and expected appearance. They can be used
directly from a source snapshot, or copied with
`bash scripts/setup-reference-assets.sh DESTINATION_DIRECTORY`; the script checks
identities and refuses conflicting bundle filenames. The reference tests parse,
decode, render and exercise isolated setup without local art or a native window.
CE-006 selects these assets for default startup after bounded OBJ/texture
validation. Headless construction and rendering checks cover the startup path;
see the [CE-006 evidence](features/core-engine/EVIDENCE/ce-006-startup.md) for
native results and limitations.

### Validated texture contract — CE-005

`loader::texture::load_texture(path)` opens a resource;
`decode_texture(reader, path)` supplies the same boundary for in-memory data and
deterministic I/O failure tests. Both return `Result<Texture, TextureError>`.
`Texture::from_rgba8(path, width, height, pixels)` validates synthetic or already
decoded storage. Dimensions must be nonzero and checked `usize(width) *
usize(height) * 4` must exactly match the byte length. Private fields and shared
accessors keep dimensions and pixels consistent for the lifetime of the texture.
The immutable Vec accessor fits the current renderer API without copying pixels.

Technical limits for this small synchronous importer are:

| Resource | Limit |
| --- | --- |
| Encoded input, including trailing bytes | 16 MiB (16,777,216 bytes) |
| Each image edge | 4096 pixels |
| Published RGBA8 storage | 64 MiB (67,108,864 bytes) |
| Native decoder output plus supported codec workspace | 128 MiB (134,217,728 bytes) |

Encoded reads stop after at most limit + 1 bytes, before decoding an oversized
resource. The locked image crate receives dimension/allocation limits before
decoder construction; its PNG decoder applies these while parsing the header.
Before allocating native pixel output, we check dimensions and RGBA byte counts,
reserve the decoder's native output byte count against the budget, and pass the
remaining budget to the codec. Codec workspace limits are best effort where the
locked codec does not enforce allocation accounting; these are not a universal
process-memory cap. Decoder headers, encoded bytes, native output and RGBA
conversion can coexist. High-precision images may exceed the native budget even
when their eventual RGBA8 storage would fit. Exactly 4096×4096 is permitted by
the RGBA validator, but codec workspace requirements can still reject decoding.

The format is detected from content, falling back to a recognized path extension
for formats without a detectable signature. Supported formats/conversions remain
those of the locked image crate. Conversion preserves source dimensions and uses
the existing RGBA8 conversion, without resizing, rewriting files or changing
point sampling. RGB images gain opaque alpha; RGBA alpha is retained in storage,
while rendering continues to force output alpha to 255. No experimental 256-pixel
downsampling rule applies.

Errors retain the resource path and distinguish open/read I/O (with source),
decode (with source), zero dimensions, byte-count overflow, resource limits and
storage mismatch. Display messages include corrective advice: check path/read
access, re-export a valid image, reduce its size, or supply the exact RGBA storage.
Every failure returns no texture. The App owns this validated value and propagates
texture loading errors to the executable boundary for diagnostic output and
unsuccessful exit. Default scene selection, complete atomic startup and native
startup acceptance are CE-006 responsibilities.

## Setup and verification

Run commands from the repository root. Cargo manages the single Rust 2024 binary.
The CE-001 environment used Rust/Cargo 1.95.0 on x86_64 Linux with rustfmt and
Clippy installed; this is an observed working toolchain, not a verified minimum
Rust version or a supported-platform decision. A native launch additionally
needs the included reference assets, a graphical session, and a usable graphics
backend for pixels. Clean-machine system prerequisites and the supported native
target remain to be exercised and agreed in the G1 tasks.

```bash
cargo test --locked
bash scripts/verify.sh
cargo run --locked
```

The verification script runs, in order:

1. `rustfmt --edition 2024 --check src/tests.rs src/relative_motion.rs` (the main test file and new probe module with inline tests).
2. `cargo test --locked --all-targets` (baseline, reference-asset, OBJ and texture regressions, plus subsequent task tests).
3. `cargo clippy --locked --all-targets -- -W clippy::approx_constant`.
4. `cargo check --locked --all-targets`.
5. `cargo build --locked` (debug build).

The script stops on failure. It does not check whole-project formatting or
require zero warnings. Existing unused variables and Clippy suggestions remain;
the approximate-PI lint is explicitly a warning to preserve projection behavior.
See the baseline evidence for actual results. Do not run a broad formatter or
change lint policy as part of a focused task.

The headless harness is `#[cfg(test)] mod tests` in `src/main.rs`. It tests vector
normalization/cross products, homogeneous translation, camera inverse/basis and
pitch, mouse consumption, clipping classifications and UV/reciprocal-w
interpolation, OBJ indices with `tests/fixtures/triangle.obj`, frame clearing,
depth draw order, degenerate rasterization, and a visible/empty full-pipeline
frame. It does not start a window or load local demo assets. The current harness has
106 tests and includes guarded last-row/column coverage, inclusive near/far
clipping, nonuniform perspective-texture and depth-order regressions, and
headless navigation/focus/capture/presentation/recovery state checks. These do
not establish native lifecycle effects or visual/performance acceptance. The
[integration evidence](features/core-engine/EVIDENCE/orchestration-integrations.md)
records the reviewed revision and checks.

## Native smoke procedure and limitations

With the included reference assets and a graphical session, launch `cargo run --locked`
from the root. Record source revision/dirty-state identity, asset hashes,
OS/session/backend, display scale, and actual observations:

1. Confirm the textured scene appears at the initial pose; inspect clipping,
   texture orientation, and occlusion while moving near geometry/screen edges.
2. Exercise WASD, opposite/diagonal keys, and mouse look/pitch limits.
3. Lose/regain focus with a movement key held and pending mouse motion; observe
   capture failure/return behavior and cursor visibility where reproducible.
4. Resize, change display scale, minimize, and restore; record surface behavior.
5. Exit through Escape; relaunch and exit through the native close control.

Record failures as failures. Current source implements the documented input,
capture, suspension, fitting and bounded presentation-recovery policies, but
headless checks do not prove native effects. Negative-asset launches should use
an isolated copy or working directory so local art stays untouched. Startup
asset errors exit with status 1 before native setup. CE-017 translates only
known locked-library panic messages at selected native call boundaries; the
default panic hook can still print details and unrelated panics propagate. Bounded host startup/presentation smoke runs are recorded in
[CE-006 evidence](features/core-engine/EVIDENCE/ce-006-startup.md) and the
[integrated native smoke](features/core-engine/EVIDENCE/integrated-native-smoke.md).
They establish process survival, with an observed registry cleanup warning,
not visual, lifecycle or performance acceptance. Full native acceptance and
the 800×600 60 FPS target still require separate evidence.

## Opt-in timing

Set `BELLA_TIMING_CAPTURE` to a new output directory before launching the release
binary. `BELLA_TIMING_SMOKE=1` selects1-second warmup and2-second live capture;
otherwise telemetry uses the approved10-second/60-second live window. Disabled
telemetry has no persistent sample vector or per-frame accounting. See
[CE-019 commands](features/core-engine/EVIDENCE/ce-019-frame-timing.md) for raw
rows, provenance, stage meanings and interruption rules. Live telemetry is
instrumentation only; comparable route work is CE-020. The integrated smoke and
owner initial-scene/Escape observation are in [native evidence](features/core-engine/EVIDENCE/ce-019-native-smoke.md).

Wayland capability probing is now isolated in a bounded private child process,
pinned to the running Linux executable. The parent retains no temporary registry
userdata. This avoids the locked binding's queue-teardown warning without unsafe
code or a dependency change; child outcomes and timeout/unlink cleanup are tested.

The approved camera route is available with `BELLA_TIMING_REPLAY=reference-v1`
together with a new `BELLA_TIMING_CAPTURE` directory. See
[replay commands](features/core-engine/EVIDENCE/ce-020-reference-replay.md).
Its native short check passed; three subsequent full captures were off-target
built-in-display diagnostics. [Performance evidence](features/core-engine/EVIDENCE/performance-baseline.md)
remains blocked, and no readiness gate is accepted. The owner stopped this run.
