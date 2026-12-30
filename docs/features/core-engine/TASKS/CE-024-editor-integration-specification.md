# CE-024: Specify authoring and preview integration boundaries

Milestone: M5. Gate: G2. Traceability: FR-08; Q8.

Status: Planned; prerequisites and applicable decisions must be satisfied before execution.

Dependencies: [CE-023](CE-023-world-contract-decisions.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Give future editor work explicit responsibilities and user transitions.

## Requirements

- Agree first tool scope, draft validity, edit visibility, undo granularity, persistence guarantees and dirty-state exit expectations.
- Specify authoring/free-cursor and preview/captured-cursor entry/return, failed preview entry, focus loss and stroke cancellation/completion.
- Define ownership of commands, validated world revisions, camera/player state and rasterization; do not implement tools or infer controls from prototype text.

## Expected files or modules

Proposed EDITOR-INTEGRATION.md; PRD.md; ARCHITECTURE.md; DECISIONS.md.

## Acceptance criteria

- Q8 has an agreed feature boundary and transition table including error outcomes.
- Future player/contact rules remain independent of editor input and camera orientation.
- Persistence/undo promises are stated without accidentally approving the experiment’s file format.

## Testing requirements

- Review transition scenarios for stale input, failed capture, invalid drafts and world replacement.
- Check that 800x600 presentation/pointer requirements are explicit; validate document links.

## Completion conditions

- Owner-approved editor specification is ready for a separate editor feature backlog; no authoring UI is implemented here.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
