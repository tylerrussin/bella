# Independent CE-021 timing audit

The three full captures match their raw summaries. Their metadata identifies the built-in display, while the approved protocol requires DP-3. All three measured means meet the numerical cadence limit, and all three p95s exceed it. These are off-target results. Retain all three captures. Target verification, separate profiling, and owner disposition of the observed shortfall remain open.

## Per-run cadence

The limits were applied independently before rounding, using exact means and one-based nearest rank. The mean limit is 16.840000 ms, the p95 limit is 17.170000 ms, and exceedances are intervals strictly above 16.670000 ms.

| Run | Rows | Total (ns) | Final overshoot (ns) | Hz | Mean (ms) | Median (ms) | p95 (ms) | p99 (ms) | Max (ms) | Strict exceedance |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3,593 | 60,012,809,088 | 12,809,088 | 59.870552 | 16.702702 | 16.669577 | 25.034391 | 25.673147 | 45.854900 | 1,794 (49.9304%) |
| 2 | 3,593 | 60,012,855,291 | 12,855,291 | 59.870506 | 16.702715 | 16.673119 | 23.282011 | 25.364034 | 48.086498 | 1,830 (50.9324%) |
| 3 | 3,585 | 60,012,232,286 | 12,232,286 | 59.737821 | 16.739814 | 16.670555 | 24.378042 | 25.594435 | 87.188164 | 1,802 (50.2650%) |

The p95 excesses are 7.864391, 6.112011, and 7.208042 ms. Samples were kept in separate runs. Cadence rates ranged from 59.737821 to 59.870552 Hz.

## CPU-side timings

The table reports min–max of each per-run statistic. Every series has 3,585–3,593 rows, the same count as its run's cadence.

| Series (ms) | Mean | Median | p95 | p99 | Max | Strict exceedance count | Strict exceedance fraction |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Route update | 0.000570–0.000612 | 0.000476–0.000486 | 0.000885–0.000905 | 0.001186–0.001309 | 0.025264–0.031134 | 0 | 0% |
| CPU render with clears | 7.145811–7.227962 | 7.377448–7.459130 | 9.288868–9.294685 | 10.644583–11.644880 | 16.541686–18.386556 | 0–4 | 0–0.1113% |
| Presentation call | 9.492725–9.537781 | 9.101575–9.464302 | 16.117038–17.764781 | 18.983860–20.514405 | 39.239300–84.080868 | 159–265 | 4.4253–7.3755% |

The longest interval in each run contains that run's longest presentation call. Run 3's 87.188164 ms interval includes 84.080868 ms in the call and 3.088173 ms in CPU rendering. Presentation-call wall time includes CPU-side blocking. These timers cannot attribute the wait to GPU completion, scanout, compositor scheduling, or any particular resource. The summed update, render, and presentation times fit within every row's cadence. The smallest per-run remainder was 9,779, 10,416, and 10,996 ns. Every row shows one route update, 16 submitted triangles, and 12–21 post-clip triangles.

## Conditions and provenance

Evidence commit `bbb327bc295acb2523df31744a1d8b9a1de87385` records three sequential exit-0 processes at frozen source `0650b2f99a6831d660a08474ed420f0528be2c3a`. The operator log records AC power, balanced mode, and no video recording. Each attempt reports completion after a 10-second warmup and a 60-second `reference-v1` window. The route keys, eye height, and period match the protocol. These artifacts do not independently establish full visibility or background load.

All raw summaries matched, including final overshoots and all four series' quantiles and exceedances. The available executable matched the shared digest `0d063fe44064b8710f778b4598abd069ceecb699843120e108c1348911e555be`. I reconstructed the compile-input digest `c5227deee1dd94c4379c05465fad0e5489323aeb4171043878539a1b7dbc7b82` from committed source files and verified the lockfile and both asset digests. All three report release optimization level 3, blank encoded flags, 800×600 internal and physical dimensions, locked capture, Wayland/Vulkan Iris Xe, unset selection overrides, and requested AutoVsync with effective mode unknown.

All three report monitor `0x1514 (CTO)`, 1920×1080, 59.987 Hz, scale 1, matching the Q1 built-in display. The approved DP-3 target is the Dell P2723D at 2560×1440 and approximately 59.951 Hz. The off-target tails require owner review. They cannot establish a cadence result for DP-3, and any target shortfall requires owner disposition before G2.

Existing preflight found CPU perf-event permissions restricted and no usable allocation profiler. CPU sampling and heap tracing evidence remain missing, which blocks CE-021 completion. No G1 acceptance, 60 FPS pass, or optimization conclusion follows from these captures.

Run `python3 /tmp/bella-ce021-independent.UPfCGh/audit.py` from a Bella checkout with the named Git objects. Pass the frozen release executable as the optional argument to verify its digest.
