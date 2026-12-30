# G1 decision record — CE-002

Recorded 2026-12-30. Status: **complete — owner decisions recorded**. No readiness gate passes.
Scope: PRD Q1–Q4, FR-01 through FR-04. See the [PRD](PRD.md),
[proposal alternatives](ARCHITECTURE.md), [plan](PLAN.md),
[task](TASKS/CE-002-g1-behavior-decisions.md), and
[review evidence](EVIDENCE/ce-002-review.md).

The project owner (requesting user) confirmed Q1–Q4 on 2026-12-30 in the
structured reply to the CE-002 decision questions in this task conversation.
Q1 selected Ubuntu and the current computer's hardware; Q2 approved new original
tracked reference assets; Q3 approved inclusive view-space clipping; Q4 approved
the lifecycle policy with central resolution configuration, relative FPS mouse
motion and graceful recoverable-error handling. The contracts below incorporate
those clarifications. They selected behavior contracts. CE-007–017 now implement their applicable
headless/runtime portions; native acceptance remains outstanding with CE-022.

## Owner decision register

| ID | Recorded owner choice | Rationale against proposal alternatives | Affected work |
| --- | --- | --- | --- |
| Q1 | Ubuntu on the current computer; concrete observed target below. Owner: project owner; confirmed 2026-12-30 in the decision reply. | One bounded native target per proposal §3/§7. Hardware selection does not assert tested portability, minimum requirements on other machines or measured performance. | Target-native evidence CE-014–017/022 and performance protocol/evidence CE-018/021. |
| Q2 | Approved new original tracked reference OBJ and nonuniform PNG, separate from local art. Owner: project owner; confirmed 2026-12-30 in the decision reply. | Exercises the actual import path without private art or external-bundle access requirements, per §3/§4.1. | CE-003 then CE-006 and dependent setup evidence; exact reference content/provenance delivered by CE-003. |
| Q3 | Approved inclusive view-space near/far clipping. Owner: project owner; confirmed 2026-12-30 in the decision reply. | Preserves visible crossing regions without whole-triangle popping, using the current clipper, per §3/§4.2. | CE-011 and dependent CE-012; boundary matrix below is the selected expectation. |
| Q4 | Approved lifecycle policy with owner clarifications incorporated below. Owner: project owner; confirmed 2026-12-30 in the decision reply. | Stable internal cost, aspect-preserving presentation and explicit input state, per §3/§4.3. Central internal extent defaults to 800×600; bounded recoverable-error handling replaces the earlier exit-on-every-returned-error draft. | CE-007/008 configuration, CE-014–017 lifecycle and dependent native acceptance. |

No owner-answer blocker remains for CE-002. Direct task dependencies and later
verification gates still apply. Q5–Q10 were resolved in the owner agreements
below. Their resolution does not pass G1/G2/G3 or replace required evidence.

## Q1 selected target and observed environment

The owner selected the current computer, rather than a separate minimum hardware
class. Read-only inspection on 2026-12-30 identified:

| Target component | Observed specification |
| --- | --- |
| OS/kernel | Ubuntu 26.04.1 LTS; Linux 7.0.0-48-generic x86_64. |
| Native session | Ubuntu GNOME, Wayland (`XDG_SESSION_TYPE=wayland`, `WAYLAND_DISPLAY=wayland-0`); XWayland display `:0` is also available. Native acceptance must record whether winit actually uses Wayland or XWayland. |
| CPU | 12th Gen Intel Core i7-1265U; 12 logical CPUs, 10 cores reported. |
| RAM | 32,782,798,848 bytes usable (about 30.5 GiB; nominal 32 GB class). |
| GPU/kernel driver | Intel Alder Lake-UP3 GT2 / Iris Xe, PCI 8086:46a8; i915 in use. |
| Graphics userspace | Mesa DRI and Vulkan drivers 26.0.8-1ubuntu0.3; Vulkan loader 1.4.341.0-1. |
| Primary display | DP-3, Dell P2723D, 2560×1440 at approximately 59.951 Hz, scale 1.0, logical position (0,0). |
| Built-in display | eDP-1, 1920×1080 at approximately 59.988 Hz, scale 1.0, logical position (340,1440). |
| Presentation backend route | Retain locked pixels 0.13.0 / wgpu 0.16.3 automatic adapter/backend selection on the Intel/Mesa stack. No backend override or dependency upgrade is selected. The actual chosen GPU/API must be recorded in native/performance evidence; installed Vulkan support alone does not prove that Vulkan was used. |

