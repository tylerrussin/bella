# Bella foundation readiness PRD

Status: requirements baseline; historical discovery snapshot dated 2026-12-30.
The “Current project state” table below is the pre-integration snapshot, not a
claim about current source. Delivery and remaining evidence are summarized in
[documentation reconciliation](EVIDENCE/documentation-reconciliation.md).

Purpose: establish the minimum reliable, understandable foundation needed before
building the in-app level editor and subsequent gameplay features. This document
defines outcomes and readiness evidence; it does not authorize implementation or
approve an architecture, library, algorithm, or file format.

Sources: [observed architecture and current contracts](../../architecture.md)
and user decisions recorded during discovery. The historical technical audit and
architecture-overview pages are absent after reorganization; the
[CE-001 baseline and document map](EVIDENCE/baseline.md) records their disposition
and current verification. The [architecture proposal](ARCHITECTURE.md) and
[task plan](PLAN.md) describe future work. Acceptance criteria are requirements,
not functionality already delivered.

## Problem and desired outcome

Bella's CPU renderer is the foundation of an original retro FPS. It already
renders textured geometry and supports camera navigation, but a new developer
cannot yet reproduce the running demo from tracked content alone. Rendering
boundary defects, implicit coordinate assumptions, unhandled window/input
transitions, and unmeasured performance make feature changes difficult to assess.

Building an editor on these uncertainties would mix foundation repairs with
authoring features. The readiness effort should make the existing demo
reproducible, its behavior explicit, and future changes verifiable. It should
preserve the working renderer and existing useful module boundaries.

Success means a contributor can set up the project, reproduce its reference
behavior, change one responsibility, and demonstrate that unrelated behavior
still works. An editor developer should know which runtime capabilities and
world conventions can be relied on before implementing authoring tools.

## Current project state (historical discovery snapshot)

| Area | Observed state | Readiness consequence |
| --- | --- | --- |
| Build and organization | One Rust 2024 Cargo binary; explicit app, input, camera, geometry, loader, math, and renderer modules | Useful starting structure; no demonstrated need for a framework or crate split |
| Rendering | CPU transforms, backface culling, near/screen clipping, perspective-correct UV setup, opaque depth testing, GPU-backed frame presentation | Preserve and verify this foundation |
| Confirmed rendering defects | Final framebuffer row/column remain unrendered; configured far distance does not reject geometry | Correct screen coverage; decide far-distance semantics and test the selected behavior |
| Startup | Hardcoded relative scene/texture paths; required scene is ignored and texture untracked; asset failures panic | Establish reproducible setup and understandable failure behavior |
| Navigation | WASD and mouse look; camera position changes directly; variable elapsed time capped at 0.05 seconds; diagonal movement is faster | Existing demo behavior must be recorded; player behavior remains a separate decision |
| Lifecycle | No explicit focus-loss, resize, DPI-change, or presentation-recovery policy | Define supported behavior before editor interaction depends on it |
| World/gameplay | One active mesh and texture; implicit +16 Z scene translation; no player collision, gravity, or recovery | Establish world conventions before editor work; gameplay remains a later gate |
| Editor experiments | Local scene/level/editor files are outside the active module tree and tests | Do not count prototype UI, persistence, or preview instructions as delivered features |
| Verification | Audit recorded 13 passing tests and a passing verification script with existing warnings | Retain the baseline and add focused coverage for foundation behavior |
| Performance | No representative release frame-time baseline or allocation profile | Measure before selecting optimizations or claiming the 60 FPS target |

The historical baseline evidence (CE-001) describes the earlier dirty source
state. The integrated foundation now includes CE-001–018 implementation scope,
but G1/G2/G3 readiness is not accepted. Current delivered behavior and remaining
native/performance evidence are recorded in the [observed architecture](../../architecture.md)
and [integration evidence](EVIDENCE/orchestration-integrations.md).

## Agreed direction and boundaries

- Retain the CPU-rendered identity and existing renderer as the foundation.
- The intended first level workflow is an editor inside Bella.
- MVP geometry is mostly grid-aligned rooms and solid wall blocks.
- MVP play requires walking and collision. Empty floor cells and map edges allow
  falling, with gravity and recovery.
- Slopes are outside MVP scope; future additions should have clear responsibility
  boundaries rather than require changes across unrelated systems.
- The initial rendering target is 800×600 at 60 FPS.
- Disconnected editor/level files are experiments whose reuse must be evaluated.

