# Integrated native presentation smoke

2026-12-30. Verified integration checkout, revision
`d2dcab7130bead23016283ed7662a9fe5706c27a`, clean tracked state. The source is
identical to the 86-test verified CE-012 integration, with scheduling records.
Command from this repository root: `timeout --signal=TERM 8s cargo run --locked`.
The sandbox lacks GPU access; this authorized smoke used host display/GPU access.

Actual result: process remained running until timeout (status 124), without a
fatal application diagnostic. The default physical presentation pipeline reached
native startup. The Wayland-specific registry probe executed. Actual GPU/API,
monitor placement, visual scene, navigation, normal Escape/close and lifecycle
behavior were not inspected. Process survival does not establish those checks
or performance. Seven existing binary warnings remain. Raw output:
[native-smoke-d2dcab7.log](native-smoke-d2dcab7.log).

New warning: a Wayland event queue was destroyed with `wl_registry#2` still
attached. A QA investigation is assigned; this warning is not silently upgraded
to successful resource cleanup. No other visible window is being run concurrently.

SHA-256 identities after this run:

| File | SHA-256 |
| --- | --- |
| target/debug/bella | `8f9177619af29cbf6596c234fa75b95a482e0cd6d57a5018176b17000c6f32c0` |
| assets/reference/scene.obj | `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1` |
| assets/reference/orientation.png | `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37` |

CE-006's visual and normal-exit limits remain. Required native event checks and
performance evidence, plus owner G1 acceptance, are still outstanding.
