# CE-001 source baseline and document map

Recorded 2026-12-30 for [CE-001](../TASKS/CE-001-baseline-and-document-map.md),
M0, FR-04/FR-05. Status: complete; no G1/G2/G3 readiness gate is passed.
This is a documentation-only implementation review, not owner acceptance of a
readiness gate or approval of the proposal's pending behavioral decisions.

## Reviewed source and dirty-state identity

Base HEAD: `c501b5e5467422af18c992bf141cf5d299c0b85f`.
The reviewed source is the working tree captured **before CE-001 edits**, not
HEAD alone. It includes modified Cargo/source files and untracked tests, scripts,
docs, and experiments. No commit, staging, reset, asset overwrite, or dependency
change was performed. The original grouped `git status --short` output is in
[status-before.txt](status-before.txt); directory entries represent untracked
contents, not empty directories.

[baseline-before.sha256](baseline-before.sha256) records SHA-256 identities for
all 76 pre-task files under source, tests, scripts, docs, and repository guidance,
plus Cargo.toml/Cargo.lock and .gitignore. Paths are relative to the repository
root. For unchanged runtime/build/test files, `sha256sum -c` against this manifest
checks identity; the document/guidance entries deliberately identify the earlier
versions and will differ after this task. These hashes identify content but do
not archive or reproduce the dirty checkout from HEAD. A future implementation
must record its own revision/dirty-state evidence rather than silently reuse
this baseline.

Before/after preservation checking additionally hashed all 377 non-generated
files, including local artwork, in a temporary snapshot outside the repository.
Generated `target/` content and Git internals were excluded. The final comparison
found only the documentation/guidance edits and evidence additions listed below;
all pre-existing source, tests, scripts, dependencies, and artwork stayed byte
identical. No pre-existing file was removed. `git status --short` before/after
retains the same grouped entries because changed docs/guidance were already
modified or untracked; the hash comparison distinguishes actual task edits.

Ignored state observed with `git status --short --ignored`: `target/` and
`assets/maps/{cube,room,spaceship,square}.obj`. The runtime assets were present
locally, with these SHA-256 identities:

```text
5c1d9c1af262b7e2a8c68f6d57974643eb6e0eb62b18b9304a0d1680274163b3  assets/maps/room.obj
14c8afce658fded652f701678ccca0d78810916878269fe6ff930dc9c6e6ab6f  assets/maps/cube_texture.png
```

Hashes identify the local assets only; they grant no distribution permission or
clean-checkout setup guarantee. Automated verification did not load them.

## Current document map and historical disposition

| Current authority | Purpose |
| --- | --- |
| [Repository README](../../../../README.md) | Entry commands and navigation |
| [AGENTS.md](../../../../AGENTS.md) | Repository task guidance |
| [Observed architecture](../../../architecture.md) | Actual active flow, ownership, math/buffer contracts, startup/assets, verification and native procedure |
| [PRD](../PRD.md) | Required future outcomes, readiness criteria, agreed direction, pending Q1–Q10 |
| [Architecture proposal](../ARCHITECTURE.md) | Conditional implementation recommendations and alternatives; separate from delivered behavior |
| [Plan](../PLAN.md) and its task index | Assigned scope, prerequisites, decision blockers and completion rules |
| This evidence and its linked artifacts | Named pre-task state, actual checks, warnings and limitations |

The following historical names are absent in the inspected tree. They are
accounted for here as literal historical paths, not broken navigation links.
Their exact historical contents are unavailable; no claim of complete archival
recovery is made. Useful contracts were checked against current source and
consolidated in the **existing** observed architecture guide.

