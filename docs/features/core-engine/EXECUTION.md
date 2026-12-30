# Core-engine execution and parallel-agent guide

Reviewed 2026-12-30. This is scheduling guidance, not task completion, product
approval or authorization to launch agents. Read [PLAN.md](PLAN.md), the assigned
[task record](TASKS/CE-007-render-buffer-contracts.md), [DECISIONS.md](DECISIONS.md)
and the [observed architecture](../../architecture.md). The plan/task records
control direct dependencies and acceptance; resolve disagreement there before
dispatch. Keep this guide aligned when task dependencies or module boundaries change.

Validation for this planning/setup change: all 39 task records match PLAN.md's
direct dependency table and the graph is acyclic; changed Markdown links resolve.
`bash scripts/verify.sh` passed (32 headless tests, scoped rustfmt, Clippy,
all-target check and debug build), retaining existing warnings. The four helper
tests passed, and invoking it in the real dirty tree refused without creating a
worker. No native run, performance measurement or gate review was performed.

## Historical readiness and repository assessment before orchestration

- CE-001–005 report complete with evidence. CE-006 reports implemented and
  verified within scope, with native visual/lifecycle limitations; consult its
  [evidence](EVIDENCE/ce-006-startup.md) before treating it as a satisfied prerequisite.
  Do not silently upgrade its status or use it as G1 acceptance.
- CE-007, CE-013, CE-018 and CE-023 have satisfied direct task prerequisites in
  the recorded backlog. CE-018 and CE-023 can gather/specify decisions now;
  completion still requires the relevant owner answers. Q5–Q10 have no recorded
  resolution in the current decision register. No readiness gate is passed.
- Only the primary `main` worktree exists at the time of assessment. Base HEAD
  is `c501b5e5467422af18c992bf141cf5d299c0b85f`. Much of the implementation,
  `AGENTS.md`, skills, feature docs, tests, scripts and reference bundle is
  modified or untracked. HEAD alone cannot reproduce the reviewed tree.
- The small crate supports headless tests and independently buildable worker
  branches. Its frequent shared files (`app.rs`, `main.rs`, `tests.rs`, renderer
  orchestration and central docs) make concurrent editing of one checkout unsafe.
  Separate worktrees isolate files/indexes; they do not prevent merge conflicts.
- This change adds a guarded worktree helper, an ignore rule and agent entry-point
  guidance. It does not commit the dirty baseline, create workers, launch agents
  or prove a clean-checkout native launch. Parallel dispatch remains blocked on
  a reviewed committed baseline. No dependency or crate restructuring is needed.

## Dependency order and useful parallel lanes

An arrow means finish and integrate the predecessor before starting dependent
implementation. All direct dependencies in PLAN.md still apply, including ones
omitted from these abbreviated chains. These are lanes, not synchronized waves:
advance a lane whenever its prerequisites are accepted on the integration base.

| Lane | Order | Parallel opportunities and limits |
| --- | --- | --- |
| Baseline | CE-001 → CE-002 | Already recorded complete. CE-004 and CE-005 could run after CE-001 alongside decision work; both are now complete. |
| Startup | CE-002 → CE-003; CE-003 + CE-004 + CE-005 → CE-006 | CE-003/004/005 were independent by dependency, with caller/test conflicts. Do not redo completed work. Reconcile CE-006 evidence before downstream acceptance. |
| Rendering | CE-007 → CE-008 → {CE-009, CE-010, CE-011} → CE-012 | CE-009/010/011 are a dependency fork, but share `renderer.rs` and tests. Default to CE-009 → CE-010 → CE-011 integration order; this is a conflict-avoidance recommendation, not a new dependency. |
| Input/host | CE-013 → CE-014 → CE-015 → CE-016 → CE-017 | Can progress alongside rendering with scoped `App` edits. CE-016 also waits for CE-007; CE-017 also waits for CE-006. One host writer at a time. |
| Performance specification | CE-018 after CE-002 + CE-003 | Can run alongside rendering/host work and world specification. Resolve Q5 with the owner; serialize edits to shared decision/PRD files. |
| Performance implementation | CE-013 + CE-017 + CE-018 → CE-019 → CE-020 → CE-021 | CE-020 also waits for CE-009. CE-021 also waits for CE-006, CE-012, CE-017 and CE-018. Collect performance alone on a frozen revision, without worker builds competing for CPU/GPU. |
| G1 acceptance | CE-022 after CE-006–017 + CE-021 | Owner evidence review; CE-021 inherits CE-018–020. G2 runtime waits for the accepted G1 disposition. |
| World/editor specification | CE-023 → CE-024 → CE-025 | May run before G1 acceptance alongside G1 implementation. CE-023 waits for CE-002. CE-025 inspects prototype code; it does not activate it. |
| G2 runtime | CE-026 → CE-027 → CE-028 → CE-029 → CE-030 | CE-026 waits for CE-022, CE-023, CE-025. CE-028 also requires CE-009; CE-029 also requires CE-013/014. This is substantially serial; do not overlap CE-026/027 just because modules look separable. CE-030 reviews all G2 criteria and G1 acceptance. |
| Walking specification | CE-023 + CE-024 → CE-031 | Conditional future scope. May precede G2 acceptance and run alongside CE-025 or G2 runtime once world/editor decisions are accepted. Shared decision docs require one writer. |
| G3 foundation | CE-030 + CE-031 → {CE-032, CE-034}; CE-032 → CE-033 | CE-034 also requires CE-027/029 (inherited through G2). CE-034 can run alongside CE-032, then CE-033, if bounds/query interfaces are agreed first. |
| G3 completion | CE-032 + CE-033 + CE-034 → CE-035 → CE-036 → CE-037 → CE-038 → CE-039 | Preserve all additional plan dependencies. Collision, gravity, recovery and host integration build on each other; default to serial execution. CE-039 needs owner G3 review. |

