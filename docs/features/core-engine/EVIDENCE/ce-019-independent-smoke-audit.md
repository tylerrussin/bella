# Independent CE-019 native smoke artifact audit

2026-12-30. Reviewer: timing_review agent, gpt-6.2-sol / medium. Read-only
committed artifacts at `7b8f46a60246c93582830ff251c32ab31a8ed907`; no source
edits, native window or rebuild. Python standard-library recomputation used raw
Git blobs, not project summary functions.

All 120 intervals are positive and contiguous. Sum: 2,001,772,828 ns, including
1,772,828 ns final overshoot; observed cadence 59.94686226203486 Hz. All four
series' means, nearest-rank median/p95/p99, maxima and strict >16,670,000 ns
counts/fractions exactly matched summary.csv. There were 66/120 strict cadence
exceedances. This is one live 1-second/2-second smoke, not a performance pass.

Every row records one update; update+render+present costs fit their interval,
with minimum remainder 22,729 ns. Each row submitted 16 triangles; post-clip
counts were 12 for 111 rows and 13 for nine. Terminal attempt state is complete;
the saved-only process log does not itself contain the process exit status.
Owner scene/Escape observations and root-observed status0 are separate evidence.

Compile-input fingerprint reconstructed from `8dffea9` Git blobs, lock and asset
hashes, and actual integrated release executable SHA256 all matched metadata.
Actual metadata identifies 800×600 Wayland/Vulkan Iris Xe/Dell at 59.950 Hz,
release profile and unset selection overrides. Replay, full repetitions,
profiles and G1 owner acceptance remain outstanding.
