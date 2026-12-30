# CE-037: Implement repeatable validated recovery

Milestone: M7. Gate: G3 conditional. Traceability: FR-09; Q10.

Status: Planned; conditional future track, not part of the G1/G2 minimum.

Dependencies: [CE-029](CE-029-coherent-world-replacement.md), [CE-031](CE-031-walking-behavior-decisions.md), [CE-036](CE-036-gravity-and-floor-support.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Return a fallen player to a usable agreed state without stale motion.

## Requirements

- Apply the accepted trigger and resolve/revalidate the destination against the current world and body dimensions.
- Reset velocity, contact state, pending input and simulation timing as agreed.
- Handle invalid/missing destinations with the explicit fallback; never enter an endless respawn loop.

## Expected files or modules

Player recovery policy; src/app.rs mode/error outcomes; world spawn validation; src/tests.rs.

## Acceptance criteria

- Crossing the trigger recovers to the agreed destination once per event.
- Repeated falls/recoveries remain usable and retain no unintended movement.
- A destination invalidated by world replacement follows the agreed failure outcome.

## Testing requirements

- Test trigger boundaries, repeated recovery, nonzero velocity/held input, invalid destinations and changed world revisions.
- Run bash scripts/verify.sh; recovery is tested without requiring editor UI.

## Completion conditions

- Recovery behavior and failures match WALKING-CONTRACT.md and all reset invariants are covered.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
