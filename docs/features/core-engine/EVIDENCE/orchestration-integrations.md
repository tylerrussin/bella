# Orchestration integration evidence

2026-12-30. Integrator reviewed worker diffs against their exact base
`ce8b024a51ca8ab3f8a67be0852772193d2abdc4`. No readiness gate accepted.
Worker configuration: `gpt-6.3-astra`, `low`, owner-approved in this session.

| Integrated source revision | Result of bash scripts/verify.sh | Review and limits |
| --- | --- | --- |
| `dbc1cef` (same source as curated `ce8b024`) | 32 tests, scoped formatting, Clippy, all-target check and debug build passed in clean integration checkout | Reference hashes and 401 local file links passed; four worktree-helper tests passed separately. Historical native limits retained. |
| `7340a6d` CE-018 | 32 tests and required checks passed | Reviewed timer/backend feasibility, absolute route, cadence/statistics meaning, trace separation; no measurements claimed. Q5 approved afterward. |
| `598b929` CE-023 draft | 32 tests and required checks passed | Reviewed half-open boundaries, hole/open-edge fixture and spawn/material cases. Owner requires elevations or stacking, so foundation is not accepted. |
| `d842495` CE-007 | 37 tests and required checks passed | Reviewed checked lengths, private validated views, integer sampling, nonfinite rejection before depth writes and guard tests. No allocation-capacity guarantee or native acceptance. |
| `08f318b` CE-013 | 41 tests and required checks passed | Preserved CE-007 APIs/tests; adapted new navigation constructor caller in `24d60f6`. Reviewed Duration cap, host reset, key and mouse semantics. Native smoke deferred. |

Existing warning debt remains; CE-007 removes obsolete raster code while replacing
its boundary, reducing warnings. Verification is not whole-project formatting
or a zero-warning gate. No native visual/lifecycle or performance measurement
was performed during these integrations. CE-006's limitations remain in force.

| Later integrated revision | Verification and review |
| --- | --- |
| `485d9a1` CE-023 agreed contract | 41 tests and full script passed; reviewed all owner replies, terrain interval subtraction, floor/base validation and raised fixture. No render or gameplay claim. |
| `77032d3` CE-008 | 44 tests and full script passed; reviewed numerical validation and configured near path; defaults preserved, far behavior deferred. |
| `be35d03` CE-014 | 49 tests and full script passed; preserved both CE-008 and CE-014 test additions while resolving append conflict. Reviewed focus state, capture acknowledgement seam, release quarantine and always-available exit. Native observation deferred to CE-022. |

| `c3ec1c7` CE-009 | 52 tests and full script passed; independent expanded transform equivalence, identity depth and shared multi-draw depth reviewed. Native visual comparison unavailable. |
| `9d3372a` CE-024 | 52 tests and full script passed; owner approved Q8 tools, preview and file/dirty rules. Ten tabletop scenarios reviewed; no editor implementation claim. |

## Additional integrated checks

| Revision | Actual verification and review |
| --- | --- |
| `765eebd` CE-015 | Full script passed 58 tests. Reviewed actual backend detection, safe Wayland capability probe, narrow existing-version dependency, fake effect ordering, release failure, stale capture actions and input reset. Native effect results remain unverified. |
| `4684974` CE-010 | Full script passed 61 tests. Original bounds failed two focused cases; corrected bounds cover final row/column and guarded small targets. Preserved all CE-015 regressions during test append conflict resolution. |
| `e2bc8a4` CE-025 | Full script passed 61 tests. Reviewed source reachability, coordinate and binding traces against agreed contracts. Prototypes stay inactive, compilation/usability explicitly unverified. |

| `0c1e169` CE-031 | Full script passed 61 tests; reviewed owner-approved conditional walking limits and tabletop cases. No gameplay or G2 acceptance. |
| `8bc7f0d` CE-011 | Full script passed 64 tests; reviewed both inclusive planes, all near/far split outputs, winding and UV swaps. Native appearance untested. |
| `cbf8b03` CE-016 | Full script passed 68 tests; preserved clipping tests while appending host regressions. Independent static review found no blocking defects; shader was Naga-validated by implementation worker. GPU/native events remain unobserved. |

## Review follow-ups and renderer completion

| Integrated source | Actual checks |
| --- | --- |
| `b79feec` CE-011 numerical follow-up | Full script passed 71 tests. Three added regressions failed before the fix. Independent re-review resolved boundary/dropout and passed 120,750 polygon comparisons; extreme exact-diagonal precision limit retained. |
| `0414b1d` CE-017 final recovery | Full script passed 80 tests. Independent review's fatal acquisition/present and adapter-override findings were fixed and re-reviewed. Actual GPU failure and normal native exits remain unobserved. |
| `c76acb5` CE-012 | Full script passed 86 tests after integrator rebased the frozen tests onto both reviewed fixes. Independent analytic test review and restored-source mutation runs passed; no native appearance/performance claim. |

| `b0b1d40` isolated startup QA | Full verifier passed86 tests. Four asset failures and two forced backend failures exited1 with expected contextual diagnostics; actual process checks preserved assets. |
| `55420f0` behavior-document reconciliation | Full verifier passed86 tests. Reviewed Luna's15-file documentation patch, corrected smoke-record and completed-CE031 wording. No new native/performance claim. |
