# CE-009: Move demo placement out of the renderer

Milestone: M2. Gate: G1. Traceability: FR-04.

Status: Integrated and reviewed within task scope at `c76acb5`. The linked evidence and [integration review](../EVIDENCE/orchestration-integrations.md) record checks and limits; G1 remains open.

Dependencies: [CE-007](CE-007-render-buffer-contracts.md), [CE-008](CE-008-shared-projection-config.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Make world placement and mathematical conventions explicit to callers.

## Requirements

- Move demo Rx/Rz/+16 Z composition into demo/App setup; pass world matrices to drawing and clear frame/depth once per frame.
- Document row-vector composition, axes, angular units and the rigid-inverse assumption.
- Add explicit point/direction construction where useful while preserving existing Vec3 operator w behavior.

## Expected files or modules

src/app.rs; src/renderer/renderer.rs; src/math/vec3.rs; src/math/mat4.rs; src/tests.rs; docs/architecture.md.

## Acceptance criteria

- Equivalent explicit demo transforms produce the same supported render output.
- Identity-world geometry has no hidden +16 offset; multiple draws share depth after one clear.
- Points translate, directions do not, and composition order is backed by deterministic examples.

## Testing requirements

- Add identity/explicit transform equivalence, rotation/composition and point/direction tests; retain camera inverse tests.
- Compare the reference scene visually when possible and run bash scripts/verify.sh.

## Completion conditions

- No rendering entry point encodes demo world placement and conventions match tested behavior.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
