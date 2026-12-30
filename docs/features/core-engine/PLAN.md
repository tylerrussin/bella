# Core-engine implementation plan

Status: execution backlog, reconciled 2026-12-30. CE-001–018 implementation tasks are integrated and reviewed within their recorded scopes; CE-019/020 are complete within scope; CE-021/022 evidence/readiness remain blocked. CE-023–025 are agreed contract/assessment tasks, and CE-031 records approved conditional walking behavior. No readiness gate is passed.

Sources: [feature PRD](PRD.md), [architecture proposal](ARCHITECTURE.md) and [observed repository architecture](../../architecture.md). The PRD controls outcomes; the architecture contains recommendations and alternatives, not blanket approval. This plan translates them into small, individually reviewable changes.

Agent orchestration: read the [execution order, parallel lanes and worktree workflow](EXECUTION.md) before dispatching tasks. The task index below remains authoritative for direct dependencies; execution guidance adds file-conflict and integration constraints without relaxing gates or decisions.

## Scope and ordering

Preserve the CPU renderer, native application and single Rust crate. Deliver G1 dependable-demo work first, G2 world/editor contracts next, and the conditional G3 walking track only after its decisions and prerequisites are accepted. Production editor tools, save/load UI and undo/redo implementation belong to a separate feature backlog. G3 is included to cover FR-09 without making collision a prerequisite for editor authoring after G2.

Prefer one task per focused review. Each task contains an objective, requirements, expected files/modules, acceptance criteria, testing requirements and completion conditions. Dependencies express prerequisites, not permission to mix changes into one large patch. Existing unrelated work and ignored art must be preserved.

The [CE-001 evidence](EVIDENCE/baseline.md) records the original dirty baseline. Since then, CE-001–018 have been integrated; default startup uses the tracked reference bundle and the implemented host lifecycle is described in [observed architecture](../../architecture.md). Experimental level/scene/editor files remain outside the active module tree. Current integration checks and limits are in [orchestration evidence](EVIDENCE/orchestration-integrations.md).

The document reorganization left historical links and statements in the source documents pointing to removed locations. New plan/task links use the current structure. CE-001 reconciles those references and consolidates current contracts in the observed architecture guide; it does not restore absent pages.

## Milestones

| Milestone | Outcome | Gate / scope | Tasks | Exit evidence |
| --- | --- | --- | --- | --- |
| M0 | Baseline and G1 decisions | Preparation | CE-001–002 | A current document/source baseline and recorded Q1–Q4 decisions; no gate passed. |
| M1 | Reproducible startup | G1 / FR-01 | CE-003–006 | Approved assets load atomically; bad resources produce actionable failures. |
| M2 | Rendering contracts and regressions | G1 / FR-02, FR-04 | CE-007–012 | Validated buffers/projection, explicit placement, complete coverage, selected clip semantics and meaningful UV/depth checks. |
| M3 | Input and native lifecycle | G1 / FR-03, FR-04 | CE-013–017 | Deterministic demo updates, stale-input prevention, acknowledged capture, resize/suspend/error handling. |
| M4 | Measurement and dependable-demo review | G1 / FR-05, FR-06 | CE-018–022 | Agreed release evidence plus clean setup/native smoke; owner reviews all FR-01–06 evidence. |
| M5 | World and editor foundation | G2 / FR-07, FR-08 | CE-023–030 | Agreed contracts, selective-reuse assessment, rendered example and coherent world revisions; owner reviews G2. |
| M6 | Walking contracts and simulation seams | G3 / FR-09, conditional future track | CE-031–034 | Approved walking/recovery behavior, deterministic clock/player state and shared world queries. |
| M7 | Contacts, falling and playable preview | G3 / FR-09, conditional future track | CE-035–039 | Verified contact/gravity/recovery and preview lifecycle; owner reviews G3 evidence. |

Milestone completion requires its task evidence. Gate acceptance is a separate owner review: CE-022 for G1, CE-030 for G2, CE-039 for G3. A document, passing compilation or the existence of prototype code cannot substitute for the required results.

## Task index

