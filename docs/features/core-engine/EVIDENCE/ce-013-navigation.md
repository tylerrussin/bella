# CE-013 deterministic navigation

Worker source revision `4a76954061de9fe8636b2f45d9a0fa8be1573624` on clean
base `ce8b024a51ca8ab3f8a67be0852772193d2abdc4`. The
[task](../TASKS/CE-013-deterministic-demo-update.md) covers FR-04 after
[CE-001](baseline.md). [Q4](../DECISIONS.md) preserves movement semantics
and requires a reset across lifecycle pauses. Integration review is pending.

## Behavior

The host samples a monotonic clock on MainEventsCleared. The first sample
counts as zero, excluding startup. Suspended and Resumed each clear the
previous sample so the next tick excludes paused time. Reversed timestamps
saturate to zero. Focus, capture, zero-size suspension and input clearing
remain CE-014–017 work.

`App::update(elapsed: Duration)` accepts only nonnegative finite durations
by construction. It caps each contribution at 50 ms before converting to
seconds and discards excess. Each held WASD key independently moves at
5 units/s along the horizontal basis. Opposites cancel at the reference
pose and perpendicular keys produce about 7.07 units/s. The update first
consumes accumulated mouse motion once, including at zero elapsed time.
Yaw and pitch use −0.0025 radians per delta unit with pitch limited to ±1.5.

## Checks

Reference assets verified with `sha256sum` from the worker root:

- `assets/reference/scene.obj` — `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1`
- `assets/reference/orientation.png` — `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37`

The four `tests::ce013` cases exercise zero, 20, 50 and 51 ms, maximum
duration and discarded excess, all four press/release actions, independent
horizontal contributions at high pitch, both pitch limits, mouse accumulation
and orientation before movement, repeatable identical positions and a
synthetic 60-second pause. No test sleeps.

With only task documentation pending, `unset CARGO_TARGET_DIR` followed
by `bash scripts/verify.sh` passed scoped test formatting, all 36 locked
tests, Clippy, all-target checks and the debug build. Warning counts match
[CE-006](ce-006-startup.md) at 26 binary / 20 test for Clippy and 9 binary /
3 test for normal compilation. The worker did not launch the native app.
Interactive visual and input control was unavailable and native checks
are reserved for serial integration work. CE-006 native limits remain.
No performance or gate acceptance is claimed.
