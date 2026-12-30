# CE-035: Resolve wall contacts within the supported movement envelope

Milestone: M7. Gate: G3 conditional. Traceability: FR-09.

Status: Planned; conditional future track, not part of the G1/G2 minimum.

Dependencies: [CE-032](CE-032-bounded-simulation-clock.md), [CE-033](CE-033-player-state-and-intent.md), [CE-034](CE-034-world-contact-queries.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Prevent passing through solid blocks while preserving agreed corner/slide behavior.

## Requirements

- Implement the selected swept/body-contact algorithm using world candidates and deterministic timing.
- Apply agreed contact tolerances, earliest-contact ties, sliding, bounded iterations and exhaustion handling.
- Keep contact code outside camera/editor/rasterizer modules and constrain active use to the documented speed/displacement envelope.

## Expected files or modules

Player contact solver; world queries only if a tested seam is missing; src/tests.rs.

## Acceptance criteria

- Face and diagonal/corner approaches cannot cross solid walls within the supported envelope.
- The largest supported displacement and repeated sliding do not tunnel or oscillate beyond agreed tolerance.
- Iteration exhaustion has a safe deterministic outcome rather than moving through remaining solids.

## Testing requirements

- Test axis/diagonal approaches, exact contact, corners, seams, repeated slide, multiple contacts and maximum displacement.
- Run bash scripts/verify.sh; do not treat small-dt examples alone as tunneling proof.

## Completion conditions

- Contact tests cover the accepted movement envelope and unsupported cases are documented.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