GNOME Mutter's current-state query supplies native refresh/scale values; xrandr
reports XWayland's slightly different rates (59.91/59.96 Hz). Use Mutter's values
for this Wayland desktop record. The sandbox could read PCI/environment data but
had no `/dev/dri` and could not initially query the display/session bus. Read-only
host display queries succeeded with escalation; no settings changed. No native
renderer or GPU backend was launched/validated by this task. This is a selected
target with observed specifications, not delivered support or a performance
claim. Later evidence must record the actual session, adapter, API, surface size,
scale and monitor used; a hardware/backend access failure blocks those checks.

## Q2 selected route and alternatives

With the recorded owner authorization, CE-003 created original reference content
separately from `assets/maps/room.obj`, `cube_texture.png`, MTLs and texture packs.
The small scene has visible textured surfaces and occlusion, plus a nonuniform
texture with identifiable orientation. CE-003 records authorship, permitted
distribution, file hashes, triangle count, dimensions, pose and expected image;
CE-006 wires root-relative `cargo run --locked` startup after validation. Keep
existing artwork untouched. The reference path is implemented; clean-machine
setup and native startup acceptance remain evidence items.

An owner-supplied external bundle was considered as an alternative: access permission,
version/hash, retrieval instructions and non-overwriting installation
would need to be recorded. Procedural-only startup avoids distribution issues but does not cover
OBJ/image ingestion; it cannot be the sole reference-path evidence. No asset is
created, copied, licensed or distributed by this decision-only task.

## Q3 selected boundary contract and test expectations

For supported finite geometry and validated `0 < near < far`, keep
`near <= z_view <= far`. Clip against near (+Z normal), then clip **each** near
output against far (−Z normal), before projection/division. Use the same near/far
configuration as the projection matrix; clipping semantics do not authorize an
unrelated change to current 0.1/1000 distances. Interpolate ordinary UVs at view-plane intersections, then prepare
u/w, v/w and 1/w for projection/screen clipping as today.

| Input at far plane, after near clipping | Selected outcome |
| --- | --- |
| All vertices below or exactly at far | Retain geometry; a nondegenerate triangle wholly on far is inside. |
| All vertices strictly beyond far | No output. |
| One strictly inside, two strictly outside | Retain the intersected triangle. |
| Two strictly inside, one strictly outside | Retain the intersected quad as two triangles. |
| On-plane vertex/edge with remaining vertices outside | Retain only the boundary intersection; zero-area results produce no fragments. Do not require a particular count of degenerate clip outputs. |
| Triangle spans both near and far | Apply both planes to all intermediate outputs; preserve surviving region and attributes. |

Classification uses signed distance >=0, without expanding the accepted region
by an arbitrary epsilon. Tests use exactly representable plane positions for
classification and a stated numeric tolerance for generated intersections and
projected depth (approximately 0 at near, 1 at far). Retain smaller-depth wins,
equal-depth first write and opaque point sampling. Test nondefault near/far,
crossing UV interpolation, on-plane geometry and out-of-range rejection in
CE-011/012; a fragment depth cutoff is not geometric clipping.

Projection-only far was considered and not selected: it leaves geometry beyond
far eligible, including depth >1.
Whole-triangle rejection discards visible crossing regions. Homogeneous frustum
clipping is broader pipeline work than this scoped correction. Neither is
selected here.

## Q4 selected lifecycle contract and test expectations

Internal rendering extent has one central validated setting, default 800×600,
shared by frame/depth allocation, projection and presentation. Keep it independent
of the physical window extent. A code-level configuration value is sufficient;
no configuration-file system, UI, dynamic resolution or general abstraction is
required. Alternate internal extents are for explicit future experimentation;
G1 performance evidence uses 800×600 unless separately agreed in CE-018.

Navigation requires focus, a nonzero drawable surface and confirmed capture.
Input clearing means held movement and queued mouse deltas become zero; inactive
raw motion is discarded. Keep demo speed, diagonal arithmetic, mouse sensitivity,
pitch limits and dt cap as recorded in the observed architecture.

