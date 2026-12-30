# CE-028: Render the agreed world contract fixture

Milestone: M5. Gate: G2. Traceability: FR-07.

Status: Planned; prerequisites and applicable decisions must be satisfied before execution.

Dependencies: [CE-009](CE-009-explicit-placement-and-math.md), [CE-026](CE-026-stable-material-batches.md), [CE-027](CE-027-validated-level-value.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Prove the agreed world semantics are representable by the active renderer.

## Requirements

- Generate geometry/material batches from validated level data using agreed world coordinates and winding.
- Keep holes/open edges absent and render through explicit identity placement where world coordinates are already applied.
- Use full rebuilds for the small fixture initially; do not add speculative chunking or an editor UI.

## Expected files or modules

src/level.rs/world geometry conversion; src/scene.rs or material batch module; src/app.rs supported fixture/demo selection; src/tests.rs.

## Acceptance criteria

- The floor/wall/spawn example has expected bounds, visible face winding, UVs and materials.
- Interior hole and open edge are visible gaps with no accidental +16 Z translation.
- The fixture uses the active compiled render entry point and shared depth, not a disconnected generator.

## Testing requirements

- Test generated bounds, face orientation, material assignments and missing surfaces; add headless render assertions at fixed poses.
- Run bash scripts/verify.sh and record a native reference-fixture view when available.

## Completion conditions

- The contract example is checked against actual rendering and its source/asset/pose identity is recorded.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
