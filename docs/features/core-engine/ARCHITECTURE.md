# Bella foundation implementation proposal

Status: proposed for review; no implementation authorized or delivered by this
document. Prepared 2026-12-30 against the current working tree, based on the
[foundation readiness PRD](PRD.md). See also the [task plan](PLAN.md) and
[CE-001 baseline evidence](EVIDENCE/baseline.md).

## 1. Architectural recommendation

Keep the single Rust binary crate and the existing CPU rendering pipeline. Make
its inputs, ownership, errors, and runtime transitions explicit before adding
editor features. Establish a reproducible reference demo, fix and test rendering
boundaries, isolate native lifecycle effects, and measure release performance.
Then settle the world contract and editor integration requirements. Implement
walking only after its separate behavioral decisions are agreed.

The central boundary is:

```mermaid
flowchart TD
    Native[Native host: window, events, pixels] --> App[App: lifecycle and orchestration]
    App --> Input[Input state and navigation intent]
    Input --> Nav[Demo navigation / later player simulation]
    Nav --> Camera[Camera pose]
    Assets[Validated assets] --> Draws[Mesh, material, explicit transform]
    Camera --> Render[CPU renderer]
    Draws --> Render
    Render --> Frame[RGBA frame and shared depth]
    Frame --> Native
    Editor[Later editor commands] --> World[Validated world revision]
    World --> Draws
    World --> Queries[Later support and solid queries]
    Queries --> Nav
```

Solid lines describe the proposed responsibility flow, including later systems;
they do not imply those systems exist today. Authoring and contact rules remain
outside rasterization. The camera represents a view; it does not become the
owner of player velocity, collision, or recovery.

G1 comprises FR-01 through FR-06. G2 adds FR-07/08 and must precede editor
authoring implementation. G3 adds FR-09 and must precede acceptance of a playable
walking preview. Design and fixture preparation can proceed while gates are
open. This proposal passes none of those gates by itself.

## 2. Repository investigation and evidence

The inspected base HEAD is `c501b5e5467422af18c992bf141cf5d299c0b85f`.
There are substantial modified and untracked files, including docs, tests,
scripts, assets, and experimental modules. HEAD alone therefore cannot reproduce
this investigation. A reviewed source revision and identified asset set must be
established during implementation; do not reset, stage, or commit the entire
working tree to manufacture a baseline.

| Inspected area | Actual behavior | Design consequence |
| --- | --- | --- |
| `Cargo.toml`, `src/main.rs` | Rust 2024 binary; winit 0.28, pixels 0.13, image 0.25, rand 0.8; only active modules are declared | No dependency upgrade, framework, or workspace split is needed for readiness |
| `src/main.rs` | Polls updates; owns window/pixels; hides cursor even when grab fails; creation and presentation unwrap; lacks focus/resize handling | Introduce explicit native lifecycle policy and error reporting |
| `src/app.rs` | Owns mesh, decoded texture, camera, input, projection, depth, clock; hardcoded relative assets and initial pose | Separate validated setup from runtime state and inject elapsed time |
| `src/renderer/renderer.rs` | `render_screen` clears and adds +16 Z; `render_mesh` already takes a world matrix and draws without clearing | Move demo placement to the caller; reuse the mesh draw path |
| Same pipeline | Near plane is a literal 0.1; projection has a far value but no far clipping; bottom/right planes use height/width minus one | Share projection parameters and correct viewport geometry boundaries |
| Rasterizer and clipper | Pixel-center barycentric coverage, projected-z depth, perspective UV recovery; per-frame temporary allocations | Preserve conventions, add focused regression cases, profile before optimizing |
| `src/loader/obj.rs` | Panics on malformed input; silently takes only three polygon entries; ignores MTL | Return contextual errors and explicitly restrict the supported import subset |
| `src/input.rs`, `src/camera.rs` | WASD plus accumulated raw mouse motion; camera moves directly, variable dt capped at 0.05; diagonal speed is greater | Preserve demo navigation; future player behavior needs separate approval |
| `src/level.rs`, `src/scene.rs`, `src/editor/` | Not declared by the executable; therefore not compiled or covered by current tests | Evaluate selective reuse; do not connect all experiments as a foundation shortcut |