Practical next dispatch after baseline preparation: assign CE-007 to a rendering
worker, CE-013 to a navigation worker, and one specification worker to CE-018
then CE-023 (or the reverse). These four tasks are dependency-ready, but two code
workers plus one specification worker is a conservative maximum with a separate
integrator. Do not launch extra workers just to fill capacity. The two code
workers need agreed `App` boundaries; if edits cannot be separated, serialize
them while continuing specification/review work.

After CE-008, a faster but higher-conflict alternative is separate worktrees for
CE-009/010/011 from the same accepted base, with frozen render signatures and an
explicit merge order. Require rebase/conflict review and rerun regressions after
each integration. Worktree separation alone does not make this a preferred split.

## Ownership and conflicts

| Shared area | Dispatch rule |
| --- | --- |
| `src/app.rs` | Rendering worker owns extent/projection/render setup; navigation worker owns elapsed-time/input updates. Record exact functions/fields before overlapping. Signature changes include callers/tests in the same task; renegotiate overlapping methods before editing. |
| `src/main.rs` | One host worker owns event dispatch, native effects, timing and module declarations at a time. Other tasks request small, explicit wiring changes; their branch must still build. |
| `src/renderer/renderer.rs` | One writer by default for CE-007–011. Freeze entry-point signatures after CE-008 before any fork. |
| `src/tests.rs`, fixtures | Each worker adds its own task tests with distinctive names and separate fixtures. Concurrent branch edits are allowed; the integrator preserves both sets when resolving conflicts. Do not split the harness as prerequisite busywork. If a real task adds test modules, wire them into the active harness and explicitly extend the formatting check. |
| `PLAN.md`, `EXECUTION.md`, `DECISIONS.md`, PRD, architecture, README, AGENTS | Integrator owns scheduling/navigation and shared summary edits. Specification workers own their named contract/report and agreed sections of central docs. Workers include necessary behavior docs in their patch; only the integrator updates the shared dispatch table. Owner decisions must retain actual agreement references. |
| `Cargo.toml`, `Cargo.lock`, `.gitignore`, verification/setup scripts | Single owner. Parallelism needs no dependency upgrade. Negotiate changes rather than letting several workers regenerate shared configuration. |
| `EVIDENCE/` | Write separate task-specific reports/logs (`ce-NNN-*`); never overwrite shared `verify.log` concurrently. Gate reviewers assemble final evidence from the accepted integrated revision. |
| Materials/world/player seams | Before CE-032/034 overlap, agree a minimal shared bounds/query contract from CE-031. One task owns any shared type; both branches must compile independently. If a new cross-task implementation dependency is needed, record it in both task/plan dependencies before dispatch. |

Do not share mutable runtime assets, generated results or a Cargo target directory
between workers. Cargo's default per-worktree `target/` is sufficient; unset a
globally shared `CARGO_TARGET_DIR` for these runs. A shared dependency download
cache is acceptable, with Cargo locks. Run native pointer-capture tests one at a
time. Pause other builds and native demos during performance measurements.

## Worktree setup and integration

