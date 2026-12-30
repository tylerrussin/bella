---
name: bella-fix-bug
description: Diagnose and fix reproducible defects in Bella's Rust rendering pipeline, movement, input, or asset loading, with targeted regression coverage.
---

Read repository `AGENTS.md`, `docs/architecture.md` (verification and native smoke checks), and the relevant architecture/behavior pages. Inspect local changes and record the failing input, expected behavior, actual result, and reproduction command.

Separate environment/asset failures from algorithm defects: native startup needs a display and local scene/texture files, while automated tests use tracked synthetic data. The OBJ loader only supports the documented subset; expanding formats is a feature decision, not an assumed bug fix.

For rendering defects, trace the earliest incorrect stage: transform, culling, near clipping, projection and reciprocal-w preparation, screen clipping, then rasterization/depth. Prefer a small deterministic regression case. Run it against the pre-fix implementation and confirm the relevant failure, then apply a focused fix and rerun it. If reproducing requires unavailable native hardware/assets, state the limit and avoid claiming a confirmed fix.

Run `bash scripts/verify.sh`; perform relevant native smoke checks where possible. Keep existing numerical conventions unless the defect requires changing them, and explain any resulting visual difference. Report the root cause, regression evidence, remaining limitations, and checks run. Do not reset unrelated work or mix in dependency upgrades, broad formatting, commits, or merges unless requested.
