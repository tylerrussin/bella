# CE-020 integrated native replay smoke

2026-12-30. Clean checkout `a108bb15006cc2401852155187296a16dc1a2682`,
reviewed CE-020 source `82e9383`. Full verification passed 106 tests and all
required checks. Controlled locked release build passed with existing warnings.

Host launch used BELLA_TIMING_REPLAY=reference-v1, BELLA_TIMING_SMOKE=1 and a
fresh BELLA_TIMING_CAPTURE directory. The owner activated the native window.
Actual result: status complete, 120 rows, 2,001,090,047 ns of intervals, and
normal automatic process exit 0 after saving and pointer cleanup. Route metadata
contains the five approved keys, 20-second period, eye Y1.7 and linear absolute
redraw-time interpolation. [Raw artifacts](ce-020-native-smoke/attempt.txt) retain
all rows, summaries, native metadata and process output. No video was recorded
or reviewed, following the owner's instruction.

Loaded executable SHA256:
`0d063fe44064b8710f778b4598abd069ceecb699843120e108c1348911e555be`.
Metadata records Wayland/Vulkan Intel, the actual display details and verified
reference assets; this short check does not establish the approved Dell baseline. This is a short plumbing/route smoke, not the three full
protocol runs or performance acceptance. The prior CE-019 owner observation
confirmed initial scene and Escape; normal close and broader native lifecycle
checks remain open. No G1/G2/G3 gate is accepted.
