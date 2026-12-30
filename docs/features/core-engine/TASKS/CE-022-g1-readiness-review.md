# CE-022: Verify and review dependable-demo readiness

Milestone: M4. Gate: G1. Traceability: FR-01 through FR-06.

Status: Planned; prerequisites and applicable decisions must be satisfied before execution.

Dependencies: [CE-006](CE-006-atomic-reference-startup.md), [CE-007](CE-007-render-buffer-contracts.md), [CE-008](CE-008-shared-projection-config.md), [CE-009](CE-009-explicit-placement-and-math.md), [CE-010](CE-010-viewport-edge-coverage.md), [CE-011](CE-011-far-plane-policy.md), [CE-012](CE-012-perspective-depth-regressions.md), [CE-013](CE-013-deterministic-demo-update.md), [CE-014](CE-014-focus-and-input-reset.md), [CE-015](CE-015-pointer-capture-lifecycle.md), [CE-016](CE-016-surface-resize-and-suspension.md), [CE-017](CE-017-display-errors-and-exit.md), [CE-021](CE-021-release-baseline-evidence.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Close G1 using evidence from a reproducible source and asset set.

## Requirements

- Exercise clean-checkout setup, negative asset startup and native navigation/focus/capture/resize/DPI/minimize/restore/exit on the selected target.
- Update observed architecture, active commands, math/input/buffer contracts and known limitations to match delivered behavior.
- Account for every FR-01..06 criterion, warnings and source/asset identity; preserve the test-only format gate’s limited claim.

## Expected files or modules

EVIDENCE/g1.md (proposed); docs/architecture.md; README.md and current feature docs; scripts/verify.sh inspection only unless a specific check is missing.

## Acceptance criteria

- A contributor can reproduce the reference launch without personal assets.
- Automated regressions and native cases have actual recorded results; close and Escape are tested separately.
- Performance evidence and any shortfall decision are linked; failed or unavailable criteria keep G1 open.

## Testing requirements

- Run bash scripts/verify.sh from the chosen source snapshot with no ignored runtime scenes required by automated tests.
- Execute the documented native smoke matrix and clean setup; validate changed documentation links.

## Completion conditions

- The owner reviews the complete G1 evidence and records pass or remaining blockers; editor authoring does not begin on an assumed pass.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