The current behavior and math are described in the existing
[observed architecture and contracts](../../architecture.md). That page now
consolidates startup/asset assumptions and verification guidance. The historical
architecture-overview, behavior/data, and technical-audit pages are absent after
reorganization; their disposition is recorded in the
[baseline document map](EVIDENCE/baseline.md). This feature-local proposal remains
separate from observed behavior and does not replace it.

Verification actually run for this proposal: `bash scripts/verify.sh`, using
Rust/Cargo 1.95.0, passed. All 13 headless tests passed; test-file rustfmt, Clippy,
compiler checks, and debug build passed. Clippy reported 20 warnings per target
(duplicates across targets); ordinary compilation reported three unused-variable
warnings. The script permits the legacy approximate-PI lint as a warning and
does not format-check the whole project. No native application run, fresh-clone
launch, release timing, allocation profile, or new behavior test was performed.

## 3. Important decisions and alternatives

The [CE-002 decision record](DECISIONS.md) records owner-selected Q1–Q4
contracts and [locked-API review evidence](EVIDENCE/ce-002-review.md). It controls
the target, reference asset route, far boundaries and lifecycle details below.
Q5–Q10 recommendations remain conditional; existing constants are not approval.
These decisions select future work, not delivered behavior. Pixels 0.13 defaults
to integer scaling with small-surface cropping, so selected full-image fractional
fit requires explicit presentation work.

| Decision | Recommended approach | Alternatives and trade-offs |
| --- | --- | --- |
| Project structure | Retain one binary, concrete structs and functions; extract responsibilities within existing modules | A library target helps external harnesses later but adds public API work now. Multiple crates/ECS improve large-team isolation at a cost unsupported by present scale |
| Reference assets | Small, original, distributable OBJ and nonuniform PNG under a dedicated reference directory, with provenance and explicit ignore exceptions | A documented external asset bundle can preserve existing art but needs access/version checks and setup. Procedural geometry/texture removes distribution issues but bypasses the OBJ/image startup path; useful for tests, insufficient as its only coverage |
| OBJ ingestion | Strict, validated triangular textured subset using the existing loader | A general importer supports more tools but expands dependencies and semantics. Handwritten polygon triangulation is substantially more scope than rejecting unsupported faces clearly |
| Far distance | Inclusive view-space near/far clipping from one projection configuration | Preserve no far rejection only if the owner explicitly chooses it and docs call far a projection parameter. Whole-triangle rejection causes boundary popping. Full homogeneous frustum clipping is more general but replaces more verified pipeline behavior |
| Viewport coverage | Clip geometric screen coordinates to [0,width] × [0,height]; clamp sample indices to width−1/height−1 | Removing screen clipping simplifies stages but exposes huge projected coordinates and changes clipping coverage/UV behavior. A full coverage-rule rewrite, including top-left ownership, is unnecessary for this defect |
| Resize/presentation | One central internal extent setting, default 800×600; resize only the physical surface; aspect-preserving nearest presentation with bars | Stretching is simpler but distorts the image. Integer-only scaling is crisp but wastes space in small windows. Dynamic internal resolution changes CPU cost, projection, and buffers and complicates baseline comparisons |
| Presentation errors | Skip zero-size presentation; otherwise use bounded recoverable handling and contextual exit on unrecoverable failure | Bounded Timeout/Lost/Outdated handling is selected in DECISIONS.md; general device recreation remains out of scope |
| G1 timing | Inject dt into deterministic navigation; retain the 0.05 cap and existing movement arithmetic | Fixed simulation now would change behavior before player requirements exist. Keep native wall-clock collection separate so fixed stepping can be added for G3 |
| Material identity | Later use stable logical keys resolved to validated runtime handles; explicit draw batches | Positional indices are cheap but unsafe across pack reorder/reload. Raw paths are easy to serialize but couple identity to asset layout. A general resource registry is premature |
| World source of truth | Conditional G2 recommendation: validated grid data driving both render geometry and contact queries | Mesh-only authority suits freeform geometry but makes editing and contact classification harder. Voxel volumes support stacking at greater memory/tool cost. Heightfields suit terrain but cannot directly describe arbitrary stacked interiors |
| G3 contacts | Conditional recommendation: kinematic player with swept axis-aligned bounds against grid-derived solids and support surfaces | Axis-by-axis discrete resolution is small but needs bounded substeps and can bias corner motion. Capsule/physics library supports broader shapes but adds integration and contact-policy work. Triangle-mesh contacts add complexity and tie gameplay to render tessellation |
| Performance work | Repeatable instrumentation first, then optimize measured bottlenecks | SIMD, workers, portals, cached meshes, or clip scratch buffers may help later; choosing them before evidence risks cost and correctness regressions without a meaningful gain |

