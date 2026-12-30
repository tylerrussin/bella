# CE-023: Agree the editor-facing world contract

Milestone: M5. Gate: G2. Traceability: FR-07; Q6, Q7.

Status: Planned; prerequisites and applicable decisions must be satisfied before execution.

Dependencies: [CE-002](CE-002-g1-behavior-decisions.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Select supported world semantics before choosing their authoritative representation.

## Requirements

- Agree dimensions, origin/scale, floor elevations, wall heights, ceiling/stacking scope, material identity and feet/spawn orientation conventions.
- Define empty space, map edges, wall-without-floor legality, invalid material/spawn handling and replacement invariants.
- Describe a small floor/wall/spawn fixture with an interior hole and an open edge; revisit the conditional grid recommendation if heights require it.

## Expected files or modules

PRD.md; ARCHITECTURE.md; DECISIONS.md; proposed WORLD-CONTRACT.md.

## Acceptance criteria

- Q6/Q7 are recorded decisions rather than inherited prototype constants.
- Coordinates, material references and empty/support/solid meanings are precise enough for render and contact consumers.
- G2 cell-level spawn checks and later G3 body-clearance checks are distinguished.

## Testing requirements

- Tabletop-check the fixture, cell boundaries, invalid references and spawn cases against the written rules.
- Check local references; no gameplay implementation test is claimed for a contract-only change.

## Completion conditions

- Owner agreement is recorded; representation-dependent tasks stay blocked until the contract is settled. Specification may proceed before G1 passes.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
