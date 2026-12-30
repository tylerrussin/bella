# Independent CE-016 review

2026-12-30. Reviewer: specification agent, gpt-6.3-astra / low. Detached clean
checkout `.worktrees/review-CE016`, commit `ce471f0c3467c1813b406bcb304b1b4529333248`
compared with `a49500ff14366eb9f5d9ca43adffbe1ffd86e4ff`.

No blocking source findings. Reviewed actual physical resize/DPI dispatch,
internal-buffer preservation, suspend/input/capture/clock gating, rounded fit,
undersized/odd surfaces, shader top-left UVs, binding to uploaded pixels texture,
black pass clear and viewport. Existing policy tests do not exercise GPU output.
This was a static source/dependency review, without a new test run, native window
or independent Naga invocation. Implementation worker's validation is separate.

Locked winit Wayland `is_minimized()` returns None. If the compositor supplies
neither zero size nor suspension, rendering may remain active while minimized.
CE-022 must record actual events/behavior; no observed minimize pass is claimed.
CE-017 still owns returned display-error recovery.
