# CE-006: Wire reproducible and atomic demo startup

Milestone: M1. Gate: G1. Traceability: FR-01.

Status: Implemented and verified within CE-006 scope; see [startup evidence](../EVIDENCE/ce-006-startup.md). Native visual acceptance and broader lifecycle checks remain explicitly unverified; no G1 readiness claim.

Dependencies: [CE-003](CE-003-reference-assets.md), [CE-004](CE-004-validated-obj-parser.md), [CE-005](CE-005-validated-textures.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Launch the agreed reference demo or exit with an actionable error.

## Requirements

- Make demo paths, pose and resource selection explicit; build App only after all required assets validate.
- Select the agreed reference scene for cargo run --locked from the root; keep local asset alternatives explicit.
- Handle startup errors at the executable boundary with unsuccessful termination and no usable partial scene.

## Expected files or modules

src/main.rs; src/app.rs; validated asset modules; README.md or current setup section; src/tests.rs.

## Acceptance criteria

- Documented startup no longer relies on ignored room.obj or untracked personal art.
- Missing OBJ, missing/corrupt PNG and invalid OBJ identify the failing resource and remedy.
- Failure of the second resource does not expose a partly initialized App.

## Testing requirements

- Add headless startup/resource-construction success and failure tests using temporary paths.
- Perform positive and negative native launches with the reference set when a display is available; run bash scripts/verify.sh.

## Completion conditions

- Setup instructions and observed startup results are recorded; outstanding display limitations remain explicit.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