1. Inspect `git status --short`, `git diff` and untracked paths. Review the
   intended baseline and commit only the explicit source, docs, harness, scripts
   and approved reference assets needed by the work. Preserve personal art and
   unrelated changes. Never auto-stage everything, stash the tree, reset it or
   commit somebody else's work to make a helper pass. If unrelated dirty work
   must remain here, prepare a separate reviewed integration checkout and use
   the helper there. A patch of tracked changes alone misses untracked files.
2. Run `bash scripts/verify.sh` on that baseline. Check the reference bundle and
   feature/task docs are committed. A commit identifies source, not passed gates.
   Do not claim baseline preparation was completed by this planning change.
3. From the clean primary integration checkout, create only prerequisite-ready
   workers, for example `bash scripts/agent-worktree.sh CE-007` and
   `bash scripts/agent-worktree.sh CE-013`. Each receives branch `agent/CE-NNN`
   and directory `.worktrees/CE-NNN` at the exact current HEAD. The helper rejects
   dirty baselines, missing committed essentials, unknown tasks, existing branches
   and existing destinations; it never resets or removes them. It does not
   evaluate task readiness or launch an agent.
4. Give each editing agent its absolute worktree path and require it to start
   there, read that worktree's AGENTS/skill instructions, and verify `pwd`, branch
   and base SHA. In this tool environment, spawned agents otherwise share the
   parent's directory; branch creation alone does not isolate their edits. Launch
   only with explicit authorization. Keep `.worktrees/` ignored and local.
5. Record assignment, dependency evidence, file ownership and expected interfaces
   below before work starts. Reassign only after a worker stops writing. Workers
   report changes, checks, limits and exact revision; they do not merge, update
   other branches or edit the integration checkout. Commits require authorization
   under the repository skill; include it explicitly in the assignment if needed.
6. One integrator incorporates each reviewed patch/commit, with merge/commit
   authorization as applicable. Preserve concurrent caller/tests/docs changes;
   rerun `bash scripts/verify.sh` on each integrated result. Update task status
   only from actual acceptance evidence. Dependents start from the new accepted
   integration HEAD, not a sibling branch or an unintegrated completion message.
7. Keep workers until their changes are integrated and reviewed. Cleanup is
   deliberate: inspect `git status` in the worker and `git worktree list` first;
   never force-remove a dirty worktree or delete a branch to reuse its task ID.

The helper deliberately cannot bootstrap today's dirty tree. No worktree was
created by this change; the next source-control step is a curated baseline, not
an automatic commit of the existing checkout.

Validate the helper separately with `python3 scripts/test-agent-worktree.py`.
It uses disposable synthetic Git repositories to check isolation, dirty-baseline
refusal, missing committed assets, invalid tasks, branch/destination collisions
and rejection from worker checkouts. It requires Python 3 and Git and is separate
from the Rust verification script.

## Dispatch record for the orchestrator

The integrator is the sole writer. Current integrated behavior is verified through
CE-019 and the reviewed CE-020 source (`82e9383`): **106 tests pass**. CE-020's
required native replay passed. There are **39 tasks: 24 complete within scope,
0 active tasks, and 15 blocked**. No owner readiness gate
has passed. Decision agreements Q1–Q10 are recorded; conditional G3 implementation
still waits for accepted G2 evidence.

Integration checkout: `/home/tyler/Documents/bella/bella/.worktrees/integration`,
branch `integration/core-engine`. Worktree paths below are relative to it.
The original checkout retains unrelated personal art/map changes. Curated baseline
is `ce8b024`; see [baseline review](EVIDENCE/orchestration-baseline.md).

“Complete” distinguishes task-scope implementation, review and required checks
from gate acceptance. CE-006 retains its historical native limitations. The owner
subsequently confirmed initial scene appearance and Escape on the CE-019 smoke;
focus/recapture/edge motion, resize/downscale/DPI/minimize and normal close still
need their native evidence. Backend and numerical limits remain explicit.