Use the locked native stack for this work. No new runtime dependency is required
by the G1 design. Any later library choice needs a separate scoped assessment.

## 4. G1 implementation design

### 4.1 Startup, assets, and failures — FR-01

Introduce a small validated demo configuration: asset root, mesh path, texture
path, camera pose, explicit mesh world transform, internal extent, and projection
parameters. Keep the initial command `cargo run --locked` from the repository
root. It should select the reference demo by default after that route is agreed.
Optional explicit asset overrides can follow; no configuration-file framework
or general scene manager is required.

Place new reference files separately from existing local art, for example
`assets/reference/`. These paths are proposed, not existing assets. Record the
files' permitted distribution, provenance, hashes, triangle count, texture
dimensions, expected pose, and expected appearance. Narrow any `*.obj` ignore
exception to the approved fixture/reference directory. Never overwrite or
implicitly distribute `room.obj`, the local texture pack, or modified MTL files.

Restructure startup as load → validate → construct App → enter active runtime.
`App::new` should receive validated demo resources or return a startup error;
asset loading should not be hidden in an infallible constructor. Complete all
required loads before exposing a usable scene. An error names the resource,
operation, underlying cause, and corrective command/path; the host prints it
and exits unsuccessfully. Distinguish OBJ syntax/index errors from I/O errors
and image decode/dimension errors. Small enums implementing standard error
traits suffice; do not use panics as expected asset diagnostics.

Split OBJ parsing from file opening so parser tests accept text/readers. Specify
finite xyz positions, finite UVs, exactly triangular faces, positive one-based
in-range position/UV indices, and required UVs. Continue ignoring documented
metadata such as object/group/MTL records. Explicitly decide whether trailing
normal indices are accepted and ignored or rejected; test the selected subset.
Reject polygons, zero/negative/out-of-range indices, missing fields, malformed
numbers, unsupported face forms, and empty usable geometry with line context.
Remove comments before token checks so comments do not resemble extra vertices.
Never silently truncate faces or return a partially parsed successful mesh.

Validate nonzero texture dimensions, checked byte counts, finite imported
attributes, and supported allocation limits before constructing resources.
Document sensible maximum input/texture sizes during implementation; the current
experimental 256-pixel downsampling limit is not a product requirement.

### 4.2 Rendering and data contracts — FR-02/04

Keep transform → cull → view → near/far clip → project → screen clip → rasterize.
Retain opaque full-bright point-sampled appearance. Move the +16 Z translation
and demo rotation composition into App's demo setup; renderer entry points
receive a world matrix explicitly. Preserve the existing local demo pose during
that extraction. New world-space level geometry uses identity unless its caller
explicitly supplies placement. Clear frame/depth once before all draw batches.

Add a validated `ProjectionConfig` (illustrative name) containing vertical FOV
in degrees, aspect derived from internal extent, near, and far. Require finite
values, 0 < FOV < 180, and 0 < near < far. The same config constructs the matrix
and clip planes. Under the selected Q3 policy, clip at z=near with
normal +Z and z=far with normal −Z before division; on-plane points are inside.
Run every near output through far clipping, including splits. Interpolate source
UVs during view clipping and u/w, v/w, 1/w during screen clipping. Do not reject
an entire crossing triangle or just discard fragments with depth >1 as a
substitute for the agreed geometric behavior.

Fix bottom/right clipping plane locations to height/width, retaining pixel
centers (x+0.5,y+0.5) and bounded integer writes. A last-row/column test must call
the full projection/clipping path: testing `fill_triangle` alone misses this
defect. Retain all-edge-inclusive barycentrics and first-write equal-depth
behavior for now; a future shared-edge rule needs separate visual evidence.

Bundle related arguments at validated boundaries, without creating a renderer
trait hierarchy:

