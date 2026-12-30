# CE-005: Validate decoded texture resources

Milestone: M1. Gate: G1. Traceability: FR-01, FR-04.

Status: Complete — task acceptance checks passed on 2026-12-30. See
[implementation and verification evidence](../EVIDENCE/ce-005-texture-validation.md).
No readiness gate passes.

Dependencies: [CE-001](CE-001-baseline-and-document-map.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Create a reliable boundary for immutable RGBA textures.

## Requirements

- Return contextual I/O/decode errors; validate nonzero dimensions and checked byte counts before runtime use.
- Agree and document practical input/decode/allocation limits; reject oversized input before excessive allocation where supported.
- Preserve current point sampling and source art; do not inherit experimental automatic downsampling.

## Expected files or modules

src/app.rs image helper or a focused assets module; src/main.rs module declaration if needed; src/tests.rs; tiny image fixtures.

## Acceptance criteria

- Valid image data yields exact dimensions and RGBA storage.
- Missing, unreadable, corrupt, zero-size, inconsistent and oversized resources fail without a texture being published.
- Errors identify the resource and corrective action; no unexpected panic is used for ordinary bad assets.

## Testing requirements

- Test decode errors with tiny corrupt bytes and dimension/storage validation independently using synthetic values.
- Cover checked-arithmetic limits without allocating huge buffers; run bash scripts/verify.sh.

## Completion conditions

- Validated texture construction is used by the current image-loading path and failure tests pass.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
