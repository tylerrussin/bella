# CE-012: Verify perspective mapping and opaque depth end to end

Milestone: M2. Gate: G1. Traceability: FR-02.

Status: Implemented and headless verified. See [perspective and depth evidence](../EVIDENCE/ce-012-perspective-depth.md) for review, mutation checks and limits.

Dependencies: [CE-009](CE-009-explicit-placement-and-math.md), [CE-010](CE-010-viewport-edge-coverage.md), [CE-011](CE-011-far-plane-policy.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Protect the renderer’s essential appearance and occlusion contracts.

## Requirements

- Test varying projection w with a nonuniform multi-texel texture before and after near/screen clipping.
- Calculate selected pixel UV/texel expectations independently of implementation helpers.
- Retain smaller projected-z wins, equal-depth first write, frame/depth clear and degenerate no-op behavior; fix only exposed defects.

## Expected files or modules

src/tests.rs; tiny texture fixtures if needed; src/renderer/clipping.rs and rasterizer.rs only for demonstrated defects.

## Acceptance criteria

- Tests fail if UV perspective recovery or clipped attribute interpolation is removed.
- Distinct-depth opaque surfaces occlude correctly in either order; equal-depth and empty-scene behavior are explicit.
- Invalid supported-boundary cases cannot write nonfinite-derived samples or corrupt depth.

## Testing requirements

- Assert selected exact texels and tolerant expected depth values; test near and each relevant screen clip combination.
- Run the full existing suite and bash scripts/verify.sh; record any narrowly required numerical tolerance.

## Completion conditions

- Regression evidence covers FR-02 appearance/depth criteria without changing lighting or filtering.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
