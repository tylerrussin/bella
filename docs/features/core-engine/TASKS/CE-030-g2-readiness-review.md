# CE-030: Verify and review editor-foundation readiness

Milestone: M5. Gate: G2. Traceability: FR-07, FR-08.

Status: Planned; prerequisites and applicable decisions must be satisfied before execution.

Dependencies: [CE-022](CE-022-g1-readiness-review.md), [CE-023](CE-023-world-contract-decisions.md), [CE-024](CE-024-editor-integration-specification.md), [CE-025](CE-025-prototype-reuse-assessment.md), [CE-026](CE-026-stable-material-batches.md), [CE-027](CE-027-validated-level-value.md), [CE-028](CE-028-world-render-conversion.md), [CE-029](CE-029-coherent-world-replacement.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Close G2 without requiring completed editor tools or player collision.

## Requirements

- Collect world/editor decisions, fixture render evidence, prototype disposition and ownership/transition contracts.
- Demonstrate coherent create/replace/material/spawn handling and describe future collision’s shared source of truth.
- Keep authoring tools, save/load UI, undo implementation and gameplay outside this readiness review.

## Expected files or modules

Proposed EVIDENCE/g2.md; WORLD-CONTRACT.md; EDITOR-INTEGRATION.md; ARCHITECTURE.md; docs/architecture.md.

## Acceptance criteria

- Every FR-07/08 criterion has evidence and G1 has an accepted disposition.
- An editor engineer can identify authored-data, runtime and presentation owners and required cursor transitions.
- No prototype control/format is represented as approved solely because code exists.

## Testing requirements

- Run bash scripts/verify.sh, reproduce the contract fixture’s headless/native checks and validate current document links.
- Review each required criterion for an actual result or named blocker.

## Completion conditions

- The owner records G2 pass or blockers; a separate editor implementation can start after pass without waiting for G3.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
