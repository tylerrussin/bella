# CE-021 diagnostic timing evidence — blocked

Stopped at the owner's request on 2026-12-30. No further agents, measurements,
footage review, package installs or optimizations are planned in this run.

All three fresh-process captures completed with exit0 on frozen clean source
`0650b2f99a6831d660a08474ed420f0528be2c3a`, after the 106-test verifier passed.
They used release reference-v1, 10-second warmup and 60-second capture. However,
all three recorded the built-in 0x1514 (CTO),1920×1080,59.987 Hz display rather
than the approved Dell DP-3. The orchestrator should have made placement explicit.
These preserved runs are off-target diagnostics, not the approved baseline.

| Run | Rows | Mean interval ms | p95 interval ms | Strict >16.67 ms |
| --- | ---: | ---: | ---: | ---: |
| 1 | 3593 | 16.702702 | 25.034391 | 1794 |
| 2 | 3593 | 16.702715 | 23.282011 | 1830 |
| 3 | 3585 | 16.739814 | 24.378042 | 1802 |

Independent Sol-medium recomputation matched every raw summary field and checked
source/executable/asset/lock hashes, contiguous intervals, update attribution,
route metadata, stage bounds, sequential processes and AC/balanced power. See
[raw data and operator record](ce-021-full/operator.json),
[independent audit](ce-021-full/independent-audit.md) and
[recomputation script](ce-021-full/recompute.py). No video was recorded/reviewed.
The script is preserved as the exact independent audit artifact from this run.

Means meet and p95 values exceed the numerical cutoffs, but this is not a formal
performance result for the approved Dell target. No causal attribution or
optimization follows from stage wall times. CPU sampling is denied on the host
at perf_event_paranoid4; a usable allocation profiler/package payload is absent.
See [capability evidence](profiling-capability-preflight.md). Correct-target runs,
CPU/allocation profiles and the remaining native/gate evidence are still needed.
CE-021 and FR-06 remain open. No G1/G2/G3 gate or performance exception is accepted.