| Proposed value | Ownership and invariant |
| --- | --- |
| Render extent | App owns centrally configured nonzero internal size, default 800×600; checked usize pixel and RGBA counts |
| Frame target | Borrows pixels RGBA storage and App depth storage mutably for one render; exact lengths are checked before entering inner loops |
| Texture view | Borrows validated RGBA data and nonzero dimensions; immutable while drawing |
| View/projection | Derived from camera pose and validated config; shared across draws in a frame |
| Mesh draw | Borrows mesh and texture with explicit world matrix; no grid, player, filesystem, or native-window dependency |

Public loading/configuration boundaries return errors; internal hot paths may
trust validated dimensions/finite inputs with debug assertions. Zero-size native
surfaces are handled by the host and never become zero-size render targets.
Explicitly reject invalid data rather than promising arbitrary NaN/infinite or
unbounded geometry. Finite but zero-area triangles remain safe no-ops; reject
invalid perspective denominators before dividing/writing depth if they reach
the raster boundary. Do not add a numerical tolerance everywhere without tests
showing which boundary requires it.

Preserve and test these conventions during extraction:

- +X right, +Y up, zero camera look +Z; screen Y downward after explicit flip.
- Matrices store row-major values; transforms apply row vectors p*M;
  composition p*(Rx*Rz*T) rotates X, rotates Z, then translates.
- Points have w=1, directions w=0. Existing vector operators retain the left
  operand's w, including subtraction/cross/normalization; they are not a typed
  affine algebra. Add explicit point/direction constructors for new call sites
  and test translation immunity. A full Point/Direction type split can follow
  if misuse warrants migration; do not silently change existing operators.
- Camera angles/rotations use radians; projection FOV uses degrees. The rigid
  camera inverse assumes an orthonormal basis and is not a general inverse.
- Depth is interpolated post-divide z; smaller wins, equality keeps the first
  write, clear is infinity. With clipping, supported near/far project to roughly
  0/1; floating-point boundary tests need stated tolerances.
- Perspective attributes are u/w, v/w, 1/w after projection, recovered per
  fragment. Texture UVs clamp, sampling truncates to integer texels, texture alpha
  is ignored, and written frame alpha is 255.
- RGBA is row-major `(y*width+x)*4`; depth is one f32 per pixel. Buffers persist
  across frames. A frame clears both exactly once, including empty scenes.

### 4.3 Native lifecycle and input — FR-03/04

Keep window/pixels ownership in `main.rs`; add a small native host helper module
only if the event code becomes unwieldy. App owns testable lifecycle/navigation
state. Reduce native events to application actions and execute OS effects in
the host. Return capture success/failure to state rather than treating an
attempt as success. This is a small state machine, not a generalized event bus.

Use one central validated internal extent (default 800×600), independent of
physical window size; no configuration system or runtime resolution controls are
required. Consume relative device motion for continuous FPS look where supported.
Track focus, nonzero surface extent, capture state, and navigation activation
separately. A focused window is not sufficient permission to accept raw motion.

| Transition | Selected Q4 behavior (details in DECISIONS.md) |
| --- | --- |
| Initial focused launch | Wait for nonzero physical extent, then attempt Locked then Confined capture; hide pointer only on success; activate navigation only after successful capture |
| Focus lost | Clear held keys and pending deltas, deactivate navigation, release capture and show pointer; stop simulation |
| Focus regained | Remain inactive with visible pointer until a deliberate click reacquires capture; do not synthesize held keys |
| Capture fails | Leave pointer visible and movement/look inactive; report supported retry/exit instructions; click can retry |
| Resize/DPI change | Use latest physical client size for surface resize; preserve configured internal frame/depth/projection (default 800×600) |
| Minimize/zero extent | Clear input, suspend update/redraw/presentation and wait for events; do not create/resize a zero surface |
| Restore | Resize surface to nonzero physical extent, reset timing/input, request redraw; explicit recapture if navigation was deactivated |
| Resize or render failure | Bounded Timeout/Lost/Outdated recovery per DECISIONS.md; contextual exit on other errors, failed reconfiguration or three consecutive failed redraw attempts |
| Escape/native close | Exit the demo even when inactive; later editor preview uses its own agreed return action |

Handle both resize and scale-factor events, including rapid successive changes.
Initialize the presentation surface using actual physical size rather than
assuming the logical window size is physical pixels. Verify aspect-preserving
nearest scaling behavior against the locked pixels implementation; if its
defaults do not meet the policy, configure the presentation transform explicitly.
Later editor pointer coordinates must use the inverse of that transform, reject
bar regions, and account for physical/logical DPI conversion.

