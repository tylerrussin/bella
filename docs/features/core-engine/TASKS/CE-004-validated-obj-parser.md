# CE-004: Return contextual errors from the limited OBJ loader

Milestone: M1. Gate: G1. Traceability: FR-01, FR-04.

Status: Complete — task acceptance checks passed on 2026-12-30. See
[implementation and verification evidence](../EVIDENCE/ce-004-obj-errors.md).
No readiness gate passes; fallible App startup remains CE-006.

Dependencies: [CE-001](CE-001-baseline-and-document-map.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Prevent panics and silent geometry truncation during OBJ import.

## Requirements

- Separate reader/text parsing from filesystem opening and return structured errors with path/line context.
- Support finite positions/UVs and exactly triangular faces with positive in-range position/UV indices; explicitly document trailing normal-index treatment and ignored metadata.
- Reject unsupported or malformed faces, empty geometry and partial success; handle comments before field validation. Update existing callers in the same change to keep the crate building.

## Expected files or modules

src/loader/obj.rs; src/loader/mod.rs; src/app.rs (caller adaptation only); src/tests.rs; tests/fixtures/; import contract documentation.

## Acceptance criteria

- A valid triangle retains its positions and UV mapping.
- Polygons, negative/zero/out-of-range indices, missing UVs/fields, invalid numbers and nonfinite attributes return understandable errors.
- A malformed later face cannot return a partially successful mesh or panic.

## Testing requirements

- Add deterministic parser tests for supported input, inline comments, every rejected face/index class, empty files and malformed later records.
- Test missing/unreadable resources using deterministic I/O failure injection where OS permissions would be unreliable; run bash scripts/verify.sh.

## Completion conditions

- Regressions pass; all current callers handle the Result explicitly; the supported subset and failure messages are documented.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
