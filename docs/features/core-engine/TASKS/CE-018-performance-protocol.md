# CE-018: Agree the release measurement and acceptance protocol

Milestone: M4. Gate: G1. Traceability: FR-06; Q1, Q5.

Status: Complete — owner approved the proposed protocol and tolerances on 2026-12-30; see [protocol](../EVIDENCE/performance-protocol.md) and [integration evidence](../EVIDENCE/orchestration-integrations.md). No measurement or gate acceptance.

Dependencies: [CE-002](CE-002-g1-behavior-decisions.md), [CE-003](CE-003-reference-assets.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Define what performance evidence will mean before collecting it.

## Requirements

- Agree hardware/OS/backend, reference scene complexity, exact camera route, release settings, refresh/presentation policy and run procedure.
- Choose warmup, duration/repetitions, distribution statistics, tolerance and 60 FPS acceptance rule.
- Record whether a measured shortfall blocks G2 and how an actual shortfall will be reviewed; proposed numbers in architecture are not defaults.

## Expected files or modules

DECISIONS.md; proposed EVIDENCE/performance-protocol.md; PRD.md acceptance clarifications.

## Acceptance criteria

- Another engineer can reproduce scene/route, settings and sampling procedure.
- The 16.67 ms comparison and CPU/presentation/cadence meanings are explicit.
- Q5 is resolved or named as a blocker; no universal 60 FPS claim is implied.

## Testing requirements

- Dry-review the procedure against available timer/backend data and the reference scene.
- Validate links and parameters; this decision task requires no FPS test.

## Completion conditions

- The owner’s protocol and acceptance decisions are recorded before CE-021 measurement.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.

## Dry review

Reviewed clean source ce8b024a51ca8ab3f8a67be0852772193d2abdc4 under Q1–4.
Both CE-003 manifest checks passed with `sha256sum --check SHA256SUMS` in
assets/reference. Counted 16 faces and checked the bounds against OBJ vertices.
The route remains before the block (Z ≤5 versus 6), returns to the initial
pose and spans three loops in the timed window. At 60 Hz about 3600 intervals
fit the proposed cap. App's capped movement dt cannot provide raw intervals.
main.rs dispatches updates separately from redraws, hence interval accounting.
Locked pixels 0.13.0 exposes adapter() and requests AutoVsync in its builder.
CE-019/020 must still add telemetry and replay. No native timing, profile or
performance acceptance was attempted. Owner approved the proposed protocol and tolerances after integration review.
