# CE-004 limited OBJ validation evidence

Date: 2026-12-30. Status: **complete — task acceptance checks passed**.
FR-01 / FR-04, M1 / G1. No readiness gate passes.

## Scope and reviewed source

Base HEAD: `c501b5e5467422af18c992bf141cf5d299c0b85f`. The checkout was already
substantially dirty, including the OBJ loader and App; tests and documentation
were untracked. HEAD alone does not reproduce these results. Existing work and
local artwork were preserved. No dependencies, rendering behavior, default assets,
commits or staging changed.

CE-001 baseline prerequisite is satisfied by its existing evidence. The plan
explicitly allows CE-004 after baseline without unresolved product decisions.
The strict triangular subset follows architecture proposal §4.1. Technical
choices made here: exactly xyz/uv component counts; optional positive usize
normal indices accepted but ignored without vn-bound checking; all other record
types ignored; 16 MiB encoded-input limit, including comments. These are limited
importer rules, not gameplay decisions or a general OBJ compatibility promise.
The full [observed import contract](../../../architecture.md#current-navigation-import-and-asset-contracts)
documents syntax, errors and remediation.

Reviewed implementation identities (SHA-256):

| File | Hash |
| --- | --- |
| `src/loader/obj.rs` | `e6cbf24a2f71d794e598cfb753b1d932baac17afcf45b2d3cd1954644ba359f2` |
| `src/app.rs` | `33fa937b1229b75dbea08bb325e1bf8433497211b89316d2107f18e9b448c5c2` |
| `src/tests.rs` | `b94af542f9df54db597a91e7eb0f5ac7e557f9d7fad4d2acb53a87d079f0252a` |

Loader opening and BufRead parsing return structured errors with path, optional
one-based line, kind and underlying I/O source. App receives the smallest caller
adaptation: contextual panic at its existing infallible construction boundary.
Tests explicitly unwrap expected successful loads. Atomic fallible App startup
and host exit diagnostics remain CE-006.

## Acceptance evidence

| Criterion | Actual result |
| --- | --- |
| Retain valid positions and UVs | Existing tracked triangle fixture passes; in-memory test independently checks all three reordered position/UV pairs and homogeneous w values. Existing reference scene and nonuniform-texture rendering tests pass unchanged apart from Result handling. |
| Comments and supported metadata | Full/inline comments, attribute comments, CRLF, blank lines, object/group/smoothing/MTL/vn records and ignored positive trailing normals pass. |
| Unsupported faces and indices | Table-driven cases reject absent/short/polygon faces, bare vertices, absent position/UV/normal fields, extra slashes, zero/negative/out-of-range/non-numeric/overflowing indices, forward references and absent attributes. Path, line, kind and diagnostic field are asserted. |
| Malformed/nonfinite attributes | Missing/extra components, invalid numbers in every component, NaN, infinities and f32 overflow fail, including after a complete valid face. |
| Empty input and no partial success | Empty/comment/metadata/attribute-only files fail. A malformed later face or attribute returns Err at its line; no successful mesh is exposed. |
| Missing/unreadable resources | Missing path in a newly created temporary directory reports open/NotFound without a line. Injected PermissionDenied reads fail both immediately and after a complete face, with attempted line, path, operation and source preserved. Invalid UTF-8 reports a read error. No permission-bit assumptions. |
| Resource boundary | Exact 16 MiB input succeeds; one byte over returns InputTooLarge after otherwise valid geometry. |

## Checks actually run

- `cargo test --locked obj_`: **7 passed**, 15 filtered out. An unused import
  warning found in this run was removed before final verification.
- `bash scripts/verify.sh`: **passed** on final code: test-file rustfmt,
  locked all-target tests (**22 passed**), Clippy, all-target check and debug build.
  Existing three unused-variable compiler warnings and 20 Clippy warnings per
  target remain; no new warnings. This is not whole-project format/zero-warning
  verification.
- `git diff --check -- src/loader/obj.rs src/app.rs`: passed. Final source and
  documentation review kept changes within CE-004; existing App edits retained.

## Limitations and disposition

CE-004 acceptance criteria are satisfied by deterministic headless tests.
No native window or `cargo run --locked` check was performed: rendering/input
behavior is unchanged and reference/default startup selection belongs to CE-006.
This does not establish clean-checkout startup, graceful host asset-error exits,
texture validation, native readiness or G1 completion. The strict importer may
reject previously silently truncated or ignored unsupported local OBJ content;
export triangular textured geometry matching the documented subset to correct it.
New docs/tests remain unstaged and must be included in a later reviewed snapshot.
