# Bella repository guide

- Native Rust 2024 3D demo; Cargo manages dependencies. Read `docs/architecture.md` before changing the rendering pipeline.
- `src/main.rs` owns the window/event loop; `app.rs` coordinates state; `camera.rs` and `input.rs` handle movement; `math/`, `geometry/`, `loader/`, and `renderer/` contain the CPU rendering pipeline.
- Read `docs/architecture.md` (startup, math, and asset contracts) for actual behavior and asset assumptions. There is no database or web UI.
- Inspect `git status --short` before editing. Preserve unrelated work and ignored local assets; never reset or stage the whole tree automatically.
- Keep changes focused and follow nearby code. Avoid dependency upgrades, broad reformatting, and architecture changes unless the task needs them.
- Verify with `bash scripts/verify.sh`. See `docs/architecture.md` (verification and native smoke checks) for existing lint/format debt and manual visual checks. Report checks actually run and any limitations.
- Add deterministic regression tests for behavior changes. `src/tests.rs` exercises the existing binary modules without starting a window; OBJ fixtures live in `tests/fixtures/`.
- Run `cargo run --locked` from the repository root for manual checks; it needs local scene/texture assets and a working display/GPU.
- Never infer gameplay rules from experiments or comments. Update relevant docs when behavior or commands change.
- Reusable task instructions live in `.agents/skills/`; keep work within the assigned task. Launch additional agents only when requested.
- For core-engine task ordering and parallel work, read `docs/features/core-engine/EXECUTION.md` and `PLAN.md` before assigning work. Use a separate branch/worktree per editing agent, explicit file ownership, and one integrator; never run concurrent editors in this checkout. Create workers with `bash scripts/agent-worktree.sh CE-NNN` only after the reviewed baseline is committed. Worktree isolation does not itself authorize delegation or merging.
