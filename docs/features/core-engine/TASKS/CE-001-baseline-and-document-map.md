# CE-001: Establish the source baseline and current document map

Milestone: M0. Gate: G1. Traceability: FR-04, FR-05.

Status: Complete (2026-12-30). See [baseline evidence](../EVIDENCE/baseline.md)
for the reviewed dirty revision, document map, checks, warnings, and limitations.
No runtime behavior or readiness-gate acceptance is included.

Dependencies: None.

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Establish an auditable starting point after the document reorganization.

## Requirements

- Record HEAD, dirty/untracked state, toolchain, current commands and active module tree.
- Repair stale references in the feature PRD/proposal and repository guidance using the current structure; consolidate useful contracts from removed pages in an agreed existing document rather than restoring old names automatically.
- Preserve unrelated edits and ignored art; do not stage the entire tree or claim HEAD reproduces uncommitted work.

## Expected files or modules

AGENTS.md; docs/architecture.md; docs/features/core-engine/PRD.md and ARCHITECTURE.md; README.md; scripts/verify.sh (inspect); proposed EVIDENCE/baseline.md.

## Acceptance criteria

- The authoritative observed architecture, feature requirements and proposed architecture are distinguishable and reachable.
- Missing historical documents are explicitly accounted for; links resolve without empty placeholder specifications.
- A reviewer can distinguish the recorded source baseline from later implementation revisions.

## Testing requirements

- Run bash scripts/verify.sh and record actual results, warnings and formatting scope.
- Check local Markdown references in modified documents; compare git status before/after for unintended changes.

## Completion conditions

- Baseline evidence and corrected navigation are reviewable; no source behavior changes are included.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.
