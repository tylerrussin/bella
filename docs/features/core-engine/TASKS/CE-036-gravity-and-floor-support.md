# CE-036: Add falling and landing from shared support geometry

Milestone: M7. Gate: G3 conditional. Traceability: FR-09.

Status: Planned; conditional future track, not part of the G1/G2 minimum.

Dependencies: [CE-035](CE-035-bounded-wall-contacts.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Make supported floor, holes and open map edges behave physically as agreed.

## Requirements

- Integrate agreed gravity and vertical motion with support queries and collision handling.
- Handle support footprint, floor contact/landing and grounded transitions under the selected timing envelope.
- Permit loss of support through holes/edges; do not clamp the player to map bounds or add jumping/stepping beyond approved scope.

## Expected files or modules

Player simulation and contacts; world support queries; src/tests.rs.

## Acceptance criteria

- A supported player remains above floor without accumulated downward drift.
- Crossing a hole/map edge transitions to falling and gravity changes vertical velocity.
- Supported landing and largest vertical displacement cannot pass through agreed floor surfaces.

## Testing requirements

- Test standing, ledges, footprint thresholds, holes, outer edges, falling, landing and timing extremes.
- Run bash scripts/verify.sh and compare tested support coordinates with visible geometry fixtures.

## Completion conditions

- Support/fall/landing regressions pass; recovery remains a separate change.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