| Event or condition | Selected outcome to test |
| --- | --- |
| Initial launch | Obtain actual physical client size. Defer pixels surface creation if either dimension is zero. Attempt capture only once focused and drawable: Locked, then Confined if Locked fails. Hide pointer and enable navigation only on success. Consume relative `DeviceEvent::MouseMotion` for continuous FPS rotation where the selected session/capture mode supports it; do not substitute absolute cursor positions or assume Confined guarantees unbounded relative motion. Native smoke must check edge traversal without rotation stopping; missing relative-motion support is a diagnosed inactive-navigation outcome. |
| Both capture modes fail | Remain inactive, pointer visible, clear input; report both causes plus left-click retry/Escape exit instructions. No automatic retry loop. |
| Focus lost | Immediately deactivate navigation, clear input, reset timing, request capture None and visible pointer. No navigation update while unfocused. |
| Focus regained | Stay inactive with visible pointer; do not automatically grab. Only a fresh left-button press while focused/drawable requests capture. The recapture click is consumed. Clear input/timing on successful recapture. |
| Keys across inactivity | Ignore synthetic movement presses and inactive presses. A key held across deactivation must be released and freshly pressed before moving; OS repeat must not reactivate it. Track release eligibility separately from movement flags; test synthetic focus events and repeated presses. |
| Nonzero resize or DPI change | Use the latest physical `Resized` size or `ScaleFactorChanged.new_inner_size`; duplicate events are safe. Resize presentation only; keep the configured internal RGBA/depth extent and projection unchanged (default 800×600). Request redraw after success. |
| Presentation fit | Fit the entire configured internal image into every supported nonzero surface with uniform nearest sampling, centered black bars and no cropping/stretching. Scale is `min(surface_width/internal_width, surface_height/internal_height)`, including fractional downscaling. Pixel rounding must remain bounded. At default internal extent: 1000×600 gives an 800×600 image with 100-pixel side bars; 400×300 fits the whole image at 0.5×. |
| Zero width or height / reported minimization | Clear input, deactivate, release capture/show pointer, suspend update/redraw/presentation, wait for events. Never create/resize a zero pixels surface. A queued redraw is harmless. Do not assume every session reports minimization identically; native evidence must record actual events. |
| Nonzero restore | Resize/create physical surface before drawing; clear input/reset clock; request redraw. Remain navigation-inactive until focused left-click capture succeeds. Paused time cannot produce a movement burst. |
| Capture release fails | Keep navigation inactive and request visible pointer; report the failure and exit with failure status after best-effort release. Do not advertise successful OS release from a requested effect alone. |
| Returned presentation Timeout | Drop that frame, keep validated resources, report a rate-limited diagnostic and schedule a later redraw. Do not retry recursively or busy-spin on the error. Use the bounded failure rule below. |
| Returned presentation Lost or Outdated | If drawable, reconfigure once using public `resize_surface` with the latest nonzero physical extent, then schedule a later redraw. If extent becomes zero, suspend instead. Reconfigure failure is unrecoverable. Use the bounded failure rule below. |
| Persistent recoverable presentation failures | Count failed redraw attempts (Timeout/Lost/Outdated); success resets the count. Schedule recovery redraws no sooner than 16 ms after failure, continuing to handle focus/resize/exit events. The third consecutive failed attempt exits with diagnostics; zero-size suspension pauses attempts and does not count as success. No device recreation is required. These bounds are the technical realization of the owner's graceful-recovery requirement. |
| Unrecoverable creation/resize/render error | OutOfMemory, adapter/device creation failure, invalid nonzero surface extent/limit, other unhandled returned errors, or failed/exhausted recovery: print operation, physical/internal extent, underlying error chain and corrective advice (check session/driver/backend and relaunch); best-effort release/show pointer and exit unsuccessfully. |
| Escape press / native close | Exit successfully from active, inactive or suspended states, with best-effort capture release and pointer visibility. These exit events take priority over navigation gating and recovery. Keep the Escape action localized so a later pause-menu task can replace it without altering input/camera math; do not build the pause menu now. |

