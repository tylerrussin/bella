---
name: bella-review-code
description: Review a specified Bella code diff for concrete correctness defects, regressions, asset assumptions, and missing behavior tests without modifying files by default.
---

Read repository `AGENTS.md` and relevant `docs/` pages. Establish the requested review scope and compare against the requested base, not an assumed main branch. Account for existing local edits without resetting or staging them.

Trace changed behavior through callers and data. For rendering changes inspect coordinate/w conventions, near-plane handling, clipping of u/v/w, perspective recovery, framebuffer bounds and depth behavior. For loader/input changes check supported input assumptions, panic paths, state transitions, and asset independence of tests.

Run focused checks or `bash scripts/verify.sh` where useful and permitted. The verifier currently retains warning-level legacy lint debt and only format-checks the new tests; a pass alone does not establish visual correctness. Do not present baseline warnings or speculative product requirements as introduced defects.

Lead with actionable findings ordered by impact. For each, identify the file/line, concrete triggering condition, resulting behavior, and supporting evidence. Distinguish confirmed failures from unverified concerns. If no defects are found, say so and note material untested paths or missing coverage. Do not edit code or perform merges unless the user requests fixes.
