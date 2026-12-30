# CE-034: Expose solid and support queries from the world

Milestone: M6. Gate: G3 conditional. Traceability: FR-09.

Status: Planned; conditional future track, not part of the G1/G2 minimum.

Dependencies: [CE-027](CE-027-validated-level-value.md), [CE-029](CE-029-coherent-world-replacement.md), [CE-030](CE-030-g2-readiness-review.md), [CE-031](CE-031-walking-behavior-decisions.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Give player simulation the same spatial truth as rendering.

## Requirements

- Derive solid bounds and support surfaces from the validated world revision using shared origin/scale/heights.
- Use a small concrete query API for swept candidate bounds, floor support and spawn-body clearance; add traits only for a demonstrated need.
- Keep out-of-bounds/hole space open and queries free of gravity/recovery policy.

## Expected files or modules

World query module alongside level data; proposed player bounds types; src/tests.rs.

## Acceptance criteria

- Queries agree with generated geometry for walls, supported floor, holes and map edges.
- Swept candidate enumeration includes all potentially crossed cells for the supported displacement.
- Body-clearance checks catch near-corner overlap that a spawn-cell check alone misses.

## Testing requirements

- Test nonzero origins/scales, cell boundaries, wall-without-floor policy, hole/edge support, swept bounds and invalid spawn clearance.
- Compare surface/bounds fixtures with render conversion tests and run bash scripts/verify.sh.

## Completion conditions

- Queries are deterministic and revision-consistent; no invisible edge boundary is introduced.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
