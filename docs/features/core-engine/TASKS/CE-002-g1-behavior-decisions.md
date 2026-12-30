# CE-002: Record G1 asset, rendering and lifecycle decisions

Milestone: M0. Gate: G1. Traceability: FR-01 through FR-04; Q1-Q4.

Status: Complete — owner Q1–Q4 agreement recorded on 2026-12-30, including lifecycle clarifications. CE-001 prerequisite is complete. See the [decision register](../DECISIONS.md) and [actual review evidence](../EVIDENCE/ce-002-review.md). No readiness gate acceptance or runtime implementation is claimed.

Dependencies: [CE-001](CE-001-baseline-and-document-map.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Remove product ambiguities before implementing dependent behavior.

## Requirements

- Record the supported OS/session and CPU/GPU/display environment, permitted asset route, far-boundary semantics and window/capture/error policy.
- Record selected alternatives and rationale against ARCHITECTURE.md; recommendations and existing constants are not approval.
- Allow unresolved decisions to block only their dependent work; performance protocol is handled in CE-018.

## Expected files or modules

PRD.md; ARCHITECTURE.md; proposed DECISIONS.md within this feature.

## Acceptance criteria

- Q1-Q4 each have a recorded owner decision or a named pending blocker.
- Far crossing/on-plane behavior and focus/capture/resize/zero-size/display-error outcomes are precise enough to write tests.
- No unsupported promise of automatic display recovery or platform portability is introduced.

## Testing requirements

- Review each selected behavior against the PRD edge cases and locked native APIs in the repository/dependency source.
- No runtime tests are required for decision-only edits; validate local links.

## Completion conditions

- Owner agreement is recorded for each resolved decision; dependent tasks remain blocked where an answer is missing.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