The requirements below are proposed readiness requirements. They do not convert
the experiments' 16×16 grid, tile size, wall height, persistence format, controls,
or UI layout into approved product decisions.

## Readiness gates and dependencies

| Gate | Must be complete before | Required outcome |
| --- | --- | --- |
| G1: dependable demo | New product feature implementation begins, including editor tools | Reproducible startup, defined runtime behavior, corrected rendering coverage, documented contracts, regression checks, and an initial performance baseline: FR-01 through FR-06 |
| G2: editor foundation | Implementing authoring operations and editor integration | G1 plus agreed editor-facing world/material/spawn requirements and responsibility boundaries: FR-07 and FR-08 |
| G3: playable walking preview | Calling an editor preview a playable MVP | G2 plus agreed and verified walking, collision, gravity, and recovery behavior: FR-09 |

Specification, test-fixture preparation, and decision gathering may proceed while
a gate is open. A missing system blocks the work that depends on it; collision
does not need to be implemented merely to begin editor UI/authoring work after
G2. Full editor save/load, tools, and gameplay remain separate feature work.

Readiness requires evidence for every applicable criterion. A requirement is not
complete because a document exists or because an experimental file resembles the
desired feature. No gate is declared passed by this PRD.

## User journeys

### J1: contributor reproduces the demo

1. A contributor obtains the documented project revision and prerequisites.
2. They follow one documented asset setup route without relying on another
   developer's ignored files or machine-specific paths.
3. They run verification and launch the reference scene at 800×600.
4. They can navigate and exit; missing assets instead produce an actionable error.

Outcome: the contributor can reproduce the baseline used to assess changes.
Requirements: FR-01, FR-03, FR-05.

### J2: developer changes rendering or navigation

1. The developer reads the relevant ownership, coordinate, and behavior contracts.
2. They make a focused change and add regression coverage for changed behavior.
3. Automated checks and a documented native smoke check reveal whether clipping,
   texture mapping, depth, navigation, or lifecycle behavior regressed.
4. They compare release measurements when the change affects rendering cost.

Outcome: a reviewer has concrete correctness and performance evidence.
Requirements: FR-02 through FR-06.

### J3: developer starts the editor

1. The developer checks the G1/G2 evidence and outstanding decisions.
2. They can identify runtime ownership of world data, material references, camera
   pose, asset errors, and frame presentation.
3. They specify a small grid-aligned authoring scenario using those contracts.
4. They evaluate experimental code for reuse without inheriting unapproved
   constants, formats, or advertised-but-disconnected features.

Outcome: editor work can proceed without guessing runtime conventions or mixing
in a renderer rewrite. Requirements: FR-07 and FR-08, after G1.

### J4: tester validates the later walking preview

1. A tester loads the agreed test world and begins at a valid starting location.
2. They walk toward walls, along corners, and across supported floor.
3. They leave support through a floor gap or map edge, fall, and recover according
   to the agreed rule.
4. They can repeat the scenario without stale input or inconsistent world state.

Outcome: the preview demonstrates the agreed movement MVP. This journey belongs
to G3; it is not current behavior or a prerequisite for all editor tools.
Requirement: FR-09.

## Functional requirements and acceptance criteria

### FR-01: reproducible startup and asset setup — G1

The project must offer a documented way to build, verify, and launch a small
reference scene with known assets and supported prerequisites.

Acceptance criteria:

- From a clean checkout, the documented setup route produces the reference scene
  without copying undisclosed local files. The route may include explicitly
  supplied assets; committing existing art is not presumed.
- Required toolchain/platform prerequisites, working directory, commands, assets,
  and their permitted distribution/access route are recorded and reproducible.
- Missing, unreadable, or invalid required assets identify the failing resource
  and corrective action; no partial usable scene is silently reported as success.
- Setup does not overwrite unrelated local scenes or artwork.

### FR-02: dependable rendering behavior — G1

Supported reference geometry must render consistently with documented clipping,
coverage, UV, and depth behavior.

Acceptance criteria:

- A covering-triangle regression demonstrates that the final row and column can
  receive fragments without writing outside frame/depth storage.
- Near-plane crossing, screen-edge crossing, degenerate triangles, and frame
  clearing have deterministic coverage for supported finite inputs.
- Occlusion works in either submission order for distinct-depth opaque surfaces.
- A nonuniform-texture case with varying projection w verifies perspective
  recovery, including a clipping case; a single-color texture is insufficient.
