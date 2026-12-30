# CE-010: Render the final framebuffer row and column

Milestone: M2. Gate: G1. Traceability: FR-02.

Status: Integrated and reviewed within task scope at `c76acb5`. The linked evidence and [integration review](../EVIDENCE/orchestration-integrations.md) record checks and limits; G1 remains open.

Dependencies: [CE-007](CE-007-render-buffer-contracts.md), [CE-008](CE-008-shared-projection-config.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Correct screen clipping without changing the raster coverage model.

## Requirements

- Clip geometric screen coordinates against [0,width] and [0,height]; retain pixel centers and clamped integer sample bounds.
- Keep current full-bright sampling, all-edge-inclusive barycentrics and equal-depth behavior.
- Include the complete transform/project/clip path in the regression.

## Expected files or modules

src/renderer/renderer.rs; src/renderer/rasterizer.rs only if required; src/tests.rs.

## Acceptance criteria

- A covering triangle through the full pipeline can fill every last-row/last-column sample, including the final pixel.
- Geometry crossing all four edges remains bounded; frame/depth guard regions are unchanged.
- Small dimensions and degenerate geometry do not panic or write outside the target.

## Testing requirements

- Add a regression that fails with width-1/height-1 clip planes, plus each edge crossing and 1x1/small-target cases.
- Use sentinel backing storage and run bash scripts/verify.sh.

## Completion conditions

- The focused regression demonstrates the original defect and passes with the correction; no unrelated clipping rewrite is included.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
