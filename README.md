# Bella

A native Rust 3D demo with a custom software renderer.

```bash
cargo test --locked
bash scripts/verify.sh
cargo run --locked
```

Run from the repository root. Startup loads the included original
[reference scene and texture](assets/reference/README.md), validates both, and
then creates the window. No ignored maps, personal art, downloads or asset
installation are needed. A graphical session and working graphics backend are
required (selected target: Ubuntu on the owner's computer).

Missing or invalid assets print the failing path, cause and corrective action
and exit with status 1 before creating a window or capturing the cursor. Restore
`assets/reference/scene.obj` and `orientation.png` from the source bundle and
retry from the root. Asset hashes and optional non-overwriting export commands
are in the reference README.

For an explicit local alternative, change the code-level `DemoConfig` passed in
`src/main.rs`: select both paths, camera position/yaw/pitch and world matrix.
There is no automatic local-asset fallback or command-line override. The old
local demo used camera `(5,1.7,5)` and world translation `(0,0,16)`; local art
remains outside the reference bundle and its distribution permission.

Read the [observed architecture, setup, and verification guide](docs/architecture.md)
or [agent instructions](AGENTS.md). Core-engine work is defined by the
[feature requirements](docs/features/core-engine/PRD.md),
[proposed architecture](docs/features/core-engine/ARCHITECTURE.md), and
[task plan](docs/features/core-engine/PLAN.md). The
[parallel-agent execution guide](docs/features/core-engine/EXECUTION.md) covers
task ordering, isolated worktrees and integration. The
[CE-001 baseline](docs/features/core-engine/EVIDENCE/baseline.md) records the
inspected dirty checkout; HEAD alone does not reproduce it.
