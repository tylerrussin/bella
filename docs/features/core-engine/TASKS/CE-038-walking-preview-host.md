# CE-038: Integrate a controlled walking-preview lifecycle

Milestone: M7. Gate: G3 conditional. Traceability: FR-08, FR-09.

Status: Planned; conditional future track, not part of the G1/G2 minimum.

Dependencies: [CE-024](CE-024-editor-integration-specification.md), [CE-030](CE-030-g2-readiness-review.md), [CE-033](CE-033-player-state-and-intent.md), [CE-035](CE-035-bounded-wall-contacts.md), [CE-036](CE-036-gravity-and-floor-support.md), [CE-037](CE-037-fall-recovery.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Expose complete walking behavior through the agreed host transitions.

## Requirements

- Enter preview only after valid body spawn/world and acknowledged capture; bind player/render state to the same world revision.
- Route controls to player simulation and derive camera eye pose; apply focus/capture/resize/suspend policies consistently.
- Return through the specified host action, clear transient state, release pointer and preserve authored/loaded world data. Use a minimal reference-world harness if the separate editor is not yet available.

## Expected files or modules

src/app.rs; src/main.rs; src/input.rs; player/world modules; src/tests.rs; preview usage documentation.

## Acceptance criteria

- Failed spawn/capture leaves the prior host mode usable.
- Preview, suspension, recovery and return do not leak keys, velocity, timing or stale world revisions.
- No editor tools, persistence or undo implementation is smuggled into preview integration.

## Testing requirements

- Test entry/failure/return, focus loss, restore, repeated entry and replacement sequences with injected host effects.
- Run bash scripts/verify.sh and a native reference-world walkthrough using the agreed controls.

## Completion conditions

- The compiled host can exercise completed walking systems; if the editor is absent, evidence explicitly identifies the harness and remaining editor integration.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