| Task / record | State | Agent / worktree / branch / model / reasoning | Base SHA | Outstanding dependencies or decisions | Result / automated and native evidence | Next action |
| --- | --- | --- | --- | --- | --- | --- |
| [CE-001](TASKS/CE-001-baseline-and-document-map.md) | complete | Pre-existing implementation / curated primary snapshot / model not recorded | `ce8b024a51ca8ab3f8a67be0852772193d2abdc4` (curated snapshot) | — | [Historical evidence](EVIDENCE/baseline.md); baseline 32 tests pass; native scope as recorded; curated result `ce8b024` | Retain evidence; G1 review pending |
| [CE-002](TASKS/CE-002-g1-behavior-decisions.md) | complete | Pre-existing implementation / curated primary snapshot / model not recorded | `ce8b024a51ca8ab3f8a67be0852772193d2abdc4` (curated snapshot) | — | [Historical evidence](EVIDENCE/ce-002-review.md); baseline 32 tests pass; native scope as recorded; curated result `ce8b024` | Retain evidence; G1 review pending |
| [CE-003](TASKS/CE-003-reference-assets.md) | complete | Pre-existing implementation / curated primary snapshot / model not recorded | `ce8b024a51ca8ab3f8a67be0852772193d2abdc4` (curated snapshot) | — | [Historical evidence](EVIDENCE/ce-003-reference-assets.md); baseline 32 tests pass; native scope as recorded; curated result `ce8b024` | Retain evidence; G1 review pending |
| [CE-004](TASKS/CE-004-validated-obj-parser.md) | complete | Pre-existing implementation / curated primary snapshot / model not recorded | `ce8b024a51ca8ab3f8a67be0852772193d2abdc4` (curated snapshot) | — | [Historical evidence](EVIDENCE/ce-004-obj-errors.md); baseline 32 tests pass; native scope as recorded; curated result `ce8b024` | Retain evidence; G1 review pending |
| [CE-005](TASKS/CE-005-validated-textures.md) | complete | Pre-existing implementation / curated primary snapshot / model not recorded | `ce8b024a51ca8ab3f8a67be0852772193d2abdc4` (curated snapshot) | — | [Historical evidence](EVIDENCE/ce-005-texture-validation.md); baseline 32 tests pass; native scope as recorded; curated result `ce8b024` | Retain evidence; G1 review pending |
| [CE-006](TASKS/CE-006-atomic-reference-startup.md) | complete | Pre-existing implementation / curated primary snapshot / model not recorded | `ce8b024a51ca8ab3f8a67be0852772193d2abdc4` (curated snapshot) | — | [Historical evidence](EVIDENCE/ce-006-startup.md); baseline 32 tests pass; native visual/lifecycle unverified; curated result `ce8b024` | Retain evidence; G1 review pending |
| [CE-007](TASKS/CE-007-render-buffer-contracts.md) | complete | render / `.worktrees/CE-007` / `agent/CE-007` / `gpt-6.3-astra` / `low` | `ce8b024a51ca8ab3f8a67be0852772193d2abdc4` | — | `d842495`; [evidence](EVIDENCE/ce-007-render-buffers.md); integrated 37 tests pass; native not required for storage | CE-008 ready |
| [CE-008](TASKS/CE-008-shared-projection-config.md) | complete | render / `.worktrees/CE-008` / `agent/CE-008` / `gpt-6.3-astra` / `low` | `bcc4d34247da78a1ed928ce62966d965ff17ad08` | CE-007 verified and integrated | `77032d3`; [evidence](EVIDENCE/ce-008-projection.md); integrated 44 tests pass; native untested | CE-009 ready; CE-010/011 serialize afterward |
| [CE-009](TASKS/CE-009-explicit-placement-and-math.md) | complete | render / `.worktrees/CE-009` / `agent/CE-009` / `gpt-6.3-astra` / `low` | `2a1a5bbf5c537587725e5c9aa8ebc2f7e9e9bd9d` | CE-007/008 reviewed, verified and integrated | `c3ec1c7`; [evidence](EVIDENCE/ce-009-placement.md); integrated52 tests pass; native visual unavailable | CE-010 next |
| [CE-010](TASKS/CE-010-viewport-edge-coverage.md) | complete | render / `.worktrees/CE-010` / `agent/CE-010` / `gpt-6.3-astra` / `low` | `17f88a2af5f2f363e75b64169456d6ceb6006f8c` | CE-007/008 satisfied; serialize after CE-009 | `4684974`; [evidence](EVIDENCE/ce-010-viewport.md); integrated61 tests pass; old bounds fail regression; native untested | CE-011 next |
| [CE-011](TASKS/CE-011-far-plane-policy.md) | complete | render / `.worktrees/CE-011-fix` / `agent/CE-011-fix` / `gpt-6.3-astra` / `low` | `38f11d2e5c7d4ec571f0654a9776f7e66cf3061b` | CE-002/008 satisfied; serialize after CE-010 | `b79feec`; [numeric follow-up](EVIDENCE/ce-011-numeric-followup.md); integrated71 tests pass; independent re-review resolves finding | Retain extreme exact-diagonal precision limit for G1 review |
| [CE-012](TASKS/CE-012-perspective-depth-regressions.md) | complete | render / `.worktrees/CE-012` / `agent/CE-012` / `gpt-6.3-astra` / `low` | Original b8e4cfe; integrator rebased on `0414b1d5aa60607d5dd6a420ef4394ac93a7acc7` | CE-009/010/011 accepted; numeric follow-up included | `5708128`, `c76acb5`; [evidence](EVIDENCE/ce-012-perspective-depth.md); integrated86 tests pass; mutation and independent test review pass | G1 rendering evidence ready; native appearance remains open |
| [CE-013](TASKS/CE-013-deterministic-demo-update.md) | complete | navigation / `.worktrees/CE-013` / `agent/CE-013` / `gpt-6.3-astra` / `low` | `ce8b024a51ca8ab3f8a67be0852772193d2abdc4` | — | `24d60f6`, `08f318b`; [evidence](EVIDENCE/ce-013-navigation.md); integrated 41 tests pass; native deferred | CE-014 ready |
| [CE-014](TASKS/CE-014-focus-and-input-reset.md) | complete | navigation / `.worktrees/CE-014` / `agent/CE-014` / `gpt-6.3-astra` / `low` | `bcc4d34247da78a1ed928ce62966d965ff17ad08` | CE-002 and CE-013 verified and integrated | `1fd335c`, `be35d03`; [evidence](EVIDENCE/ce-014-focus.md); integrated 49 tests pass; native focus deferred CE-022 | CE-015 ready |
| [CE-015](TASKS/CE-015-pointer-capture-lifecycle.md) | complete | navigation / `.worktrees/CE-015` / `agent/CE-015` / `gpt-6.3-astra` / `low` | `2a1a5bbf5c537587725e5c9aa8ebc2f7e9e9bd9d` | CE-002/014 satisfied; Q4 acknowledged capture policy | `54c7177`, `3051648`; cleanup integrated90 tests; independent review clear; host probe40/no warning and later98-test native smoke | Retain native recapture/edge checks for CE-022 |
| [CE-016](TASKS/CE-016-surface-resize-and-suspension.md) | complete | navigation / `.worktrees/CE-016` / `agent/CE-016` / `gpt-6.3-astra` / `low` | `a49500ff14366eb9f5d9ca43adffbe1ffd86e4ff` | CE-007/013/015 reviewed, verified and integrated; Q4 fixed internal extent | `524173e`, `cbf8b03`; [evidence](EVIDENCE/ce-016-presentation.md); integrated68 tests pass; independent static review clear; native deferred | CE-017 ready |
| [CE-017](TASKS/CE-017-display-errors-and-exit.md) | complete | navigation / `.worktrees/CE-017` / `agent/CE-017` / `gpt-6.3-astra` / `low` | `b8e4cfec4edaced7bf0355b546705adb7f76dd88` | CE-006/015/016 reviewed and integrated; Q4 recovery policy | `0414b1d`; [evidence](EVIDENCE/ce-017-display.md); integrated80 tests pass; independent review fixes accepted; native exits unobserved | CE-019 ready |
| [CE-018](TASKS/CE-018-performance-protocol.md) | complete | specification / `.worktrees/CE-018` / `agent/CE-018` / `gpt-6.3-astra` / `low` | `ce8b024a51ca8ab3f8a67be0852772193d2abdc4` | Q5 owner agreement | `7340a6d`; [approved protocol](EVIDENCE/performance-protocol.md); integrated 32 tests pass; owner Q5 approved; no measurement | Wait for CE-017 before CE-019 |
| [CE-019](TASKS/CE-019-frame-timing-capture.md) | complete | timing / `.worktrees/CE-019` / `agent/CE-019` / `gpt-6.2-sol` / `medium` | `f8a199d9c66332532f2a5c0d4b47870c6aa6cd9e` | CE-013/017/018 reviewed, verified and integrated; Q5 approved | `8dffea9`; [native smoke](EVIDENCE/ce-019-native-smoke.md); integrated98 tests/release/120-row capture; owner scene/Escape confirmed | CE-020 ready; no performance gate acceptance |
| [CE-020](TASKS/CE-020-repeatable-camera-route.md) | complete | timing / `.worktrees/CE-020` / `agent/CE-020` / `gpt-6.2-sol` / `medium` | `7b8f46a60246c93582830ff251c32ab31a8ed907` | CE-009/018/019 reviewed, verified and integrated; required CE019 native smoke passed | `82e9383`; [native replay](EVIDENCE/ce-020-native-smoke.md); integrated106 tests/release/120-row replay and automatic exit0 pass | CE-021 evidence collection; no gate acceptance |
| [CE-021](TASKS/CE-021-release-baseline-evidence.md) | blocked | integrator collection; timing_review / gpt-6.2-sol / medium read-only audit | Measured `0650b2f99a6831d660a08474ed420f0528be2c3a` | Approved Dell runs missing; host CPU sampling denied; allocation profiler absent; owner stopped run | Three complete off-target diagnostic datasets independently reconciled; [report](EVIDENCE/performance-baseline.md) | Preserve; resume only for missing evidence |
| [CE-022](TASKS/CE-022-g1-readiness-review.md) | blocked | Unassigned / — / — / — / — | — | CE-021, remaining native scenarios and owner G1 acceptance | Not implemented / not verified | No gate review/acceptance performed; owner stopped run |
| [CE-023](TASKS/CE-023-world-contract-decisions.md) | complete | specification / `.worktrees/CE-023` / `agent/CE-023` / `gpt-6.3-astra` / `low` | `bcc4d34247da78a1ed928ce62966d965ff17ad08` | Q6 raised floors option A and Q7 rules owner approved in latest structured reply | `485d9a1`; [evidence](EVIDENCE/ce-023-world-contract.md); integrated41 tests pass; owner Q6/Q7 approved | CE-024 ready |
| [CE-024](TASKS/CE-024-editor-integration-specification.md) | complete | specification / `.worktrees/CE-024` / `agent/CE-024` / `gpt-6.3-astra` / `low` | `2a1a5bbf5c537587725e5c9aa8ebc2f7e9e9bd9d` | CE-023 approved and verified; Q8 decision needed | `9d3372a`; [evidence](EVIDENCE/ce-024-editor-contract.md); integrated52 tests pass; owner Q8 approved | CE-025 and CE-031 ready |
| [CE-025](TASKS/CE-025-prototype-reuse-assessment.md) | complete | specification / `.worktrees/CE-025` / `agent/CE-025` / `gpt-6.3-astra` / `low` | `17f88a2af5f2f363e75b64169456d6ceb6006f8c` | CE-023/024 agreed, reviewed and integrated | `e2bc8a4`; [assessment](EVIDENCE/prototype-assessment.md); integrated61 tests pass; prototype compilation/native not claimed | G2 runtime still waits for G1 acceptance |
| [CE-026](TASKS/CE-026-stable-material-batches.md) | blocked | Unassigned / — / — / — / — | — | CE-022; inherited owner gate(s) unaccepted | Not implemented / not verified | Wait for listed prerequisites; no gate bypass |
| [CE-027](TASKS/CE-027-validated-level-value.md) | blocked | Unassigned / — / — / — / — | — | CE-022, CE-026; inherited owner gate(s) unaccepted | Not implemented / not verified | Wait for listed prerequisites; no gate bypass |
| [CE-028](TASKS/CE-028-world-render-conversion.md) | blocked | Unassigned / — / — / — / — | — | CE-026, CE-027; inherited owner gate(s) unaccepted | Not implemented / not verified | Wait for listed prerequisites; no gate bypass |
| [CE-029](TASKS/CE-029-coherent-world-replacement.md) | blocked | Unassigned / — / — / — / — | — | CE-027, CE-028; inherited owner gate(s) unaccepted | Not implemented / not verified | Wait for listed prerequisites; no gate bypass |
| [CE-030](TASKS/CE-030-g2-readiness-review.md) | blocked | Unassigned / — / — / — / — | — | CE-022, CE-026, CE-027, CE-028, CE-029; inherited owner gate(s) unaccepted | Not implemented / not verified | Wait for listed prerequisites; no gate bypass |
| [CE-031](TASKS/CE-031-walking-behavior-decisions.md) | complete | specification / `.worktrees/CE-031` / `agent/CE-031` / `gpt-6.3-astra` / `low` | `a49500ff14366eb9f5d9ca43adffbe1ffd86e4ff` | CE-023/024 satisfied; Q9/Q10 and G3 scope unapproved | `0c1e169`; [contract](WALKING-CONTRACT.md); integrated61 tests pass; owner Q9/Q10 and conditional scope approved; no gameplay | Wait for G2 owner acceptance before CE-032 onward |
| [CE-032](TASKS/CE-032-bounded-simulation-clock.md) | blocked | Unassigned / — / — / — / — | — | CE-030; inherited owner gate(s) unaccepted | Not implemented / not verified | Wait for listed prerequisites; no gate bypass |
| [CE-033](TASKS/CE-033-player-state-and-intent.md) | blocked | Unassigned / — / — / — / — | — | CE-030, CE-032; inherited owner gate(s) unaccepted | Not implemented / not verified | Wait for listed prerequisites; no gate bypass |
| [CE-034](TASKS/CE-034-world-contact-queries.md) | blocked | Unassigned / — / — / — / — | — | CE-027, CE-029, CE-030; inherited owner gate(s) unaccepted | Not implemented / not verified | Wait for listed prerequisites; no gate bypass |
| [CE-035](TASKS/CE-035-bounded-wall-contacts.md) | blocked | Unassigned / — / — / — / — | — | CE-032, CE-033, CE-034; inherited owner gate(s) unaccepted | Not implemented / not verified | Wait for listed prerequisites; no gate bypass |
| [CE-036](TASKS/CE-036-gravity-and-floor-support.md) | blocked | Unassigned / — / — / — / — | — | CE-035; inherited owner gate(s) unaccepted | Not implemented / not verified | Wait for listed prerequisites; no gate bypass |
| [CE-037](TASKS/CE-037-fall-recovery.md) | blocked | Unassigned / — / — / — / — | — | CE-029, CE-036; inherited owner gate(s) unaccepted | Not implemented / not verified | Wait for listed prerequisites; no gate bypass |
| [CE-038](TASKS/CE-038-walking-preview-host.md) | blocked | Unassigned / — / — / — / — | — | CE-030, CE-033, CE-035, CE-036, CE-037; inherited owner gate(s) unaccepted | Not implemented / not verified | Wait for listed prerequisites; no gate bypass |
| [CE-039](TASKS/CE-039-g3-playable-readiness-review.md) | blocked | Unassigned / — / — / — / — | — | CE-030, CE-032, CE-033, CE-034, CE-035, CE-036, CE-037, CE-038; inherited owner gate(s) unaccepted | Not implemented / not verified | Wait for listed prerequisites; no gate bypass |

