# CE-002 completed decision review

Updated 2026-12-30 after the project owner's structured reply to the CE-002
questions. **CE-002 is complete**; CE-001 is complete, Q1–Q4 owner agreement is
recorded in the [decision record](../DECISIONS.md), and the scoped acceptance
review is complete. No G1/G2/G3 gate passes and no runtime change is delivered.

## Owner reply and resulting contracts

The conversation reply approved Ubuntu on the current computer, new original
tracked reference assets, inclusive near/far clipping, and the lifecycle policy
with clarifications. Central configuration defaults internal rendering to
800×600 independently of window size; use relative FPS mouse motion where
supported, consume recapture clicks, suspend zero-size rendering, recover from
recoverable presentation errors and exit with diagnostics for unrecoverable
ones. Escape remains exit during renderer development, localized for later
replacement. No new configuration framework is selected.

The decision record now contains the selected far and lifecycle test matrices.
Bounded recovery (Timeout frame skip; Lost/Outdated public surface reconfigure;
16 ms minimum between recovery redraws; exit after three consecutive failed
redraw attempts) is the technical realization of the owner's graceful-error
requirement, not a claim that the owner supplied those numeric bounds. Public
`resize_surface` reconfigures even at unchanged valid size; pixels already
retries acquisition internally once. No device recreation/portability guarantee
is introduced. CE-007/008/015/016/017 criteria and PRD/proposal/plan/task status
were aligned with these decisions; those implementation tasks remain planned.

## Current-computer inspection and limitations

Read-only commands: `/etc/os-release`, `uname -srm`, `lscpu`, `free -b`,
`lspci -nnk`, selected display/session environment variables, `dpkg-query` for
Mesa/Vulkan packages, `xrandr --current`, and GNOME Mutter's
`org.gnome.Mutter.DisplayConfig.GetCurrentState` through `gdbus call`.
The [target table](../DECISIONS.md) records the actual specifications and scales.
No unrelated environment variables, monitor serials or desktop settings are
stored in the evidence.

Sandbox `xrandr` could not open display :0; `loginctl` could not access the system
bus; `/dev/dri` was absent from the sandbox. Read-only escalated xrandr and Mutter
queries succeeded without changing settings. Environment reports Ubuntu
GNOME/Wayland, with XWayland available. Mutter reports scale 1.0 on both displays,
primary 2560×1440 at 59.951 Hz and built-in 1920×1080 at 59.988 Hz. The GPU is
Intel Iris Xe / i915 with Mesa 26.0.8. Actual winit transport and wgpu-selected
backend remain native acceptance evidence, not missing owner decisions; retained
automatic locked-stack selection is explicit. Installed drivers are not proof
of a renderer run or performance. No native/GPU smoke was run for this
decision-only task, and no new minimum-machine or other-platform support claim
is made. Q5 performance protocol remains CE-018.

## Verification after owner clarification

`bash scripts/verify.sh` reran and exited **0**; current complete output is
[ce-002-verify.log](ce-002-verify.log). All 13 tests passed. Test-file rustfmt,
Clippy, all-target check and debug build passed with the existing 20 Clippy
warnings per target and three ordinary unused-variable warnings. No runtime
tests were added for this documentation-only change, following the task/plan
rule. All 340 local Markdown file/fragment links across 51 Markdown files and
edited-document whitespace passed the follow-up checker. The pre-follow-up
snapshot contains 386 files; preservation
comparison confirms 13 intended CE-002 decision/evidence and related
requirement/task document edits, with no source/dependency/asset changes or
removals. The original pre-edit identity and locked-source hashes remain below.

Reviewed acceptance: Q1–Q4 each have dated owner agreement; far crossing/on-plane
and focus/capture/resize/zero-size/error outcomes are explicit enough for tests;
policies match the PRD edge cases and locked APIs, with bounded recovery and no
universal support promise. Required completion criteria are satisfied for this
decision task. Runtime behavior, reference assets, clean setup and actual native/
performance acceptance remain separate tasks; completing CE-002 does not pass G1.

## Historical preparation review — before owner reply

The following record preserves the initial pending disposition and checks. Its
open statuses/draft policies are superseded by the owner reply and current
contracts above. The initial verification log path now holds the successful
rerun against unchanged runtime sources.

Recorded 2026-12-30 for [CE-002](../TASKS/CE-002-g1-behavior-decisions.md).
Initial status before the owner reply: review prepared; task open on owner decisions. The
[decision register](../DECISIONS.md) names B-G1-TARGET, B-G1-ASSETS, B-G1-FAR and
B-G1-LIFECYCLE, all owned by the project owner. No Q1–Q4 answer was recorded in
the inspected guidance, PRD, proposal, plan or conversation. The task requested
owner answers; preparing drafts does not supply that agreement. No gate passes.

## Reviewed state and scope

Base HEAD: `c501b5e5467422af18c992bf141cf5d299c0b85f`. The source reviewed was the
dirty working tree, not HEAD alone. `git status --short` showed the same existing
modified Cargo/source/artwork and untracked guidance/docs/tests/experiments as
the [CE-001 baseline status](status-before.txt). CE-001 is complete with its own
evidence; this task does not amend its historical results.

[ce-002-review-before.sha256](ce-002-review-before.sha256) identifies 75 pre-edit
source/test/script/document/guidance/Cargo files, relative to the repository
root. It identifies contents, not an archived reproducible checkout. Changed
document entries intentionally identify earlier content. A separate temporary
snapshot hashed all 381 pre-existing non-generated files (excluding `.git/` and
`target/`), including ignored/untracked art, for preservation comparison.

