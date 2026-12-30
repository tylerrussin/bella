# CE-008: Share validated projection parameters

Milestone: M2. Gate: G1. Traceability: FR-02, FR-04.

Status: Integrated and reviewed within task scope at `c76acb5`. The linked evidence and [integration review](../EVIDENCE/orchestration-integrations.md) record checks and limits; G1 remains open.

Dependencies: [CE-007](CE-007-render-buffer-contracts.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Give matrix creation and clipping one source of projection parameters.

## Requirements

- Introduce finite FOV/aspect/near/far configuration with 0 < FOV < 180 and 0 < near < far.
- Derive aspect from the central configured internal extent (default 800x600, per [Q4](../DECISIONS.md)) and preserve current numerical behavior unless a separate change is agreed.
- Use the configured near plane in the active clip path; reserve far semantics for CE-011.

## Expected files or modules

src/math/mat4.rs; src/app.rs; src/renderer/renderer.rs; src/tests.rs; projection contract documentation.

## Acceptance criteria

- Invalid configurations are rejected before projection.
- Nondefault near values affect both projection and near clipping, removing the duplicated literal.
- Known view points map to expected near/far depth and viewport positions within stated tolerances.

## Testing requirements

- Test invalid/nonfinite parameters, two aspect ratios and nondefault near/far depth mappings.
- Test a triangle around the configured near boundary; run bash scripts/verify.sh.

## Completion conditions

- Projection and near clipping read the same validated configuration and legacy reference appearance is preserved.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