Collect wall-clock elapsed time in the host and pass it into a deterministic
App navigation update. Retain speed 5 units/s, sensitivity 0.0025, pitch ±1.5,
horizontal WASD, independent directional contributions, and dt cap 0.05 for G1.
Reset the clock on suspend/restore so paused time does not produce a movement
burst. Discard raw device motion whenever inactive, not merely during rendering.
After focus loss, a key already down must be released before a new press can
activate it; filter synthetic/repeated activation as needed in the locked event
API. Test this event sequence explicitly. Do not normalize diagonals or add
gravity as incidental lifecycle fixes.

### 4.4 Verification and documentation — FR-05

Retain the headless binary-module harness and `bash scripts/verify.sh`. Add tests
with each changed behavior, using tiny fixtures and selected pixel assertions
instead of machine-specific screenshots or FPS assertions.

| Regression group | Required cases and evidence |
| --- | --- |
| Startup/import | Valid reference load; missing/unreadable OBJ/PNG; corrupt texture; malformed record; each unsupported face/index form; nonfinite numbers; empty mesh; no partial success |
| Dimensions | Zero/overflowing extents, wrong frame/depth/texture lengths, valid 1×1 and small targets; validation occurs before inner loops |
| Full rendering | Cover all final row/column samples through pipeline; sentinel slices detect adjacent writes; each screen edge and near crossing; degenerate triangle; empty-scene clear |
| Depth/far | Distinct depths in either draw order; equal-depth first write; geometry inside/on/outside far and straddling it; nondefault near/far proves config is shared |
| Perspective UV | A nonuniform multi-texel texture with varying w; independently calculate selected pixel UV/texel expectations; repeat with near and screen clipping so missing interpolation/division fails |
| Math/placement | Explicit demo transform equivalence; identity world placement; composition order, rotations, projection depths, point/direction translation, camera rigid inverse |
| Input/timing | Press/release; opposite and diagonal movement; zero/normal/capped dt; focus loss while held; queued motion discarded; fresh-input rule; capture failure, suspend and restore actions |
| Native smoke | Real focus/capture, resize, DPI, minimize/restore, texture/depth appearance, Escape and close on the selected supported platform |

Native effects cannot be proven by headless transition tests. Record OS/session,
graphics backend, tested display scaling and window sizes, exact revision/assets,
and observed results. Retest close separately from Escape. Include a negative
asset launch. A native smoke failure blocks the relevant criterion.

Update the [observed architecture and verification guide](../../architecture.md)
when implementation changes. Keep this proposal separate from current behavior.
Use the [README](../../../README.md), [repository guidance](../../../AGENTS.md),
and [task plan](PLAN.md) for navigation. CE-001 reconciles historical references
without restoring absent indexes or empty core-demo/editor specifications.
Record toolchain and target prerequisites after a clean setup is actually
exercised; edition compatibility alone is not a verified MSRV. Keep known
format/lint debt explicit; broad cleanup and CI remain separate work.

### 4.5 Performance baseline — FR-06

Add opt-in timing collection around update, CPU render (including clear),
presentation call, and the complete redraw-to-redraw interval. Use monotonic
timers and buffered samples; emit a summary/data file after capture, not a print
per frame. Record input triangles, submitted/post-clip triangles, scene bounds,
texture memory, internal/surface sizes, build/toolchain, source revision, asset
hashes, OS/CPU/GPU/backend, display refresh and presentation settings.

Recommended protocol for agreement under Q1/Q5: release build, a fixed reference
camera route with recorded poses, 10 seconds warmup, then three 60-second runs.
Report sample count, median, p95, p99, maximum, and fraction exceeding 16.67 ms,
with run-to-run variation. Add one larger agreed grid scene when its contract is
settled; do not call a tiny reference scene representative of all future levels.
A headless CPU pass helps separate raster cost from native cadence but cannot
establish presented FPS.

Suggested acceptance proposal: p95 redraw interval ≤16.67 ms across each target
run with p99/over-budget counts disclosed. The owner must decide whether this
statistic, duration, hardware, and tolerance fit the intended experience; timer
noise and a 60 Hz presentation cadence may require an agreed tolerance. CPU time
and time inside `pixels.render()` do not directly measure GPU completion or
display scanout. Label them accurately and report pacing separately.

