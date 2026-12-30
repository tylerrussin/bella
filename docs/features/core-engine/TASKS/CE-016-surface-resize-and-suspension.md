# CE-016: Support physical resize, DPI and zero-sized surfaces

Milestone: M3. Gate: G1. Traceability: FR-03; Q4.

Status: Integrated and independently reviewed within task scope at `c76acb5`. See [CE-016 evidence](../EVIDENCE/ce-016-presentation.md) and the [integration review](../EVIDENCE/orchestration-integrations.md). GPU output, actual DPI/minimize events, and native acceptance remain outstanding.

Dependencies: [CE-007](CE-007-render-buffer-contracts.md), [CE-013](CE-013-deterministic-demo-update.md), [CE-015](CE-015-pointer-capture-lifecycle.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Keep a fixed render target safe while the native surface changes.

## Requirements

- Use actual physical window size at creation and resize; handle both resize and scale-factor events.
- Apply [Q4](../DECISIONS.md): full-image aspect-preserving nearest presentation with black bars, including fractional downscaling. Keep the central configured internal extent (default 800x600) independent of physical resize; frame/depth/projection stay unchanged. The locked pixels integer-scaling defaults require explicit presentation work.
- Suspend update/redraw/presentation for zero extent, clear input, wait for events, and reset timing on restore; never resize a surface to zero.

## Expected files or modules

src/main.rs; src/app.rs; presentation/lifecycle helpers only as needed; src/tests.rs.

## Acceptance criteria

- Nonzero resize/DPI changes preserve internal buffer lengths and projection.
- Minimize/restore does not present a zero surface or integrate paused time.
- Aspect/nearest/bar behavior matches Q4, including windows smaller than the internal target.

## Testing requirements

- Test transition sequences including rapid resize, zero/nonzero changes and DPI conversion; test presentation coordinate transforms if introduced.
- Run bash scripts/verify.sh; reserve real scaling/minimize checks for CE-022.

## Completion conditions

- Resize and suspend transitions are wired and deterministic policy tests pass; backend-specific limitations are documented.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