## Follow-up integration history

| Task | Isolated assignment and base | Reviewed result and evidence |
| --- | --- | --- |
| CE-011 numeric follow-up | render, `agent/CE-011-fix`, `.worktrees/CE-011-fix`, base `38f11d2e5c7d4ec571f0654a9776f7e66cf3061b`, Astra low | Integrated `b79feec`, 71 tests; [independent review](EVIDENCE/ce-011-independent-review.md) resolved near-plane cancellation. Extreme exact-diagonal precision limit retained. |
| CE-012 rebase | render, `agent/CE-012`, original base `b8e4cfe`, integrator rebased on `0414b1d5aa60607d5dd6a420ef4394ac93a7acc7`, Astra low | `5708128` + `c76acb5`, 86 tests; [independent analytic test review](EVIDENCE/ce-012-independent-test-review.md) and mutation sensitivity. |
| CE-015 probe cleanup | startup_qa, `agent/CE-015-cleanup`, `.worktrees/CE-015-cleanup`, base `55420f0626286c4f5bb95adf14cf2ef2222ccf30`, Sol medium | `54c7177`/`3051648`, 90 tests; [cleanup evidence](EVIDENCE/ce-015-probe-cleanup.md). Bounded private child, live executable pinning, no unsafe/dependency change; host support status40 and no warning. |
| CE-017 review fixes | navigation, `agent/CE-017`, base `b8e4cfec4edaced7bf0355b546705adb7f76dd88`, Astra low | Integrated `0414b1d`, 80 tests; known fatal acquire/present and adapter panic cases reach cleanup; unrelated panics propagate. [Evidence](EVIDENCE/ce-017-display.md). |
| CE-019 review fixes | timing, `agent/CE-019`, base `f8a199d9c66332532f2a5c0d4b47870c6aa6cd9e`, Sol medium | Integrated `8dffea9`, 98 combined tests; per-redraw cached output checks and WGPU_POWER_PREF recording. [Native smoke](EVIDENCE/ce-019-native-smoke.md). |
| CE-020 review fixes | timing, `agent/CE-020`, base `7b8f46a60246c93582830ff251c32ab31a8ed907`, Sol medium | Integrated `82e9383`, 106 tests; coherent abort/live recapture and special-file rejection reviewed. Native replay pending. |

