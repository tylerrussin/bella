# CE-029: Publish validated world revisions atomically

Milestone: M5. Gate: G2. Traceability: FR-07, FR-08.

Status: Planned; prerequisites and applicable decisions must be satisfied before execution.

Dependencies: [CE-013](CE-013-deterministic-demo-update.md), [CE-014](CE-014-focus-and-input-reset.md), [CE-027](CE-027-validated-level-value.md), [CE-028](CE-028-world-render-conversion.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Prevent mixed world, resource and view state when a level is replaced.

## Requirements

- Build/validate a candidate and derived batches before publishing at an update/frame boundary.
- Retain the previous usable revision on any failure; bind material resources and geometry to the same revision.
- Reset transient input and view/mode state to the valid starting state on success; reserve later player/contact invalidation without implementing gameplay.

## Expected files or modules

src/app.rs; world/scene/material modules; src/tests.rs.

## Acceptance criteria

- Failed replacement leaves prior geometry/resources/revision usable and reports the cause.
- Successful replacement exposes a consistent world/material/view state in one transition.
- Input from the old world cannot move the newly published state unexpectedly.

## Testing requirements

- Inject validation/build failure after candidate construction and prove the old revision is unchanged.
- Test successful replacement, resource reorder, spawn reset and pending input clearing; run bash scripts/verify.sh.

## Completion conditions

- Replacement invariants are compiled, tested and documented without introducing asynchronous loading or persistence.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