- Far-distance behavior is explicitly decided, documented, and tested. This
  requirement does not select rejection, a clip algorithm, or a new far distance.
- Existing visual identity is preserved; no new lighting or texture-filtering
  model is necessary to satisfy readiness.

### FR-03: reliable input and window lifecycle — G1

The demo must have explicit behavior when focus, pointer capture, or presentation
conditions change, sufficient for later editor interaction to rely on.

Acceptance criteria:

- Losing focus while holding movement does not leave movement active after
  return without fresh intended input; pending mouse motion causes no unintended
  orientation jump on return.
- Pointer-capture failure has an understandable supported outcome; it does not
  leave the user stuck with an unusable hidden pointer.
- Resize, DPI changes, minimization/zero-size surfaces, and restoration follow a
  documented policy without invalid buffer access or a crash in supported cases.
  Fixed internal 800×600 rendering is allowed; dynamic internal resolution is not
  required. The presentation policy remains to be chosen.
- Unsupported or unrecoverable display/presentation conditions terminate or
  recover in a documented, actionable way; universal automatic recovery is not
  required.
- Exit works through Escape and native window close. Focus/capture/presentation
  behavior is manually checked on the selected target platform.

### FR-04: explicit contracts and focused responsibilities — G1

A contributor must be able to identify where a behavior belongs and which data
conventions a change must preserve.

Acceptance criteria:

- Documentation describes the active call path and ownership of input, camera,
  assets, transforms, projection, frame/depth storage, and presentation.
- Coordinate axes, matrix/composition order, point/direction w behavior, angular
  units, UV/depth conventions, and buffer preconditions are recorded and backed
  by representative tests where behavior can be tested headlessly.
- Scene placement is explicit to callers; the demo's +16 Z offset cannot become
  an undocumented editor/world assumption.
- Current timing, dt cap, and diagonal movement behavior are documented.
  Any intended changes receive a separate behavioral decision and tests.
- Uncompiled experiments are clearly identified. No declaration of support or
  test coverage is based solely on their presence in the source tree.
- A proposed editor integration can explain its data flow and changed
  responsibilities without placing authoring or collision rules in rasterization.
  This criterion does not prescribe modules, types, traits, or a crate split.

### FR-05: repeatable change verification — G1

Future changes must be assessable against a known automated and manual baseline.

Acceptance criteria:

- `bash scripts/verify.sh` passes for the chosen foundation revision and includes
  deterministic regression checks for foundation behavior changes.
- Automated baseline checks run without ignored runtime scenes or a native
  window; native-only checks have a short reproducible procedure and result.
- Results state the revision, checked behaviors, warnings, and limitations.
  The existing test-only formatting gate and legacy lint warnings are not
  represented as whole-project formatting or warning-free verification.
- Failure of a foundation regression prevents declaring its gate complete.
- Docs describe active commands and have working prerequisite/reference links.
  Existing stale links are resolved before the documentation baseline is accepted.

CI, whole-project formatting cleanup, zero warnings, and a coverage-percentage
target are not prerequisites unless separately agreed.

### FR-06: observable performance baseline — G1

The team must be able to assess the 800×600, 60 FPS goal without guessing the
dominant cost or selecting an optimization in advance.

Acceptance criteria:

- Target hardware/OS, reference scene complexity, camera route, build mode, and
  measurement procedure are agreed and recorded.
- A repeatable release-build baseline reports frame-time distribution and enough
  CPU-render/presentation information to investigate where time is spent.
- Results compare observed frame times to the approximately 16.67 ms frame budget,
  identifying limitations or shortfalls rather than claiming unmeasured success.
- The team explicitly decides whether a measured shortfall blocks editor work;
  no hidden waiver is assumed. A feature cannot claim the 60 FPS goal without
  an agreed performance acceptance rule and evidence on the selected target.

The exact frame-time statistic, run duration, scene scale, and allowed variation
remain unresolved. Baseline measurement is mandatory; speculative optimization
and achieving 60 FPS on every machine are not G1 requirements.

### FR-07: agreed editor-facing world contract — G2

Before authoring operations begin, the team must agree what a small valid level
contains and how future runtime consumers interpret it.

Acceptance criteria:

- A written example defines supported floor/wall arrangement, starting location,
  material identity, empty space, and world placement, including floor holes and
  out-of-bounds space that will permit falling.