Exact task requirements remain in TASKS and PLAN. Shared App ownership was split
between render setup/placement and host input/timing; the integrator preserved
both caller/test sets. Timing and probe cleanup agreed the private first-main
probe hook and existing probe function as an explicit ownership exception.
No worker edited the primary checkout or another worker's branch.

## Independent reviews and supporting work

| Review or investigation | Agent and configuration | Exact reviewed source / result | Evidence |
| --- | --- | --- | --- |
| CE-016 presentation | specification, gpt-6.3-astra low | `ce471f0` vs `a49500f`; no blocking static finding; native minimize/GPU limitations | [Report](EVIDENCE/ce-016-independent-review.md) |
| CE-011 numeric/winding | specification, gpt-6.3-astra low | `8bc7f0d` then `6a8355b`; concrete cancellation fixed; 120,750 polygon cases | [Report](EVIDENCE/ce-011-independent-review.md) |
| CE-012 analytic assertions | navigation, gpt-6.3-astra low | frozen blob `538829c6cb800de03cb34d89050fb8f624180c9c`; no blocker | [Report](EVIDENCE/ce-012-independent-test-review.md) |
| CE-017 native error boundaries | specification, gpt-6.3-astra low | `eef91db` then `eca6f0c`; two findings fixed and re-reviewed | [Task evidence](EVIDENCE/ce-017-display.md) |
| Isolated negative startup | startup_qa, gpt-6.2-sol medium | `f8a199d`; six actual failed launches, exit1/context; 86 tests | [Report](EVIDENCE/native-negative-startup-review.md) |
| Probe cleanup | timing then timing_review, gpt-6.2-sol medium | `2fc3f19` then `a5819ab`; executable-path finding fixed; four focused tests | [Report](EVIDENCE/ce-015-probe-cleanup.md) |
| CE-019 source and native raw data | timing_review, gpt-6.2-sol medium | `a643a2a` then `f58a9dc`; both findings fixed; 120-row artifact fully reconciles | [Artifact audit](EVIDENCE/ce-019-independent-smoke-audit.md) |
| CE-020 replay/lifecycle/assets | timing_review, gpt-6.2-sol medium | `3e5d9da` then `134f84b`; both findings fixed; eight focused tests | [Task evidence](EVIDENCE/ce-020-reference-replay.md) |
| Current behavior docs | docs, gpt-6-luna high | `6a12223` integrated with corrections as `55420f0`, then `d72365e` as `85fb24d`; 86/98 tests | [Reconciliation](EVIDENCE/documentation-reconciliation.md) |
| Profiling options and capabilities | profiling_options, gpt-6-luna high; initial specification Astra low | Host perf denied; no usable installed allocation profiler; no install/settings changes | [Preflight](EVIDENCE/profiling-capability-preflight.md) |

