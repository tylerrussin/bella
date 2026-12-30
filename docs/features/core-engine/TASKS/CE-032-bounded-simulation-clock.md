# CE-032: Add the agreed bounded player simulation clock

Milestone: M6. Gate: G3 conditional. Traceability: FR-09.

Status: Planned; conditional future track, not part of the G1/G2 minimum.

Dependencies: [CE-030](CE-030-g2-readiness-review.md), [CE-031](CE-031-walking-behavior-decisions.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Provide deterministic player steps with an explicit stall policy.

## Requirements

- Implement the selected fixed-step accumulator or agreed alternative with bounded catch-up and excess-time handling.
- Keep existing variable-step demo navigation separate; reset on suspend, mode changes and world replacement.
- Expose deterministic step input/output suitable for later player integration without adding collisions here.

## Expected files or modules

src/app.rs; proposed simulation timing module; src/main.rs declarations; src/tests.rs.

## Acceptance criteria

- Identical elapsed-time sequences produce the agreed step sequence within the contract’s numeric tolerance.
- Zero elapsed time, long stalls and restore cannot cause unbounded work or unsupported displacement.
- Demo dt cap and controls retain their G1 behavior.

## Testing requirements

- Test exact steps, remainder accumulation, catch-up limit, excess-time disposition and suspension resets with synthetic elapsed values.
- Run bash scripts/verify.sh; no sleeps or native timing assumptions.

## Completion conditions

- Simulation timing behavior is compiled and documented against the accepted movement envelope.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