Take a controlled allocation/CPU profile separately from timing runs; profiling
overhead must not contaminate the reference claim. Temporary projected lists,
clip classification vectors/deques, and large raster bounding boxes are plausible
costs, not measured bottlenecks. Optimize one measured cause per follow-up change
and rerun correctness plus the same baseline. Keep telemetry disabled during
normal navigation unless requested.

Baseline measurement is mandatory for G1. Achieving 60 FPS everywhere is not.
If the agreed target misses its budget, record the shortfall and obtain the
explicit decision whether it blocks G2; silence is not a waiver. No performance
claim or gate pass is supported by today's debug verification.

## 5. G2: world contract and editor boundary

### 5.1 Settle requirements before committing representation — FR-07

The grid approach below is conditional on agreeing single-floor rooms and solid
blocks. If multiple elevations, ceilings, stacking, or other geometry are needed
initially, revisit the representation before implementing it. Do not promote the
experiment's 16×16 dimensions, 2-unit tiles, 3-unit walls, or text format by
default.

Recommended contract proposal: +Y is vertical, grid columns map to +X and rows
to +Z, origin and cell size are explicit, floor surface and block height are
explicit level parameters, and materials use stable logical identities. Floor
presence and solid occupancy are separate. An absent floor supplies no support;
out-of-bounds space supplies neither floor nor an invisible wall. A wall block
occupies its defined volume even if the underlying floor flag is absent. Decide
whether that combination is legal and how its top is treated before acceptance.

For discussion, use this small contract example, independent of production map
dimensions:

```text
          x ->
z = 0     B B B B B
z = 1     B S F F B
z = 2     B F . F B
z = 3     B F F F .

B = solid block, F = supported floor, . = empty space
S = supported floor plus starting pose
```

Give the fixture an explicit origin O, chosen cell size s, floor elevation h and
block height H after Q6. Cell (x,z) spans [Ox+x*s, Ox+(x+1)*s] and
[Oz+z*s, Oz+(z+1)*s], with a documented half-open ownership convention for
coordinate lookup at shared boundaries. Contact with physical faces has its own
defined tolerance. Spawn is a feet position plus yaw, proposed at the center of
S; the renderer camera uses feet + agreed eye offset. Both the hole at (2,2)
and opening at (4,3) allow a path into unsupported space. Material keys such as
`reference/floor` and `reference/wall` are distinct from texture-array order.
Render this example through validated geometry batches and the active renderer
at identity placement; check winding, UVs, world extents, and empty-space gaps.

Recommended missing-reference policy: loading/preview rejects unknown material
keys and invalid spawn with context; an editor may display an explicitly invalid
draft, but may not silently substitute material zero or call it playable.
G2 spawn validation covers bounds, floor/solid classification and finite pose;
G3 adds body clearance, support footprint and eye-height constraints once those
are agreed. A start near a corner can pass cell checks and still fail body checks.

### 5.2 Runtime data and consistency

After requirements agreement, introduce the minimum validated level value and
a conversion to explicit material batches. Resolve stable material keys to
runtime handles once per resource set. A batch contains its own material handle;
do not zip independent mesh/texture arrays and silently truncate mismatches.
The renderer still consumes meshes/textures/transforms, not level cells.

Build candidate level/resources and derived geometry before replacing the live
world. Publish a coherent revision at an update/frame boundary. On failure,
retain the previous usable revision and report the error. Reset transient input,
camera/player mode state and later contact caches as part of a successful world
replacement, with an explicit valid starting pose. Do not let new visuals use
old contact data or let material reorder change existing cells' meaning.

The authoritative level drives both geometry generation and later solid/support
queries using the same origin, scale, heights and revision. Initially rebuilding
small levels in full is easier to validate than incremental invalidation;
introduce chunking only when measured rebuild latency warrants it. No general
scene graph, asynchronous resource manager, or production serializer is required
for this proof. Persistence/versioning belongs to the editor feature contract.

### 5.3 Editor integration and experiment reuse — FR-08

App owns mode transitions; editor tools own authored changes; world validation
owns valid runtime snapshots; renderer owns pixels. The editor specification
must agree its tools, draft validity, persistence guarantees, undo granularity,
dirty-state exit behavior, and authoring/preview actions before integration.
Recommend command batches applied to a draft, followed by validation and one
runtime revision publication at the next frame boundary. A failed playable
validation retains the draft and diagnostics while withholding preview entry.

