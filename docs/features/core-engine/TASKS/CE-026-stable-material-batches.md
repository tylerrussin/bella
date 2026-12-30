# CE-026: Introduce explicit material resolution and draw batches

Milestone: M5. Gate: G2. Traceability: FR-07, FR-08.

Status: Planned; prerequisites and applicable decisions must be satisfied before execution.

Dependencies: [CE-022](CE-022-g1-readiness-review.md), [CE-023](CE-023-world-contract-decisions.md), [CE-025](CE-025-prototype-reuse-assessment.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Decouple material identity from incidental asset-array ordering.

## Requirements

- Implement the agreed stable logical key to validated runtime resource mapping.
- Give each draw batch an explicit material handle and transform; share one frame/depth clear across batches.
- Reject unknown/stale handles and duplicate keys according to the contract; avoid recursive whole-pack loading or a general resource manager.

## Expected files or modules

src/scene.rs if selectively adopted, otherwise focused scene/material modules; src/app.rs; src/main.rs declarations; renderer call sites; src/tests.rs.

## Acceptance criteria

- Reordering resource enumeration cannot change a batch’s logical material.
- Missing/duplicate references fail clearly rather than defaulting to material zero or truncating a zip.
- Two materials draw with shared depth and explicit world placement.

## Testing requirements

- Test resource reorder, duplicate/missing keys, invalid handles, empty batches and two-material occlusion in both submission orders.
- Run bash scripts/verify.sh; use only tiny approved reference textures.

## Completion conditions

- Explicit validated batches are compiled and tested; no material persistence format is chosen implicitly.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
