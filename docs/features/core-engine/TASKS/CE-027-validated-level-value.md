# CE-027: Implement the minimum validated world value

Milestone: M5. Gate: G2. Traceability: FR-07.

Status: Planned; prerequisites and applicable decisions must be satisfied before execution.

Dependencies: [CE-022](CE-022-g1-readiness-review.md), [CE-023](CE-023-world-contract-decisions.md), [CE-026](CE-026-stable-material-batches.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Express the agreed small level contract independently of UI and rasterization.

## Requirements

- Implement the selected representation with explicit origin/scale/heights, materials, spawn and empty-space semantics.
- Validate dimensions, finite data, references and G2 spawn classification; support invalid draft handling only as specified.
- Keep serialization and player body collision out of this change; selectively reuse level.rs only after CE-025.

## Expected files or modules

src/level.rs or a focused world module; src/main.rs declarations; src/tests.rs; contract fixtures.

## Acceptance criteria

- The agreed small fixture can be constructed without prototype default constants.
- Unknown materials, invalid dimensions and unsupported/out-of-bounds spawn return defined errors.
- Holes and outer space remain unsupported rather than automatically filled or bounded.

## Testing requirements

- Add table-driven valid/invalid world tests, coordinate-boundary cases, material reorder and spawn floor/solid cases.
- Run bash scripts/verify.sh; tests require neither a display nor personal assets.

## Completion conditions

- A minimal compiled validated world value exists and matches WORLD-CONTRACT.md without adding editor persistence.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