- Decisions cover initial dimensions/height capabilities and invalid or missing
  material/spawn handling; experiment constants are not accepted by default.
- Responsibilities and error expectations are defined so editor display and
  later collision interpret the same world consistently.
- The team identifies what must remain consistent when a level is created,
  loaded, or replaced. This is a contract requirement, not a requirement to build
  editor persistence or a general scene/resource manager before editor work.
- A small contract example is checked against the active renderer using the
  agreed supported input path; no production editor UI is needed for that check.

Serialization, authoritative data representation, material storage, collision
representation, and runtime interfaces remain implementation decisions to review
later. Requirements must be settled before selecting them.

### FR-08: clear editor integration boundary — G2

Editor development must begin with explicit requirements for how authoring and
runtime presentation interact, without requiring the editor to exist already.

Acceptance criteria:

- The editor specification identifies which layer owns authored changes, which
  runtime behavior consumes them, and when changes become visible.
- Required input/cursor/focus transitions are specified for authoring and any
  future walking mode, including how the user returns to authoring.
- Any proposed experimental-code reuse is assessed for compilation, testing,
  coordinate consistency, 800×600 usability, and unmet requirements.
- The integration plan keeps future player/contact behavior independently
  understandable from camera orientation, editor tools, and pixel rendering.
  It explains where future slopes would affect behavior without implementing them.
- Editor tool scope and persistence/undo expectations are explicitly agreed in
  the editor feature specification; they are not inferred from prototype controls.

### FR-09: walking, collision, gravity, and recovery — G3

Before a walking preview is accepted, it must support the agreed movement MVP
against the same world the user sees.

Acceptance criteria:

- Player size, speed/acceleration behavior, diagonal movement, supported contact
  behavior, and jumping scope are decided before movement acceptance is judged.
- A valid starting location produces a playable initial state. Invalid starting
  locations have a defined failure outcome.
- The player cannot pass through solid walls or fall through supported floor
  within the documented movement/timing envelope, including corner approaches
  and the largest supported displacement.
- Losing floor support through a gap or map edge causes falling with gravity.
  Walking into empty space is not prevented by an invisible boundary wall.
- A defined recovery trigger and destination return the user to a usable state;
  recovery can be repeated and does not retain unintended movement state.
- Deterministic checks cover contact, floor support, falling, landing where
  supported, recovery, and timing extremes. A native walkthrough confirms that
  visible surfaces and player contact agree.

The owner-selected shape, timing, contact, gravity and recovery envelope is
recorded in [WALKING-CONTRACT.md](WALKING-CONTRACT.md). This agreement does not
implement walking or pass G2/G3 readiness.

## Edge cases and required handling

| Case | Required outcome | Gate / requirement |
| --- | --- | --- |
| Fresh clone lacks locally ignored scene | Documented setup supplies a baseline or explains the missing resource | G1 / FR-01 |
| Required texture is missing, corrupt, or unreadable | Actionable failure; no silently usable partial scene | G1 / FR-01 |
| Unsupported OBJ face/index syntax | Supported input subset is explicit; unsupported supplied input fails clearly rather than silently truncating geometry | G1 / FR-01, FR-04 |
| Triangle crosses near/screen plane or reaches last pixel center | Valid bounded output with tested texture/depth behavior | G1 / FR-02 |
| Geometry lies beyond configured far value | Behavior matches the decision and regression test | G1 / FR-02 |
| Degenerate geometry or invalid dimensions/data | Caller preconditions or validation/rejection behavior are explicit; unsupported data is not promised to render | G1 / FR-02, FR-04 |
| Focus lost with WASD held or pending mouse motion | No stale movement/look on return | G1 / FR-03 |
| Capture fails, surface minimizes, resize/DPI changes | Documented usable outcome or actionable failure without invalid memory access | G1 / FR-03 |
| Debug build is slow or presentation limits cadence | Release results and CPU/presentation limitations are distinguished | G1 / FR-06 |
| Invalid spawn/material or level replacement | Contract defines rejection and ownership of state; silent world mismatch is unacceptable | G2 / FR-07 |
| Prototype UI extends past 800×600 | Reuse is not accepted until layout/input requirements fit the target | G2 / FR-08 |
| Long frame or fast diagonal motion approaches a wall | Collision follows the agreed timing/displacement envelope | G3 / FR-09 |
| Empty floor cell or map boundary | Fall, then recover by the agreed rule | G3 / FR-09 |
| Recovery destination is invalid | Defined failure/fallback behavior; no endless unrecoverable loop | G3 / FR-09 |

