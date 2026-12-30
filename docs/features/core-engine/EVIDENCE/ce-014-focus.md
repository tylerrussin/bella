# CE-014 focus and input reset

[FR-03 task](../TASKS/CE-014-focus-and-input-reset.md) following
[CE-002 Q4](../DECISIONS.md) and [CE-013](ce-013-navigation.md).
Clean worker base `bcc4d34247da78a1ed928ce62966d965ff17ad08`.
Verified the four source edits committed as
`b90dba15d83988727771ea6c00ab78818e273cce`. Integration review pending.

## Transition and evidence

The native WindowEvent branch calls `dispatch`, which forwards Focused to
the same `App::handle_window_event` exercised headlessly. On focus loss
App immediately clears WASD movement and queued motion, ignores further
raw motion and skips navigation. The host resets timing, requests a visible
pointer and releases capture. Focus return waits for a fresh left press.
Only initial focus can request capture automatically. A request resets
the clock. The host checks nonzero client dimensions and feeds back actual
Locked or fallback Confined success as a boolean. Only a pending request
can activate navigation. Escape and close bypass activation checks.

The locked keyboard API has no repeat flag. Each movement key can be
ready, held or awaiting release. A key held at focus loss or pressed while
inactive or synthetically must receive a nonsynthetic release before a new
press can move the camera. An unobserved release while away may require
one extra press/release cycle. Other ready keys remain usable.

After unsetting `CARGO_TARGET_DIR`, `bash scripts/verify.sh` passed test-file
formatting, 46 locked tests, Clippy, compiler checks and the debug build.
Five new CE-014 cases exercise clearing, held keys, synthetic releases and
presses, repeated presses, inactive and pending motion, duplicate focus,
failed and invalidated capture, fresh activation and inactive exit.
Clippy reported 15 binary and 9 test warnings. Compilation reported 8 binary
and 2 test warnings. None pointed to changed files. `git diff --check` passed.

Reference SHA-256 values checked via `sha256sum`:

- `assets/reference/scene.obj` — `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1`
- `assets/reference/orientation.png` — `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37`

No native run or observed focus/capture result. CE-022 owns native checks.
Capture mode reporting, diagnostics and relative motion support remain
CE-015 work. Surface suspension remains CE-016 work. No gate passes here.
