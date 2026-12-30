---
name: bella-implement-feature
description: Implement requested features in Bella's native Rust renderer, camera, input, or OBJ loading, with focused behavior tests and verification.
---

Read repository `AGENTS.md` and relevant pages under `docs/` from the working-tree root. Inspect local changes before editing. Trace the requested behavior through the current modules rather than adding a new framework by default.

Clarify acceptance criteria only where missing behavior affects implementation. Do not infer gameplay requirements from experimental code. Preserve the existing homogeneous-coordinate, UV interpolation, and depth conventions described in `docs/architecture.md`.

Implement the smallest coherent change. For CPU behavior, add deterministic tests through the existing binary test harness; use tiny tracked fixtures instead of local scenes. Visual/input changes also need the native smoke checks in `docs/architecture.md` (verification and native smoke checks) when a display and assets are available. Report any manual check that could not be performed.

Run `bash scripts/verify.sh` from the worktree root. Distinguish existing lint/format debt from new failures; do not broaden lint exceptions to make a feature pass. Update affected behavior/architecture docs, inspect the final diff for unrelated edits, and explain the result and checks. Do not commit, merge, launch agents, or publish unless requested.
