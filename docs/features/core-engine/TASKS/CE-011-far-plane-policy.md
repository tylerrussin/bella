# CE-011: Implement the agreed near and far boundary behavior

Milestone: M2. Gate: G1. Traceability: FR-02; Q3.

Status: Integrated and independently re-reviewed within task scope at `c76acb5`, including the numeric follow-up. See [clipping evidence](../EVIDENCE/ce-011-view-clipping.md), [numeric follow-up](../EVIDENCE/ce-011-numeric-followup.md), and [integration review](../EVIDENCE/orchestration-integrations.md). Extreme-coordinate exact-diagonal precision limits remain; G1 remains open.

Dependencies: [CE-002](CE-002-g1-behavior-decisions.md), [CE-008](CE-008-shared-projection-config.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Make configured far distance behave according to the recorded decision.

## Requirements

- If clipping is selected, clip near outputs against inclusive view-space far before projection, preserving interpolated source attributes and all split outputs.
- If no far rejection is selected, document the projection-only meaning and test that deliberate behavior instead.
- Do not silently substitute whole-triangle rejection or a fragment depth cutoff for the agreed policy.

## Expected files or modules

src/renderer/renderer.rs; src/renderer/clipping.rs if required; src/tests.rs; DECISIONS.md; rendering contract.

## Acceptance criteria

- Inside/on/outside and crossing near/far cases match the selected policy.
- Nondefault near/far values prove no literal duplicate controls behavior.
- Crossing/split triangles preserve winding, appearance attributes and bounded output.

## Testing requirements

- Add boundary and crossing tests for each selected semantic, including triangles split by multiple planes.
- Use a nonuniform texture where interpolation is checked; run bash scripts/verify.sh.

## Completion conditions

- Q3 agreement, code behavior and tests agree; no far behavior is inferred solely from projection depth.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
