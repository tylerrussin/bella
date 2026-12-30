# CE-013: Inject elapsed time into demo navigation

Milestone: M3. Gate: G1. Traceability: FR-04.

Status: Integrated and reviewed within task scope at `c76acb5`. See [CE-013 evidence](../EVIDENCE/ce-013-navigation.md) and the [integration review](../EVIDENCE/orchestration-integrations.md). Native smoke and G1 acceptance remain outstanding.

Dependencies: [CE-001](CE-001-baseline-and-document-map.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Test existing navigation without sleeping or depending on wall-clock timing.

## Requirements

- Collect elapsed time at the host boundary and pass it into deterministic navigation update.
- Preserve the 0.05 cap, speed 5, sensitivity 0.0025, pitch limits, horizontal directions and independent WASD contributions.
- Define input validation for elapsed time and a clock-reset hook for lifecycle suspension; do not introduce player physics.

## Expected files or modules

src/main.rs; src/app.rs; src/input.rs; src/camera.rs; src/tests.rs; observed navigation documentation.

## Acceptance criteria

- Identical pose/input/dt yields identical supported updates.
- Zero/normal/long dt, opposite keys and faster diagonal movement retain documented behavior.
- The host can reset elapsed-time accounting without a catch-up burst.

## Testing requirements

- Add deterministic press/release and timing tests, including cap extremes and horizontal movement at nonzero pitch.
- Run bash scripts/verify.sh without timed sleeps.

## Completion conditions

- Clock collection and navigation integration are separated and no unapproved movement normalization is introduced.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
