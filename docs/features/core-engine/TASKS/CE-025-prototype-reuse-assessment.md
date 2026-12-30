# CE-025: Assess experimental code for selective reuse

Milestone: M5. Gate: G2. Traceability: FR-08.

Status: Complete. See the [static reuse assessment](../EVIDENCE/prototype-assessment.md). No prototype was activated or accepted as working code.

Dependencies: [CE-023](CE-023-world-contract-decisions.md), [CE-024](CE-024-editor-integration-specification.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Decide what prototype code is useful without promoting untested assumptions.

## Requirements

- Assess level.rs, scene.rs and editor modules against the agreed contracts, module reachability, dependencies and testability.
- Check fixed dimensions, positional material coupling, zipped batch truncation, downsampling, save assumptions and spawn coordinates.
- Account for the grid extending below y=600 and controls beyond x=800; record reuse/rework/reject decisions without wiring the whole prototype.

## Expected files or modules

src/level.rs; src/scene.rs; src/editor/mod.rs and ui.rs (inspect); proposed EVIDENCE/prototype-assessment.md.

## Acceptance criteria

- Each candidate has a reasoned disposition and unmet requirements.
- Compilation and test status are stated accurately: source presence is not coverage.
- Any claimed compilation/usability result identifies the isolated harness/branch and commands; otherwise it remains explicitly unverified.

## Testing requirements

- Perform static coordinate/layout checks against 800x600 and inspect dependency/module reachability.
- If compilation is evaluated, isolate it from the active executable and record errors/results; do not count it as delivered editor support.

## Completion conditions

- Reuse decisions are reviewable and resulting changes are routed into focused tasks rather than a wholesale module activation.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.

## Verification

The linked assessment records the clean reviewed revision, Q4 and Q6–8,
module trace, layout arithmetic, dispositions and follow-up checks. Checked
local links and line references. `bash scripts/verify.sh` with CARGO_TARGET_DIR
unset passed the scoped format check, 52 active tests, Clippy, compiler checks
and debug build. Existing warnings remain (14 binary Clippy and 7 binary build
warnings). This does not compile the experiments. No isolated harness,
editor window or native usability test was run. G1 acceptance still gates
CE-026 and G2 runtime work.
