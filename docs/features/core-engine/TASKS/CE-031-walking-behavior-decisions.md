# CE-031: Agree walking, contact and recovery behavior

Milestone: M6. Gate: G3 conditional. Traceability: FR-09; Q9, Q10.

Status: Complete. The [walking contract](../WALKING-CONTRACT.md) records owner approval of Q9/Q10 and conditional G3 scope. CE-030 acceptance still blocks implementation.

Dependencies: [CE-023](CE-023-world-contract-decisions.md), [CE-024](CE-024-editor-integration-specification.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Settle the player acceptance envelope before implementing gameplay.

## Requirements

- Agree body/eye dimensions, spawn clearance, speed/acceleration, diagonals, sliding/corners, support/landing/step behavior and jumping scope.
- Choose timestep/catch-up/displacement limits, contact shape/algorithm, tolerances and bounded failure policy using architecture alternatives.
- Agree fall recovery trigger/destination, invalid destination outcome, repeated recovery and mode-return behavior.

## Expected files or modules

DECISIONS.md; proposed WALKING-CONTRACT.md; PRD.md; ARCHITECTURE.md.

## Acceptance criteria

- Q9/Q10 and algorithm/timing decisions are explicit and jointly testable.
- The largest supported displacement and the meaning of no wall/floor tunneling are specified.
- Holes/map edges permit falling; future slopes are identified as unsupported extensions.

## Testing requirements

- Review concrete wall/corner/hole/edge/landing/recovery and stall scenarios against the contract.
- No chosen constant is inferred from camera or prototype comments; validate document references.

## Completion conditions

- Owner agreement is recorded before dependent G3 implementation. This specification task can precede G2 pass; gameplay tasks cannot.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.

## Specification review

Reviewed clean base a49500ff14366eb9f5d9ca43adffbe1ffd86e4ff against Q6–8
and the 2026-12-30 structured owner replies for Q9/Q10. Tabletop review in
the contract covers spawn versus partial support, sides, corners, undersides,
edges, landing, stalls and recovery. Checked fixture coordinates, the maximum
endpoint displacement (about 0.202759 m per tick), one-second stall accounting
and all 11 relative links. No physics or native preview was implemented or run.

`bash scripts/verify.sh` with CARGO_TARGET_DIR unset passed the scoped format
check, 61 active tests, Clippy, compiler checks and debug build. Existing
warnings remain (14 binary Clippy and 7 binary build warnings). Gameplay
verification belongs to CE-032–039 after the G2 gate.
