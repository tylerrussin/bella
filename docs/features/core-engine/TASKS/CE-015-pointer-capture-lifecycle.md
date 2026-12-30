# CE-015: Handle capture success, failure and release explicitly

Milestone: M3. Gate: G1. Traceability: FR-03; Q4.

Status: Integrated and reviewed within task scope at `c76acb5`. See [CE-015 evidence](../EVIDENCE/ce-015-capture.md) and the [integration review](../EVIDENCE/orchestration-integrations.md). Native capture/fallback/edge traversal remain unobserved; G1 acceptance remains outstanding.

Dependencies: [CE-002](CE-002-g1-behavior-decisions.md), [CE-014](CE-014-focus-and-input-reset.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Keep cursor visibility and navigation activation consistent with actual capture.

## Requirements

- Keep OS effects in the host; return Locked/Confined success or failure to application state.
- Hide the pointer only after successful capture; release/show it on focus loss or navigation deactivation.
- Verify continuous relative device motion for FPS rotation where supported; Confined capture alone does not prove edge-free rotation. Diagnose unsupported relative motion and leave navigation inactive, per [Q4](../DECISIONS.md).
- Implement the selected retry/recapture action and understandable failure instructions; do not assume focus implies capture.

## Expected files or modules

src/main.rs; src/app.rs lifecycle state or focused helper; src/tests.rs.

## Acceptance criteria

- Locked failure followed by Confined success activates the agreed navigation mode.
- Both failures leave a visible usable pointer and inactive look/movement.
- Release/recapture clears input and does not leave contradictory state or trap the pointer.

## Testing requirements

- Use a small fake effect boundary to test capture outcomes and ordering without a real window.
- Run bash scripts/verify.sh; real capture/fallback behavior is checked on the selected target in CE-022.

## Completion conditions

- Capture attempts and acknowledged state are distinct; every failure path has a supported visible outcome.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