| Absent historical document/reference | Current disposition |
| --- | --- |
| `docs/technical-audit.md` (including the PRD's incorrectly relative `../technical-audit.md`) | Current findings and limitations are described in observed architecture, PRD current-state table, and this actual verification record. Earlier audit results remain historical attribution, not a current gate pass. |
| `docs/architecture-overview.md` | Current observed architecture is `docs/architecture.md`; removed the proposal's false claim that this page is missing. |
| `docs/behavior-and-data.md` | Math, UV/depth, buffer, navigation, loader, and asset contracts are consolidated in observed architecture. |
| `docs/testing.md` | Current script scope, baseline coverage/debt and native smoke procedure are consolidated in observed architecture. |
| `docs/development.md`, `docs/README.md` | README links directly to existing observed/feature/task documents; no replacement index is needed. |
| `docs/features/foundation-readiness-prd.md`, old singular `feature/` reference | Current requirement document is `docs/features/core-engine/PRD.md`. |
| Historical core-demo and level-editor specifications | No current authoritative specifications exist under those names; no placeholder or prototype controls are promoted to a specification. CE-024 owns the future editor integration contract. |
| `docs/parallel-agents.md` | Removed the absent reference from repository guidance; retained the rule to launch additional agents only when requested. |

The two repository skills that referenced removed behavior/testing pages now
point to the consolidated observed guide. No skill workflow policy changed.

## Toolchain, commands, and active module tree

Observed environment (not a minimum-version or supported-target declaration):

```text
Ubuntu 26.04.1 LTS; Linux 7.0.0-48-generic x86_64
rustc 1.95.0 (59807616e 2026-04-14)
host: x86_64-unknown-linux-gnu; LLVM 22.1.2
cargo 1.95.0 (f2d3ce0bd 2026-03-21)
rustfmt 1.9.0-stable (59807616e1 2026-04-14)
clippy 0.1.95 (59807616e1 2026-04-14)
```

Collected with `rustc -Vv`, `cargo -V`, `rustfmt -V`, `cargo clippy -V`,
`uname -srm`, and `/etc/os-release`. The single Cargo binary uses edition 2024;
direct declarations remain winit 0.28, pixels 0.13, image 0.25 and rand 0.8.
The lockfile is identified by the pre-task manifest, without upgrading it.

Commands from the repository root:

- `cargo test --locked`: headless binary-module tests using the tiny OBJ fixture.
- `bash scripts/verify.sh`: the required format/test/lint/check/debug-build gate.
- `cargo run --locked`: native demo; requires local scene/texture, display and
  usable GPU presentation. Not executed by CE-001.

The active tree follows declarations from `src/main.rs` and the child `mod.rs`
files (presence on disk alone does not imply compilation):

```text
main.rs                       window / winit loop / pixels presentation
├── app.rs                    state, startup, navigation update, render call
├── input.rs                  WASD and raw mouse state
├── camera.rs                 camera pose / basis
├── math/mod.rs
│   ├── vec3.rs
│   ├── mat4.rs
│   └── vec2.rs
├── geometry/mod.rs
│   ├── triangle.rs
│   └── mesh.rs
├── loader/mod.rs
│   └── obj.rs
├── renderer/mod.rs
│   ├── rasterizer.rs
│   ├── clipping.rs
│   ├── lighting.rs
│   └── renderer.rs
└── tests.rs                   cfg(test) only; 13 tests
```

`src/level.rs`, `src/scene.rs`, `src/editor/mod.rs`, and `src/editor/ui.rs`
remain outside that tree and test coverage. They do not deliver an editor,
persistence workflow, collision or walking preview.

## Decisions used and task changes

CE-001 has no dependency and selects no pending product behavior. The task and
plan authorize recording the dirty state and repairing documentation while
preserving the native single-crate CPU architecture and unrelated work. The
existing `docs/architecture.md` was selected for contract consolidation because
it already owns observed behavior, math, buffers and experimental status.
Q1–Q4 remain for CE-002; Q5 and Q6–Q10 remain with their assigned decision tasks.
No architecture recommendation, asset permission, far policy, lifecycle policy,
performance threshold, world representation or gameplay constant is approved
by this baseline.

Task edits: README.md, AGENTS.md, the existing observed architecture guide,
feature PRD/proposal, plan/task completion status, and stale documentation paths
in the fix-bug/implement-feature repository skills. Added this evidence,
pre-task status, pre-task hashes, and actual verification log. Runtime source,
fixtures, `scripts/verify.sh`, Cargo files, ignored maps and local art were
inspected and preserved.

## Actual verification and limitations

`bash scripts/verify.sh` exited **0**. The complete output is retained in
[verify.log](verify.log). It ran against the identified pre-task runtime source;
that source and the script remained byte identical at completion.

| Check | Actual result and scope |
| --- | --- |
| `rustfmt --edition 2024 --check src/tests.rs` | Passed for this one file; no whole-project format claim. |
| `cargo test --locked --all-targets` | 13 passed, 0 failed/ignored; no window or ignored demo assets needed. |
| `cargo clippy --locked --all-targets -- -W clippy::approx_constant` | Passed with 20 warnings per target (duplicates across targets), including legacy approximate PI. |
| `cargo check --locked --all-targets` | Passed with three unused-variable warnings per target. |
| `cargo build --locked` | Passed, debug build, with the same three warnings. |
| Local Markdown/reference check | Passed: 313 local links and 12 guidance references across 49 Markdown files (README, AGENTS, repository skills and all docs); inline local file/fragment links and literal repository document references in guidance resolve. |
| Before/after status and content comparison | Only intended documentation/guidance changes and evidence additions; no runtime/build/test/asset modifications or removals. |
| Whitespace review | A line-by-line trailing-whitespace scan passed for all nine task-edited Markdown files. Whole-tree `git diff --check` reports pre-existing trailing spaces in `src/loader/obj.rs:46` and `src/renderer/rasterizer.rs:28`; left untouched. |

Compiler warnings are unused `texture` in rasterizer and `diffuse`/`ambient` in
lighting. Other Clippy warnings include `&Vec` arguments, let-and-return,
argument counts, needless borrows/returns/range loops, length comparisons,
module naming, and collapsible conditionals. No lint exception was broadened.

No behavior changed, so no synthetic runtime regression test was added (per the
plan's document-only verification rule). The relevant checks are navigation,
requirement consistency and content preservation, plus the required verifier.
Native smoke, fresh-clone asset setup, release timing and allocation profiling
were not run and are not CE-001 acceptance requirements. Missing historical
content, uncommitted source and unapproved asset distribution remain explicit
limitations. G1 and all later tasks remain open for their assigned work.
