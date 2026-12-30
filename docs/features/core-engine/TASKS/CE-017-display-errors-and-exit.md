# CE-017: Report native display failures and preserve exit paths

Milestone: M3. Gate: G1. Traceability: FR-03.

Status: Integrated and independently reviewed within task scope at `c76acb5`. See [CE-017 evidence](../EVIDENCE/ce-017-display.md) and the [integration review](../EVIDENCE/orchestration-integrations.md). Actual GPU failures and native exits remain unobserved; G1 acceptance remains outstanding.

Dependencies: [CE-006](CE-006-atomic-reference-startup.md), [CE-015](CE-015-pointer-capture-lifecycle.md), [CE-016](CE-016-surface-resize-and-suspension.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Terminate or recover from display failures according to the agreed policy.

## Requirements

- Replace expected window/pixels creation, resize and render panics with contextual handling.
- Apply selected [Q4 recovery/exit rules](../DECISIONS.md): Timeout skips a frame; Lost/Outdated reconfigures once through public surface resize before a later redraw; retry redraws are at least 16 ms apart. Three consecutive failed redraw attempts, reconfiguration failure, OutOfMemory or other unhandled errors exit with context. Successful presentation resets the count; zero-size suspension pauses it. Account for pixels' internal acquisition retry; no general device recreation.
- Preserve zero-size suspension and responsive exit events during recovery; keep Escape exit handling localized for later pause-menu replacement.
- Keep Escape and native close available even when navigation/capture is inactive; clean up capture where possible.

## Expected files or modules

src/main.rs; native error helpers if warranted; src/app.rs event outcomes; src/tests.rs.

## Acceptance criteria

- An unrecoverable failure identifies the operation, extent/backend cause and supported remedy.
- Failure handling cannot enter an unbounded redraw/retry loop.
- Escape and close produce exit actions from focused, unfocused, inactive and restored states.

## Testing requirements

- Inject creation/resize/presentation failure outcomes through a focused boundary and assert the selected exit/retry actions.
- Test Escape/close event policy, then run bash scripts/verify.sh; verify actual exits in CE-022.

## Completion conditions

- Native error and normal-exit paths are explicit; tests do not claim to emulate actual GPU loss.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