Authoring uses a visible free pointer and UI coordinates. Preview requests
capture, clears input, resets timing, and creates state from a validated spawn;
failure leaves authoring usable. Returning to authoring clears preview motion
and releases capture. Focus loss uses the same lifecycle clear/release policy;
it must also finish or cancel an in-progress paint stroke according to the
editor's agreed undo semantics. The action for leaving preview must be specified
separately from demo Escape-to-exit. Do not implement prototype Tab/Escape text
as accepted controls.

| Experiment | Useful ideas | Required evaluation before reuse |
| --- | --- | --- |
| `level.rs` | Validation, quad generation, deterministic encoding, draft snapshots | Fixed dimensions/scale/heights, positional materials, spawn eye/feet conflation, world conventions; separate persistence from geometry and agree format requirements first |
| `scene.rs` | Clear once, draw material batches with shared depth | Parallel vector zip can omit unmatched content; recursive whole-pack loading, path identities and silent nearest downsampling need requirements and bounds |
| `editor/mod.rs` | Stroke grouping, undo/redo snapshots, dirty state | Currently uncompiled; missing event/preview integration; fixed grid begins y=120 and extends to 632, status begins y=648, palette/buttons extend beyond x=800; redesign and test 800×600 layout and scaled pointer mapping |
| `editor/ui.rs` | Simple CPU drawing primitives | Buffer safety, clipping, text legibility, coordinate mapping, and low-resolution usability need compilation and tests |

Do not equate a successful compilation after adding module declarations with
feature readiness. Selectively port useful code with deterministic tests and a
native usability check. No experiment currently provides collision or a
working walking preview.

## 6. G3: future walking preview design

This section reserves responsibilities and alternatives; it does not expand G1
into a gameplay implementation. Resolve Q9/Q10 before choosing numeric movement
parameters or final contact algorithms.

Proposed flow: input → movement intent → player simulation against world queries
→ feet pose/velocity/grounded state → camera eye pose → renderer. Store player
state separately from camera yaw/pitch; demo free navigation remains a distinct
controller. World queries expose candidate solid bounds and support surfaces,
including face normals/heights where appropriate; they do not own gravity or
recovery rules. Keep the initial query interface concrete and small. Introduce
a trait only when a second implementation or a useful testing seam needs it.

Recommend fixed-step player simulation with a bounded accumulator, explicit
maximum catch-up count, and a documented excess-time policy. This gives contact
tests a repeatable displacement envelope; interpolation is optional if needed
visually. Retain variable-step demo movement. Alternative bounded variable-step
movement can work with swept contacts, but frame-to-frame behavior and timing
extremes need equally explicit guarantees. Neither fixed steps nor substeps alone
prove that thin walls cannot be crossed.

For grid-aligned blocks, swept player AABB contacts are a reasonable first
candidate: gather cells intersecting the swept body bounds; find earliest contact;
advance and remove inward velocity/displacement to slide; iterate with a bounded
contact count. Specify corner ties, support footprint, contact tolerance, and
what happens when iteration is exhausted. Support floor surfaces separately so
holes and outer edges remain open. Gravity continues when unsupported; body
dimensions, timestep and max speed jointly define the supported envelope. Prove
the selected algorithm against maximum displacement instead of assuming cell
adjacency prevents tunneling.

Agree player width/height, eye offset, acceleration/speed, diagonal normalization,
wall sliding, landing/step behavior and jump scope first. Agree whether recovery
uses a fall plane, timeout or another trigger and whether it returns to spawn or
a checkpoint. Suggested recovery implementation validates the destination again,
resets body velocity/contact state and transient input, and reports an unusable
destination by returning to authoring rather than looping forever. Trigger,
destination and fallback are proposals requiring acceptance.

Deterministic G3 tests cover wall approach, diagonal corners, maximum speed/dt,
supported standing, gap/edge loss of support, gravity, landing, repeated recovery,
invalid spawn/body clearance, and world replacement. A native walkthrough must
confirm visible surfaces and contacts agree for the same world revision.

Future slopes would extend authored surface descriptions, geometry generation,
support normals/height queries and grounded movement response. They should not
change framebuffer code, cursor capture or editor event routing. The proposed
AABB/block collision path would need slope-capable narrow-phase work; this
boundary makes that work local but does not claim slopes are already supported.

