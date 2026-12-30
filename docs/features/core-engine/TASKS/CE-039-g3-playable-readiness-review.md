# CE-039: Verify and review playable walking readiness

Milestone: M7. Gate: G3 conditional. Traceability: FR-09.

Status: Planned; conditional future track, not part of the G1/G2 minimum.

Dependencies: [CE-030](CE-030-g2-readiness-review.md), [CE-031](CE-031-walking-behavior-decisions.md), [CE-032](CE-032-bounded-simulation-clock.md), [CE-033](CE-033-player-state-and-intent.md), [CE-034](CE-034-world-contact-queries.md), [CE-035](CE-035-bounded-wall-contacts.md), [CE-036](CE-036-gravity-and-floor-support.md), [CE-037](CE-037-fall-recovery.md), [CE-038](CE-038-walking-preview-host.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Close G3 only when the visible world and accepted movement behavior agree.

## Requirements

- Run the agreed world route through walls/corners, supported floor, hole, edge, landing where supported and repeated recovery.
- Confirm body/spawn validation, largest movement/timing envelope and lifecycle resets against the same rendered world revision.
- Record separate-editor integration limitations and do not call a harness an integrated editor feature.

## Expected files or modules

Proposed EVIDENCE/g3.md; WALKING-CONTRACT.md; observed architecture/behavior documentation.

## Acceptance criteria

- Every FR-09 criterion has deterministic and relevant native evidence.
- No supported movement crosses walls/floors incorrectly; gaps/edges permit falling and recovery is repeatable.
- Outstanding required failures keep G3 open; G1/G2 evidence remains traceable.

## Testing requirements

- Run bash scripts/verify.sh on the accepted revision and execute the full native walking/lifecycle matrix.
- Record platform, scene/asset hashes, parameters, route, results, warnings and limitations.

## Completion conditions

- The owner records G3 pass or blockers; no missing player/editor behavior is represented as delivered.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
