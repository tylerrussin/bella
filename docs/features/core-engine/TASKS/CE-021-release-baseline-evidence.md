# CE-021: Capture release performance and allocation evidence

Milestone: M4. Gate: G1. Traceability: FR-06.

Status: Blocked — three off-target diagnostic runs preserved and independently verified; approved Dell baseline and CPU/allocation profiles missing. Work stopped at owner request; see [evidence](../EVIDENCE/performance-baseline.md).

Dependencies: [CE-006](CE-006-atomic-reference-startup.md), [CE-012](CE-012-perspective-depth-regressions.md), [CE-017](CE-017-display-errors-and-exit.md), [CE-018](CE-018-performance-protocol.md), [CE-019](CE-019-frame-timing-capture.md), [CE-020](CE-020-repeatable-camera-route.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Establish measured evidence for the selected reference workload.

## Requirements

- Run the agreed warmup/repetitions on the agreed machine and record revision, asset hashes, scene/triangle/texture metrics and display settings.
- Report median/tails/max/over-budget fraction and per-stage timings; distinguish CPU/presentation-call costs from presentation cadence.
- Collect CPU/allocation profiling separately from clean timing runs and record overhead/limitations; do not optimize in this evidence task.

## Expected files or modules

Proposed EVIDENCE/performance-baseline.md and bounded raw result artifacts; measurement instructions.

## Acceptance criteria

- Each reported statistic is traceable to raw samples and protocol parameters.
- Observed cadence is compared honestly with approximately 16.67 ms; dominant costs or uncertainty are recorded.
- Any shortfall has an explicit owner disposition before G2; no hidden waiver or unmeasured success claim remains.

## Testing requirements

- Recompute summary statistics from saved samples and check complete runs/metadata.
- Run bash scripts/verify.sh on the measured source revision and document unavailable native/profiling prerequisites as blockers.

## Completion conditions

- Release baseline, separate profile observations and shortfall disposition are reviewable; FR-06 remains open if required target measurements are unavailable.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