## 7. Delivery sequence and completion evidence

Each row is a focused future change or small reviewable group. Preserve existing
unrelated work and add regressions with the behavior they protect.

| Order | Work and likely files | Dependency and exit evidence |
| --- | --- | --- |
| 0 | Agree G1 decisions; identify source/asset baseline; fix doc references and prerequisites | Owner chooses target, asset route, far/lifecycle policy and measurement protocol; baseline is reproducible beyond this dirty checkout |
| 1 | Reference assets and provenance; loader parsing/errors; validated App construction | FR-01 negative/positive tests, clean-checkout setup and reference launch; no local artwork overwritten |
| 2 | Renderer config/target boundaries, explicit world placement, coverage and approved far policy; math/render regressions | FR-02/04 tests plus reference visual comparison; preserve established UV/depth/appearance conventions |
| 3 | Host lifecycle actions, input reset/activation, injected dt, physical surface resize | FR-03 transition tests plus selected-platform capture/focus/DPI/minimize/restore and exit smoke checks |
| 4 | Opt-in timing/profile capture and baseline report | FR-06 agreed release protocol and results; explicit shortfall disposition; FR-05 full verification and docs review; owner reviews G1 evidence |
| 5 | Agree world/editor specification, create small contract fixture and validated material batches | G1 plus Q6–Q8 resolved; fixture renders correctly; prototype reuse assessment; owner reviews G2 evidence before authoring integration |
| 6 | Separate editor feature work and later player/contact implementation | Editor tools/save/load/undo follow their feature spec; G3 requires Q9/Q10, contact/recovery tests and native playable walkthrough |

Keep metrics instrumentation narrow enough that steps 2/3 need not wait on
benchmark tooling. A preliminary release capture after step 1 can help compare
later refactors; final G1 evidence uses the corrected behavior and agreed scene.

For each requirement record: criterion, selected decision, exact source revision,
asset hashes, commands, automated result, native result where required,
performance artifact where required, warnings, limitations, and unresolved
blockers. A failing criterion keeps its gate open. G1/G2/G3 completion requires
owner review of evidence, not merely merged code or an architecture document.

## 8. Decisions still needed before dependent implementation

| PRD question | Proposed starting point | What remains to agree / blocked work |
| --- | --- | --- |
| Q1: target — resolved | Current Ubuntu computer; observed hardware/session/display and automatic locked backend route in DECISIONS.md | Actual native/backend and setup evidence remains required |
| Q2: assets — resolved | Approved new original reference OBJ/PNG, tracked separately with provenance | CE-003 delivery and reproducible startup evidence remain required |
| Q3: far — resolved | Inclusive view-space clipping with crossing/on-plane expectations in DECISIONS.md | CE-011 implementation/tests remain required |
| Q4: lifecycle — resolved | Central internal extent default 800×600; nearest full-image fit, capture/reset/suspend and bounded recovery/exit in DECISIONS.md | CE-014–017 implementation and native acceptance remain required |
| Q5: performance | Fixed route, warmup, three timed release runs, distribution and 16.67 ms comparison | Scene scale, target, statistic/tolerance and whether shortfall blocks G2 |
| Q6: world | Grid rooms, explicit origin/scale, one floor elevation and fixed block height if sufficient | Initial dimensions, heights, ceilings/stacking, legality of wall/floor combinations; representation selection |
| Q7: references/start | Stable materials; reject invalid runtime references/spawn | Draft error policy, spawn orientation/support and replacement invariants |
| Q8: editor | Draft commands publish coherent revisions; authoring/preview are explicit modes | Tools, format/save guarantees, undo and exit behavior, preview/return controls |
| Q9: player | Separate kinematic body and fixed-step simulation candidate | Body/contact/movement parameters, diagonals, jumping and timing envelope |
| Q10: recovery | Validate destination and clear velocity/input on recovery | Trigger, destination and invalid-destination behavior |

These decisions can be reviewed in stages. Q6–Q10 do not prevent G1 reliability
work once its own decisions are agreed; G3 collision is not a prerequisite for
G2 editor tools. No production editor, persistence format, physics dependency,
GPU renderer migration, threading scheme, lighting upgrade, or broad formatting
change is included in the foundational implementation proposed here.
