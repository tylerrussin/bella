# CE-023: Agree the editor-facing world contract

Milestone: M5. Gate: G2. Traceability: FR-07; Q6, Q7.

Status: Complete. Owner decisions Q6/Q7 are recorded in the [world contract](../WORLD-CONTRACT.md). G2 remains open.

Dependencies: [CE-002](CE-002-g1-behavior-decisions.md)

Read [the plan](../PLAN.md), [PRD](../PRD.md) and [architecture proposal](../ARCHITECTURE.md). Source paths below are relative to the repository root; bare feature-document names refer to this core-engine folder. New document/module names are proposals, not existing files. The plan’s shared completion rules also apply.

## Objective

Select supported world semantics before choosing their authoritative representation.

## Requirements

- Agree dimensions, origin/scale, floor elevations, wall heights, ceiling/stacking scope, material identity and feet/spawn orientation conventions.
- Define empty space, map edges, wall-without-floor legality, invalid material/spawn handling and replacement invariants.
- Describe a small floor/wall/spawn fixture with an interior hole and an open edge; revisit the conditional grid recommendation if heights require it.

## Expected files or modules

PRD.md; ARCHITECTURE.md; DECISIONS.md; proposed WORLD-CONTRACT.md.

## Acceptance criteria

- Q6/Q7 are recorded decisions rather than inherited prototype constants.
- Coordinates, material references and empty/support/solid meanings are precise enough for render and contact consumers.
- G2 cell-level spawn checks and later G3 body-clearance checks are distinguished.

## Testing requirements

- Tabletop-check the fixture, cell boundaries, invalid references and spawn cases against the written rules.
- Check local references; no gameplay implementation test is claimed for a contract-only change.

## Completion conditions

- Owner agreement is recorded; representation-dependent tasks stay blocked until the contract is settled. Specification may proceed before G1 passes.
- Record the reviewed revision, decisions used, actual checks/results and any limitations in the task or linked evidence. Unmet required criteria keep the task open; do not mark checks passed when they were not run.

## Specification review

Reviewed clean base bcc4d34247da78a1ed928ce62966d965ff17ad08 and the
2026-12-30 structured owner replies under CE-002. The contract supersedes
the uniform-height draft. Manually traced the fixture's 20 cells, interval
boundaries, exposed risers, block bases, both gaps, material identities,
spawn and replacement cases against the agreed rules. The tabletop results
in the contract matched the rules. Both reference asset checksums passed
with `sha256sum --check SHA256SUMS` in assets/reference. No rendering,
collision or gameplay acceptance is claimed. CE-028 owns fixture rendering
and G3 retains body clearance and movement decisions.

All nine relative links resolved. Checked the diagram's dimensions, counts,
raised cell and gap positions. `bash scripts/verify.sh` with CARGO_TARGET_DIR
unset passed all 41 tests, the scoped format check, Clippy, check and debug
build. Existing warnings remain (18 binary Clippy and 8 binary build warnings).