All review checkouts are isolated detached snapshots under `.worktrees/review-*`.
Detailed source/check identities remain in linked task reports. No review or
compile result stands in for observed native effects or owner acceptance.

## Current execution and next actions

- Integrator: serial native slot, integration, actual verification and this dashboard.
- CE-020 implementation/review is handed off; a short native replay will be run
  next. Owner confirmed availability for that activation and three subsequent
  full 10-second warmup/60-second replay captures.
- Pause competing builds and demos during full captures. Keep each capture in a
  fresh process/directory and freeze the measured revision. Collect every failed
  attempt, raw rows and metadata; do not trim slow frames.
- CE-021 may collect timing evidence after CE-020 native acceptance, but required
  CPU/allocation profiles remain blocked. Host power profile is balanced; host
  GPU access works, while sandbox GPU access does not. Perf remains denied at
  paranoid4. Missing package payloads are not a measured allocation profile.
- CE-022 remains blocked on CE-021, required native scenarios and owner review.
  G2 runtime cannot begin before accepted G1; G3 cannot begin before accepted G2.

## Worker model policy

Initial owner-approved workers used `gpt-6.3-astra` / `low` because requested
Sol/light was unavailable and the owner selected Astra. Historical records are
retained. The later cost policy uses explicit `gpt-6.2-sol` / `medium` for new
implementation, automated testing and code review, and `gpt-6-luna` / `high` for
new documentation, exploration and routine work. Both configurations are
available; no repository override was found. The orchestrator configuration is
unchanged. Completed Astra workers were retained idle rather than terminated.
No new Astra worker was created after the policy update.

Owner constraint: no footage/video review. Only numeric CSV/log artifacts are collected. CE020 native replay passed; three authorized full runs are next, with competing builds/demos paused.

## Final handoff — owner stopped the run

All workers have completed or handed off; no further work is scheduled. CE001–020,
CE023–025 and CE031 are complete within their recorded task scope (24/39).
The reviewed code passes106 tests. CE021 is blocked: all three full runs were
collected on the built-in panel, not the approved Dell, and CPU/allocation
profiling remains unavailable. [Diagnostic report](EVIDENCE/performance-baseline.md).
No footage/video was recorded or reviewed. No readiness gate was accepted.
CE022, CE026–030 and CE032–039 remain blocked. Resuming requires the exact
missing evidence/gate decisions; do not silently dispatch downstream runtime.
Personal artwork/map edits remain outside the feature commits.