The detailed task files are authoritative for scope and verification. CE-001 through CE-018 are **integrated and reviewed within task scope**; see the [baseline evidence](EVIDENCE/baseline.md), [CE-002 review evidence](EVIDENCE/ce-002-review.md), [CE-003 asset evidence](EVIDENCE/ce-003-reference-assets.md), [CE-004 OBJ evidence](EVIDENCE/ce-004-obj-errors.md) and [CE-005 texture evidence](EVIDENCE/ce-005-texture-validation.md). CE-021/022 remain blocked; CE-026–030 and CE-032–039 remain gated runtime/readiness work. CE-031 is a completed conditional specification. A task may start only when its direct dependencies, inherited gates and applicable decision blockers are satisfied. A decision task may record pending answers, but is not complete for an answer that remains required.

| Task | Change | Milestone | Direct dependencies |
| --- | --- | --- | --- |
| [CE-001](TASKS/CE-001-baseline-and-document-map.md) | Establish the source baseline and current document map | M0 | None |
| [CE-002](TASKS/CE-002-g1-behavior-decisions.md) | Record G1 asset, rendering and lifecycle decisions | M0 | CE-001 |
| [CE-003](TASKS/CE-003-reference-assets.md) | Provide an approved reference scene and texture | M1 | CE-002 |
| [CE-004](TASKS/CE-004-validated-obj-parser.md) | Return contextual errors from the limited OBJ loader | M1 | CE-001 |
| [CE-005](TASKS/CE-005-validated-textures.md) | Validate decoded texture resources | M1 | CE-001 |
| [CE-006](TASKS/CE-006-atomic-reference-startup.md) | Wire reproducible and atomic demo startup | M1 | CE-003, CE-004, CE-005 |
| [CE-007](TASKS/CE-007-render-buffer-contracts.md) | Validate render extents and borrowed storage | M2 | CE-001 |
| [CE-008](TASKS/CE-008-shared-projection-config.md) | Share validated projection parameters | M2 | CE-007 |
| [CE-009](TASKS/CE-009-explicit-placement-and-math.md) | Move demo placement out of the renderer | M2 | CE-007, CE-008 |
| [CE-010](TASKS/CE-010-viewport-edge-coverage.md) | Render the final framebuffer row and column | M2 | CE-007, CE-008 |
| [CE-011](TASKS/CE-011-far-plane-policy.md) | Implement the agreed near and far boundary behavior | M2 | CE-002, CE-008 |
| [CE-012](TASKS/CE-012-perspective-depth-regressions.md) | Verify perspective mapping and opaque depth end to end | M2 | CE-009, CE-010, CE-011 |
| [CE-013](TASKS/CE-013-deterministic-demo-update.md) | Inject elapsed time into demo navigation | M3 | CE-001 |
| [CE-014](TASKS/CE-014-focus-and-input-reset.md) | Clear stale input on focus transitions | M3 | CE-002, CE-013 |
| [CE-015](TASKS/CE-015-pointer-capture-lifecycle.md) | Handle capture success, failure and release explicitly | M3 | CE-002, CE-014 |
| [CE-016](TASKS/CE-016-surface-resize-and-suspension.md) | Support physical resize, DPI and zero-sized surfaces | M3 | CE-007, CE-013, CE-015 |
| [CE-017](TASKS/CE-017-display-errors-and-exit.md) | Report native display failures and preserve exit paths | M3 | CE-006, CE-015, CE-016 |
| [CE-018](TASKS/CE-018-performance-protocol.md) | Agree the release measurement and acceptance protocol | M4 | CE-002, CE-003 |
| [CE-019](TASKS/CE-019-frame-timing-capture.md) | Add opt-in buffered frame timing | M4 | CE-013, CE-017, CE-018 |
| [CE-020](TASKS/CE-020-repeatable-camera-route.md) | Replay the agreed performance camera route | M4 | CE-009, CE-018, CE-019 |
| [CE-021](TASKS/CE-021-release-baseline-evidence.md) | Capture release performance and allocation evidence | M4 | CE-006, CE-012, CE-017, CE-018, CE-019, CE-020 |
| [CE-022](TASKS/CE-022-g1-readiness-review.md) | Verify and review dependable-demo readiness | M4 | CE-006, CE-007, CE-008, CE-009, CE-010, CE-011, CE-012, CE-013, CE-014, CE-015, CE-016, CE-017, CE-021 |
| [CE-023](TASKS/CE-023-world-contract-decisions.md) | Agree the editor-facing world contract | M5 | CE-002 |
| [CE-024](TASKS/CE-024-editor-integration-specification.md) | Specify authoring and preview integration boundaries | M5 | CE-023 |
| [CE-025](TASKS/CE-025-prototype-reuse-assessment.md) | Assess experimental code for selective reuse | M5 | CE-023, CE-024 |
| [CE-026](TASKS/CE-026-stable-material-batches.md) | Introduce explicit material resolution and draw batches | M5 | CE-022, CE-023, CE-025 |
| [CE-027](TASKS/CE-027-validated-level-value.md) | Implement the minimum validated world value | M5 | CE-022, CE-023, CE-026 |
| [CE-028](TASKS/CE-028-world-render-conversion.md) | Render the agreed world contract fixture | M5 | CE-009, CE-026, CE-027 |
| [CE-029](TASKS/CE-029-coherent-world-replacement.md) | Publish validated world revisions atomically | M5 | CE-013, CE-014, CE-027, CE-028 |
| [CE-030](TASKS/CE-030-g2-readiness-review.md) | Verify and review editor-foundation readiness | M5 | CE-022, CE-023, CE-024, CE-025, CE-026, CE-027, CE-028, CE-029 |
| [CE-031](TASKS/CE-031-walking-behavior-decisions.md) | Agree walking, contact and recovery behavior | M6 | CE-023, CE-024 |
| [CE-032](TASKS/CE-032-bounded-simulation-clock.md) | Add the agreed bounded player simulation clock | M6 | CE-030, CE-031 |
| [CE-033](TASKS/CE-033-player-state-and-intent.md) | Separate player body state from camera orientation | M6 | CE-030, CE-031, CE-032 |
| [CE-034](TASKS/CE-034-world-contact-queries.md) | Expose solid and support queries from the world | M6 | CE-027, CE-029, CE-030, CE-031 |
| [CE-035](TASKS/CE-035-bounded-wall-contacts.md) | Resolve wall contacts within the supported movement envelope | M7 | CE-032, CE-033, CE-034 |
| [CE-036](TASKS/CE-036-gravity-and-floor-support.md) | Add falling and landing from shared support geometry | M7 | CE-035 |
| [CE-037](TASKS/CE-037-fall-recovery.md) | Implement repeatable validated recovery | M7 | CE-029, CE-031, CE-036 |
| [CE-038](TASKS/CE-038-walking-preview-host.md) | Integrate a controlled walking-preview lifecycle | M7 | CE-024, CE-030, CE-033, CE-035, CE-036, CE-037 |
| [CE-039](TASKS/CE-039-g3-playable-readiness-review.md) | Verify and review playable walking readiness | M7 | CE-030, CE-031, CE-032, CE-033, CE-034, CE-035, CE-036, CE-037, CE-038 |

