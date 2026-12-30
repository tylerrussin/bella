# CE-007: Validate render extents and borrowed storage

Milestone: M2. Gate: G1. Traceability: FR-02, FR-04.

Status: Integrated and reviewed within task scope at `c76acb5`. The linked evidence and [integration review](../EVIDENCE/orchestration-integrations.md) record checks and limits; G1 remains open.

Dependencies: [CE-001](CE-001-baseline-and-document-map.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Keep invalid dimensions and buffer layouts out of raster inner loops.

## Requirements

- Introduce the smallest validated extent/target/texture-view boundary appropriate to existing functions.
- Use one central internal extent setting, default 800x600, independent of physical window size, per [Q4](../DECISIONS.md). A code-level value suffices; no configuration system is required.
- Require nonzero internal dimensions, checked pixel/RGBA counts, exact frame/depth/texture lengths and supported finite inputs.
- Validate once per public boundary and retain tight inner loops; native zero-sized surfaces are a separate host concern.

## Expected files or modules

src/app.rs; src/renderer/renderer.rs; src/renderer/rasterizer.rs; src/renderer/mod.rs; focused render data types if needed; src/tests.rs.

## Acceptance criteria

- Zero/overflowing extents and inconsistent storage fail before indexing.
- Valid 1x1 and small targets clear and render safely.
- Call sites use validated views without reallocating frame/depth per triangle.

## Testing requirements

- Test each invalid dimension/length class, checked arithmetic and valid small targets; use guarded sub-slices to check adjacent storage.
- Retain existing raster/depth tests and run bash scripts/verify.sh.

## Completion conditions

- Buffer preconditions have one explicit owner and all render entry points used by App satisfy them.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
