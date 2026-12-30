# CE-020: Replay the agreed performance camera route

Milestone: M4. Gate: G1. Traceability: FR-06.

Status: Complete within CE-020 scope — reviewed source, 106-test integrated verification and actual native release replay passed; see [native replay evidence](../EVIDENCE/ce-020-native-smoke.md). No performance/gate acceptance.

Dependencies: [CE-009](CE-009-explicit-placement-and-math.md), [CE-018](CE-018-performance-protocol.md), [CE-019](CE-019-frame-timing-capture.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Remove manual navigation variation from release comparisons.

## Requirements

- Provide a narrow opt-in route runner using agreed poses/time progression, source scene identity and capture duration.
- Preserve ordinary demo controls when replay is disabled; define input handling and exit during replay.
- Emit route identity and build/source/asset metadata with results; no benchmark framework or fixed player simulation is required.

## Expected files or modules

src/app.rs; focused performance/route module; reference route data; usage documentation; src/tests.rs.

## Acceptance criteria

- The same route time produces the same camera pose and scene selection.
- Warmup/capture phases follow the agreed protocol and replay stops predictably.
- Normal startup and Escape/native close still work.

## Testing requirements

- Test known route sample poses, endpoints and phase transitions without a display.
- Run bash scripts/verify.sh and one native release replay to confirm metadata and controls.

## Completion conditions

- The documented release command and route artifact reproduce a comparable camera workload.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.

[Implementation, replay commands and checks](../EVIDENCE/ce-020-reference-replay.md).