Stretching distorts the reference image; integer-only presentation wastes space
and, with this locked default renderer, crops small windows. Dynamic internal
resolution changes projection/storage and baseline cost. Full-image fractional
fit therefore requires explicit presentation work in CE-016.
The locked pixels implementation already reconfigures and retries acquisition
once inside each render call. The recovery bounds above count calls returning
an error, not hidden acquisition attempts. Public surface resize provides bounded
Lost/Outdated reconfiguration; no application device recreation or universal
automatic recovery is promised. Native smoke on Q1's target
must still establish real capture, release, DPI/minimize and display behavior.
No policy here promises universal recovery, detection of every OS failure or
portability to untested sessions.

## Decision maintenance

The structured owner reply on 2026-12-30 is the agreement reference for each
resolved decision above. Later changes must record the revised owner choice and
update dependent criteria. Runtime/native results belong in their own evidence;
CE-002 completion does not claim those future checks have passed. Q5–Q10 are recorded in this document as subsequent owner agreements; their
contracts are linked below. Runtime implementation and acceptance are tracked
separately.

## Q5 release protocol — orchestration owner agreement

On 2026-12-30 the owner selected “Approve proposed protocol and tolerances”
in the structured orchestration reply. [CE-018 protocol](EVIDENCE/performance-protocol.md)
records the selected Ubuntu/Dell/Intel target, release 800×600 AutoVsync,
tracked reference workload and repeatable 20-second route, 10-second warmup,
three fresh 60-second runs, each p95 ≤17.17 ms and mean ≤16.84 ms, with strict
16.67 ms misses and CPU/presentation/tail results reported separately.
A shortfall blocks G2 pending explicit owner review. CE-018 is complete;
measurements, allocation profiles and G1 acceptance remain outstanding.

## Q6/Q7 raised terrain — owner agreement

On 2026-12-30 the owner first requested variable floor elevations or stacking,
then selected “A: independently raised floors, one floor per cell” and
“Approve these material, spawn and replacement rules”. The follow-up approved
“the proposed block-base rules”. [WORLD-CONTRACT.md](WORLD-CONTRACT.md) records
one-metre cells, 1–64 dimensions, floor/base heights in 0.5 m increments in
[−8,+8], solid terrain to −9 m, vertical risers and empty holes, 2.5 m blocks,
and equal floor/base height in shared cells. Block-only cells allow any valid
base. No stacked floors or slopes are selected. Stable case-sensitive material
keys, one exposed-floor feet XYZ/yaw spawn and atomic runtime replacement are
agreed; invalid drafts cannot preview. G2 point/surface validity remains distinct
from future G3 body clearance/support. CE-023 is complete as a decision contract;
G1 acceptance still blocks G2 runtime. Q8–Q10 are resolved below; G2/G3 runtime
work and their gate reviews remain outstanding.

## Q8 editor boundary — owner agreement

On 2026-12-30 the owner selected “Approve proposed tools, strokes and validity
rules”, “Approve proposed preview transitions” and “Approve proposed persistence
and dirty-state rules” in the structured orchestration replies.
[EDITOR-INTEGRATION.md](EDITOR-INTEGRATION.md) records the separate future feature:
scrollable map tools and raised terrain, one stroke per undo unit (100 units),
cancellation on interruption, invalid drafts excluded from save/preview,
explicit validated/captured preview entry, return on Escape/focus loss/minimize,
versioned local save/open, atomic same-directory replacement and Save/Discard/Cancel
for unsaved changes. No UI, file encoding or editor runtime is implemented here.
CE-024 is complete as a specification. Q9/Q10 and conditional G3 scope are resolved below; G3 implementation remains blocked on G2 acceptance.

## Q9/Q10 conditional walking — owner agreement

On 2026-12-30 the owner approved conditional G3 scope/movement, timing/contact/
gravity, and fall recovery/mode behavior in three structured replies.
[WALKING-CONTRACT.md](WALKING-CONTRACT.md) records the complete bounded envelope:
0.6×0.6×1.8 m body, eye 1.6 m, 4 m/s normalized immediate movement including
air steering, sliding and tied-corner stop, no jumping/steps/slopes; 120 Hz,
eight ticks maximum with excess whole ticks discarded, swept horizontal then
vertical motion, four horizontal contacts, 0.0001 m tolerance; gravity 20 m/s²,
24 m/s fall cap; recovery at feet Y≤−12 to revalidated current spawn, reset
state and retained capture, or inactive authoring on invalid destination.
CE-031 is a completed decision contract. G3 implementation still requires G2
owner acceptance in CE-030; scope approval is not gate acceptance.
