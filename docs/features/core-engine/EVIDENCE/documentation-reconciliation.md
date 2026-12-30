# Documentation reconciliation

2026-12-30. Documentation-only reconciliation against integrated source
revision `c76acb5` and [orchestration integration evidence](orchestration-integrations.md).
The integration review records the task revisions, verification results and
review scope; this page does not add a readiness or owner acceptance.

## Current state recorded

- CE-001–018 implementation scope is integrated and reviewed within task scope.
  The combined foundation has 86 passing headless tests and passed the required
  verification script at the recorded integration revision. Existing scoped
  formatting and lint warnings remain as documented in the integration report.
- CE-011 uses the configured view-plane z exactly and f64 weighted intersections
  for x/y/UV fields before storing f32 values. The numeric regression set showed
  no interior dropout; extreme-coordinate exact-diagonal samples may still be
  excluded.
- CE-012 analytic perspective, depth, clipping and mutation checks are recorded.
  They establish headless behavior only.
- CE-015 capability probing and requested capture effects are covered headlessly.
  Actual native capture, fallback, release and edge traversal were not observed.
- CE-016 implements internal/physical extent separation, nearest fractional fit,
  black bars and suspension handling. Wayland minimize detection and GPU/native
  presentation effects remain limited or unobserved.
- CE-017 implements bounded recovery, delayed retries and known locked-library
  panic translation. The default panic hook may print low-level details;
  unrelated panics propagate. Real GPU failures and native exits are unobserved.
- No owner accepted G1, G2 or G3. Performance profiling and release baseline
  evidence are outstanding; see [profiling capability preflight](profiling-capability-preflight.md).

The detailed observed contracts are in [architecture.md](../../../architecture.md).
PRD requirements are preserved as a historical discovery snapshot plus current
requirements, and decision entries distinguish agreement from implementation or
gate acceptance. No native result, frame-time result, or allocation measurement
is inferred from headless verification.
