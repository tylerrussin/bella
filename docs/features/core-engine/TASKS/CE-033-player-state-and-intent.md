# CE-033: Separate player body state from camera orientation

Milestone: M6. Gate: G3 conditional. Traceability: FR-09.

Status: Planned; conditional future track, not part of the G1/G2 minimum.

Dependencies: [CE-030](CE-030-g2-readiness-review.md), [CE-031](CE-031-walking-behavior-decisions.md), [CE-032](CE-032-bounded-simulation-clock.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Create a deterministic player controller boundary without embedding contact in Camera.

## Requirements

- Introduce player feet/body position, velocity and grounded state plus movement intent using agreed parameters.
- Convert body pose plus eye offset to camera view; define yaw/pitch ownership and preview initialization.
- Validate body clearance inputs through a replaceable narrow boundary; active walking entry remains disabled until collision/gravity/recovery are complete.

## Expected files or modules

Proposed player/controller module; src/camera.rs; src/app.rs; src/input.rs; src/tests.rs.

## Acceptance criteria

- Movement intent follows the agreed speed/acceleration/diagonal rules.
- Camera changes do not overwrite body velocity/contact state; eye pose is derived consistently.
- Body initialization rejects invalid parameters without calling an unconstrained camera a playable preview.

## Testing requirements

- Test intent vectors, body/eye pose conversion, configured acceleration/diagonals and controller reset using synthetic inputs.
- Run bash scripts/verify.sh and retain demo navigation regressions.

## Completion conditions

- Player state is compiled and headlessly testable; collision-free integration is not exposed as accepted gameplay.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
