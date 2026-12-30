# CE-014: Clear stale input on focus transitions

Milestone: M3. Gate: G1. Traceability: FR-03.

Status: Integrated and reviewed within task scope at `c76acb5`. See [CE-014 evidence](../EVIDENCE/ce-014-focus.md) and the [integration review](../EVIDENCE/orchestration-integrations.md). Native smoke and G1 acceptance remain outstanding.

Dependencies: [CE-002](CE-002-g1-behavior-decisions.md), [CE-013](CE-013-deterministic-demo-update.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Prevent continued movement and orientation jumps after losing focus.

## Requirements

- Introduce testable active/focused navigation state and a complete held-key/mouse reset operation.
- Discard motion while inactive; require fresh intended movement after focus return according to Q4.
- Handle already-held keys, synthetic/repeated key events and pending deltas; expose capture-related actions for CE-015.

## Expected files or modules

src/input.rs; src/app.rs; src/main.rs focus dispatch; src/tests.rs.

## Acceptance criteria

- Losing focus with WASD and queued motion clears both.
- Returning focus alone produces no motion/look; stale held or synthetic events cannot reactivate navigation.
- A new intended input sequence works after the agreed activation transition.

## Testing requirements

- Test focus loss/return while keys are held, queued and later raw motion, repeats/synthetic activation and fresh press sequences.
- Run bash scripts/verify.sh; record native focus check as part of CE-022.

## Completion conditions

- Headless event-sequence regressions pass and native focus events reach the same state transition.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