Changes are limited to the new decision register and this evidence, manifests
and verification log, plus navigation/status updates in PRD.md, ARCHITECTURE.md,
PLAN.md and the CE-002 task. No source, runtime tests, dependencies, assets,
observed-behavior contracts or later-task implementations changed. No commit,
staging, dependency upgrade, native launch or asset redistribution occurred.

## Locked native API and requirement review

Inspected local Cargo registry source for exact Cargo.lock versions:
`winit 0.28.7`, `pixels 0.13.0`, `wgpu 0.16.3`. Source paths below are within each
crate, not claims about newer releases. Dependency source hashes are retained in
[ce-002-native-api.sha256](ce-002-native-api.sha256), with crate-relative paths.

| Reviewed source / API | Finding and implication for drafts |
| --- | --- |
| winit `src/window.rs`: `set_cursor_grab`, `CursorGrabMode`, `set_cursor_visible` | Grab returns `Result`; visibility returns no acknowledgement. Locked is documented unsupported on X11/Windows, Confined on macOS. Locked-then-Confined is a fallible attempt, not a portability promise. Release None can fail; the draft records failure exit rather than claiming release succeeded. |
| winit `src/event.rs`: `Focused`, `KeyboardInput.is_synthetic`, `Resized`, `ScaleFactorChanged`, `Occluded` | Sizes are physical; scale change contains a mutable suggested physical size. Synthetic focus key presses/releases are documented only on X11/Windows; keyboard input has no repeat flag. Release eligibility and repeated-press cases need state tests. Minimize/occlusion signals vary by platform; zero-size suspension alone is not proof every minimize is detected. |
| pixels `src/lib.rs`: `SurfaceTexture::new`, `resize_surface` | Constructor asserts positive dimensions. Resize calls size validation before mutation, despite prose saying zero does nothing. Guard zero sizes in the host. Surface resize leaves internal pixel buffer unchanged; no `resize_buffer` is needed for fixed 800×600. |
| pixels `src/renderers.rs`: `ScalingRenderer`, `ScalingMatrix::new` | Sampler is nearest. Default scale floors a ratio clamped to at least 1, so it uses integer enlargement and crops small surfaces. It does not implement full-image fractional fit. Scaling transform/resize methods are private; `render_with` exposes a custom presentation pass. CE-016 must implement/validate explicit fit if approved; no dependency upgrade is selected. |
| pixels `src/lib.rs`: `Error`, `render`, `render_with` | Errors include adapter/device/surface/texture failures and the enum is non-exhaustive. `render_with` already reconfigures and retries surface acquisition once on any error before returning it. Draft exit applies to the returned error; it promises no extra application retry or device recreation. Print the error chain, since the outer surface error alone omits the underlying cause. |
| wgpu `src/lib.rs`: `SurfaceError` | Timeout, Outdated, Lost and OutOfMemory all have explicit draft returned-error exit outcomes. Native API existence is not evidence those failures were exercised. |
| Active `src/main.rs`, `src/input.rs`, `src/renderer/{renderer,clipping}.rs` | Current host still ignores grab failure, hides pointer and unwraps presentation. Clipper classifies signed distance >=0; active renderer clips near only. Draft contracts are future work, not descriptions of delivered behavior. |

Reviewed against PRD FR-01–04 and its edge cases: Q2 addresses missing/corrupt
resources, clean setup and preservation; Q3 specifies inside/on/outside/crossing
far and both-plane clipping without changing UV/depth conventions; Q4 covers
stale input, capture failure/release, physical resize/DPI, zero extents/restore,
errors and both exit actions. Existing invalid-buffer, viewport, perspective and
import regressions remain assigned to their implementation tasks. Q1 still
requires actual target details; Q5 protocol remains CE-018. No performance or
platform support claim follows from this review.

## Actual verification

`bash scripts/verify.sh` exited **0** against the unchanged runtime source.
Full output: [ce-002-verify.log](ce-002-verify.log).

| Check | Result / limit |
| --- | --- |
| Test-file rustfmt | Passed for `src/tests.rs` only. |
| Locked all-target tests | 13 passed, 0 failed/ignored. No runtime tests added: CE-002 and the plan explicitly require document/link review for decision-only changes. |
| Locked all-target Clippy | Passed with 20 existing warnings per target, including approximate PI; no lint-policy change. |
| Locked all-target check / debug build | Passed with three existing unused-variable warnings (`texture`, `diffuse`, `ambient`). |
| Local Markdown links / fragments | Checked across README, AGENTS, repository skills and docs; all resolved. |
| Task content / whitespace | Q1–Q4 each have a named owner blocker; far and lifecycle draft matrices cover the requested cases; task and plan remain open. Edited Markdown has no trailing whitespace. |
| Preservation comparison | All 381 pre-existing files compared by hash: only the four intended existing feature documents changed; no removals. Added files are limited to this task's decision/evidence artifacts. |

No native smoke, clean-checkout reference setup, failure injection, release
performance capture or hardware support validation ran; none is a decision-only
runtime check. These remain dependent-task evidence. CE-002's blocker-register
criterion is met, and draft policies are testable, but **required owner agreement
is unmet**. Do not treat any dependent behavior as selected until its answer is
recorded and the task status is revisited.
