# CE-019: Add opt-in buffered frame timing

Milestone: M4. Gate: G1. Traceability: FR-06.

Status: Complete within CE-019 scope — integrated review, 98-test verification and actual native release smoke passed; see [native evidence](../EVIDENCE/ce-019-native-smoke.md). No performance/gate acceptance.

Dependencies: [CE-013](CE-013-deterministic-demo-update.md), [CE-017](CE-017-display-errors-and-exit.md), [CE-018](CE-018-performance-protocol.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Observe update, CPU-render, presentation-call and cadence costs independently.

## Requirements

- Use monotonic timing around update, render including clears, pixels.render call and redraw-to-redraw intervals.
- Buffer samples and emit after capture; bound storage and exclude warmup/suspended intervals according to the protocol.
- Record counts and metadata; label presentation-call duration as CPU-side timing rather than GPU completion. Keep telemetry off by default.

## Expected files or modules

src/main.rs; src/app.rs; proposed focused performance module; renderer counters only if needed; src/tests.rs.

## Acceptance criteria

- A capture produces sample counts, durations and scene/build/surface metadata without per-frame console output.
- Disabled capture leaves no persistent unbounded sample allocation.
- Suspension/restore and incomplete frames cannot contaminate normal cadence statistics silently.

## Testing requirements

- Test sample accounting, warmup exclusion, bounded capture, suspend gaps and known synthetic distributions.
- Run bash scripts/verify.sh and a short release capture; do not assert machine-specific speed in unit tests.

## Completion conditions

- Opt-in capture is usable and the measured quantities and exclusions are documented.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.

[Implementation, commands and headless checks](../EVIDENCE/ce-019-frame-timing.md).
