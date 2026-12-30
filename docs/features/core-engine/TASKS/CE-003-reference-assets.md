# CE-003: Provide an approved reference scene and texture

Milestone: M1. Gate: G1. Traceability: FR-01.

Status: Complete (2026-12-30); CE-002 Q2 authorizes original tracked assets.
See [delivery and verification evidence](../EVIDENCE/ce-003-reference-assets.md)
and the [asset contract](../../../../assets/reference/README.md). Default startup
wiring remains CE-006; no readiness gate is passed.

Dependencies: [CE-002](CE-002-g1-behavior-decisions.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Make a known scene available without another developer’s ignored files.

## Requirements

- Use the selected distribution route; prefer separately named original reference assets if approved.
- Record provenance, permitted access/distribution, hashes, dimensions, triangle count, pose and expected appearance.
- Keep ignore exceptions narrow and do not replace local maps or texture packs.

## Expected files or modules

Proposed assets/reference/; tests/fixtures/ if shared fixtures are appropriate; .gitignore; reference asset documentation.

## Acceptance criteria

- The reference OBJ and nonuniform PNG are obtainable from the documented route and match recorded identities.
- A clean source snapshot can obtain them without undisclosed files or overwriting existing artwork.
- Asset contents fit the agreed import subset and resource limits.

## Testing requirements

- Inspect OBJ/PNG contents and decode/parse them using existing capabilities or the agreed setup route.
- Exercise setup into an empty temporary destination and an occupied destination; confirm the latter preserves unrelated files.

## Completion conditions

- Assets and provenance are reviewable; default startup wiring is left to CE-006.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