## Non-goals

- Building editor tools, save/load UI, undo/redo, or a complete editor during G1.
- Replacing the CPU renderer or adopting a conventional engine architecture by
  default; introducing an ECS, general scene graph, physics framework, or async
  runtime is not a readiness requirement.
- Choosing file formats, algorithms, dependencies, collision shapes, or internal
  abstractions without a separate decision.
- Enabling experimental files wholesale or preserving their constraints as
  product requirements.
- Supporting every OBJ variant; a deliberately limited validated input contract
  is acceptable. General model import is not this effort's purpose.
- Slopes, advanced movement, weapons, enemies, networking, audio, lighting
  features, streaming, or a complete FPS.
- A broad reformat, dependency upgrade, allocation-free renderer, zero-warning
  policy, or speculative performance rewrite.
- Universal platform support, browser deployment, dynamic internal resolution,
  or a promise of 60 FPS independent of hardware and scene size.

## Decisions and remaining question deadlines

[CE-002 decision record](DECISIONS.md) records owner agreement on Q1–Q4 on
2026-12-30, including the current Ubuntu computer as target, new original tracked
reference assets, inclusive near/far clipping and the clarified lifecycle policy.
Internal extent defaults to 800×600 through one central setting, independent of
window size; recoverable presentation errors use bounded handling. The source implements applicable headless/runtime portions of the G1 startup,
rendering, navigation and display contracts in CE-001–018. Native acceptance and
measured performance remain outstanding;
Q6–Q10 are approved specifications whose runtime features are not delivered. Q5 is resolved by the [approved release protocol](EVIDENCE/performance-protocol.md); Q6/Q7 are resolved by the [raised-terrain contract](WORLD-CONTRACT.md); Q8 is resolved by the [editor boundary](EDITOR-INTEGRATION.md); Q9/Q10 and conditional G3 scope are resolved by the [walking contract](WALKING-CONTRACT.md); all readiness gates remain open.

| ID | Decision needed | Required before |
| --- | --- | --- |
| Q1 — resolved | Ubuntu on the current computer; observed CPU/GPU/session/display and backend route in DECISIONS.md. No broader minimum hardware claim. | G1 lifecycle and performance acceptance |
| Q2 — resolved | New original tracked reference OBJ/PNG, separate from local art, with provenance; CE-003 delivers the content. | G1 startup acceptance |
| Q3 — resolved | Inclusive view-space near/far clipping; retain on-plane geometry and clip crossing triangles. | FR-02 completion |
| Q4 — resolved | Central default 800×600 internal extent, independent physical presentation, explicit capture/input/suspension and bounded recovery/exit per DECISIONS.md. | FR-03 completion |
| Q5 — resolved | Owner approved CE-018 release protocol and tolerances; measured shortfalls block G2 pending explicit review. | FR-06 evidence and any performance claim remain required |
| Q6 — resolved | Independently raised floors, one per cell, 0.5 m steps and solid terrain; explicit 2.5 m blocks. See WORLD-CONTRACT.md. | G2 implementation and evidence |
| Q7 — resolved | Stable material keys, exposed floor feet/yaw spawn, invalid drafts excluded from preview, atomic replacement. See WORLD-CONTRACT.md. | G2 implementation and evidence |
| Q8 — resolved | Owner approved separate editor tools/undo, preview transitions and persistence/dirty-state specification in EDITOR-INTEGRATION.md. | Separate editor feature implementation |
| Q9 — resolved | Owner approved conditional walking scope and bounded movement/contact/timing/gravity contract. See WALKING-CONTRACT.md. | G3 implementation after G2 acceptance |
| Q10 — resolved | Owner approved revalidated-spawn recovery at feet Y≤−12 and invalid-destination return. See WALKING-CONTRACT.md. | G3 implementation after G2 acceptance |

All listed Q1–Q10 decisions are resolved; their dependent acceptance evidence
remains required. Decision agreement is not gate acceptance or proof of runtime
behavior. Revise criteria if an owner-approved decision changes.

## Completion evidence

For each gate, record the project revision, asset/reference-scene identity,
decisions resolved, acceptance-criterion results, automated/native checks run,
performance evidence where applicable, and remaining limitations. The project
owner reviews the evidence before the next dependent feature begins. This PRD
does not claim that the baseline test run satisfies these future gates.