## Dependency and decision rules

- M1, M2 and M3 may progress as separate sequences after their listed prerequisites; they converge in CE-022. This describes dependency freedom, not authorization to launch additional agents.
- CE-004, CE-005, CE-007 and CE-013 can begin after baseline work because their scopes do not select unresolved product semantics. Record their narrowly technical format/validation decisions; escalate a real product ambiguity into the decision record before dependent implementation.
- Q1–Q4 are resolved through CE-002; the [owner decision record](DECISIONS.md) selects the current Ubuntu computer, original tracked reference assets, inclusive clipping and the clarified lifecycle policy. Asset creation/startup waits on Q2, far behavior on Q3, lifecycle behavior on Q4, and target-native acceptance on Q1. Unrelated decision gathering or headless work need not wait for all answers.
- Q5 is resolved through CE-018; instrumentation/replay follow that protocol. CE-021 records actual measurements and an explicit disposition of any shortfall. No silence-based performance waiver is allowed.
- Q6/Q7 are resolved through CE-023 before selecting/implementing the world representation. Q8 is resolved through CE-024 before editor integration promises. CE-023–025 are specification/assessment work and may precede G1 acceptance. G2 runtime tasks CE-026–029 inherit the G1 acceptance dependency.
- Q9/Q10 are resolved through CE-031. Specification may precede G2 acceptance; gameplay implementation CE-032 onward inherits G2 acceptance. M6/M7 are conditional future work, not G1/G2 scope creep.
- Inclusive far clipping, aspect-preserving nearest scaling and click-to-recapture are selected by CE-002, with central default internal resolution and bounded display recovery. Recommendations such as stable material keys, fixed-step player timing or swept AABB contacts remain conditional on their relevant recorded agreement. Update dependent task criteria if a reviewed alternative is selected.
- Every task must leave the crate buildable. Changes to a function signature include the smallest caller/test adaptations in that task; do not leave broken intermediate revisions for a later task to fix.

