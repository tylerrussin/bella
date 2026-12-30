# CE-024: Specify authoring and preview integration boundaries

Milestone: M5. Gate: G2. Traceability: FR-08; Q8.

Status: Complete — owner approved all three Q8 proposals on 2026-12-30; see [editor specification](../EDITOR-INTEGRATION.md) and [integration evidence](../EVIDENCE/ce-024-editor-contract.md). No editor implementation or gate acceptance.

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

## Specification review

Reviewed clean base 2a1a5bbf5c537587725e5c9aa8ebc2f7e9e9bd9d under Q4,
Q6 and Q7. Manually traced the proposal's tabletop cases for inverse pointer
mapping, coupled layer edits, stale input, capture failure, world publication
and unsaved document protection. The transitions preserve the last usable
revision on failed preview entry and the draft on failed file replacement.
Checked local links and ran `bash scripts/verify.sh` with CARGO_TARGET_DIR
unset. All 49 tests and the scoped format, lint, check and debug build steps
passed. Existing warnings remain (15 binary Clippy and 8 build warnings).
No native editor interaction, file I/O behavior or walking result was tested.
Tool scope, transitions and persistence guarantees still require owner agreement.