## Verification and shared completion rules

For each source/asset behavior change, add deterministic regression tests in the existing headless harness and run `bash scripts/verify.sh`. Reuse tiny tracked fixtures; automated checks must not require ignored runtime maps, a window or a GPU surface. Do not invent tests for document-only changes; check references and requirement consistency instead. Run the required script when handing off repository changes and state its actual scope.

The current script checks formatting only for `src/tests.rs`, runs locked all-target tests, Clippy with the existing approximate-PI exception, compiler checks and a debug build. It is not a whole-project format or zero-warning gate. Test additions in new files must be included in the active harness and formatting policy explicitly. Avoid dependency upgrades, unrelated reformatting, broad lint cleanup and whole-tree staging.

Native checks use `cargo run --locked` from the repository root after the approved asset route is available. Record the actual OS/session/backend, source revision, asset identities and scenario results. Headless tests of a requested effect do not prove the native effect succeeded. Missing display/target hardware blocks required native/performance acceptance; it is a limitation to record, not a passing result.

A task is complete only when its prerequisites/decisions are satisfied, all required acceptance checks have actual evidence, relevant behavior/command docs match, and its diff preserves unrelated work. Record new warnings or unresolved failures. Gate-review tasks require owner review of the evidence as specified by the PRD; task implementation itself does not need repeated permission when already authorized.

Proposed evidence location: `docs/features/core-engine/EVIDENCE/`, with a baseline record, protocol/raw performance data and one report per gate. Proposed contract/decision documents live beside this plan. Create them only in the tasks that own their content; the names here are suggested destinations, not links to nonexistent files. Each evidence entry should include requirement/criterion, decision reference, source revision and dirty-state qualification, asset hashes, command/procedure, actual result, warnings, limitations and reviewer disposition. Do not add empty evidence pages or mark future checks as performed.

## Requirement coverage

| Requirement | Primary tasks | Gate acceptance |
| --- | --- | --- |
| FR-01: reproducible startup/assets | CE-002–006 | CE-022 |
| FR-02: reliable rendering | CE-007–012 | CE-022 |
| FR-03: input/window lifecycle | CE-002, CE-013–017 | CE-022 |
| FR-04: contracts/responsibilities | CE-001–002, CE-004–005, CE-007–009, CE-013, observed docs in CE-022 | CE-022 |
| FR-05: repeatable verification | CE-001, regressions in every behavior task, CE-022 | CE-022 |
| FR-06: performance evidence | CE-018–021 | CE-022 |
| FR-07: world contract | CE-023, CE-026–029 | CE-030 |
| FR-08: editor boundary/reuse | CE-024–026, CE-029 | CE-030; preview behavior later CE-038 |
| FR-09: walking/collision/gravity/recovery | CE-031–038, shared G2 world data | CE-039 |

## Planning validation

Repository investigation for this plan checked the reorganized PRD/proposal, `docs/architecture.md`, active entry/update/render paths, module declarations and verification script. `bash scripts/verify.sh` passed during planning: 13 headless tests passed with existing compiler/Clippy warnings. This is the current baseline, not evidence that future task criteria pass. Local plan/task links, the six required task sections, unique task identifiers and dependency acyclicity are checked before handoff. No new runtime tests, native run or release measurement are claimed by this planning change.
