# CE-003 reference-asset delivery evidence

Date: 2026-12-30. Status: **complete — task acceptance checks passed**.
FR-01 / M1 / G1. No readiness gate passes. Default startup is unchanged.

Prerequisite: CE-002 complete; [DECISIONS.md Q2](../DECISIONS.md) records the
project owner's approval of original distributable OBJ/PNG assets, separate from
local art. This delivery follows that choice; it does not revise Q1–Q4.
See the [task](../TASKS/CE-003-reference-assets.md) and
[asset contract/provenance](../../../../assets/reference/README.md).

## Reviewed source and content

Base HEAD: `c501b5e5467422af18c992bf141cf5d299c0b85f`. The tree was already
substantially dirty (modified Cargo files, active modules, README, ignore rules,
MTL; untracked docs, tests, scripts, experiments and artwork). HEAD alone does
not reproduce this result. No commit, staging, reset or dependency change was
performed. CE-003 adds `assets/reference/`, the optional export script and three
tests; it appends one exact OBJ ignore exception and updates the task, plan,
README and observed architecture. Existing engine code and local art are untouched.

Tested file identities (SHA-256):

| File | Hash |
| --- | --- |
| `assets/reference/scene.obj` | `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1` |
| `assets/reference/orientation.png` | `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37` |
| `scripts/setup-reference-assets.sh` | `d19beb4cf2dc0c7398dba60f021148b48917ef99d63744a72aa99a7c1583919a` |
| `src/tests.rs` | `82c3951227e17e222b1c5a87d899ed006f4c26001b025f6bf2b59cd511364d71` |

The OBJ is 809 bytes, with 32 positions, 4 UVs and 16 nondegenerate triangles.
The PNG is 135 bytes, 32×32 RGBA8, opaque, 4,096 bytes decoded. Original authored
geometry/pixel data uses no local or third-party art. MIT distribution notice,
authorship, exact pose, bounds, expected image and setup are in the asset bundle.
This very small resource envelope fits the current loader/image capabilities
and proposed triangular textured subset; general importer limits still belong
to CE-004/005. It is not a representative performance workload by itself.

## Acceptance results

| Required criterion | Actual evidence / result |
| --- | --- |
| Obtain reference OBJ/nonuniform PNG with recorded identities | Included directly in the source bundle, with SHA256SUMS; source and exported hashes verified by the setup tests. Both paths are unignored (`git check-ignore` reports neither). No external access required. |
| Clean source snapshot needs no undisclosed art | Test constructs an isolated snapshot containing only the five listed bundle files and setup script; runs from another working directory. Exports to absent, empty and unrelated-file destinations succeed with byte-identical content. |
| Preserve existing artwork | Each of the five conflicting bundle names causes failure before any copy; existing bytes and directory entry count remain unchanged. Repeated export refuses replacement. An unrelated OBJ survives successful export; a dangling symlink is preserved and its target is not created. |
| Fit import subset/resource envelope | Test inspects record arity, finite values, positive in-range prior indices and exact face counts, then loads through the existing OBJ loader. Checks nondegeneracy, coordinate/UV bounds, PNG decode, dimensions, decoded length, alpha and asymmetric texel samples. |
| Document pose and expected appearance | Existing render_mesh at identity placement and the documented 800×600 pose produces the four expected wall quadrant colors and black background. Selected depth values independently match the foreground block at Z=6 and rear wall at Z=14. PNG was also visually inspected. |
| Failed setup cannot silently report success | Corrupt source identity fails before creating the destination. Conflict failures return unsuccessful status with refusal diagnostics. Exclusive writes protect concurrent filename conflicts; arbitrary I/O failures can leave a reported partial export, as documented. |

## Commands and results actually run

- `cargo test --locked reference_`: 3 passed, 13 filtered out. A first compile
  exposed an incorrect test module path; corrected to the existing nested
  render_mesh path before the passing run. No engine API was changed.
- `bash scripts/verify.sh`: passed; test-file rustfmt, all-target tests
  (**16 passed**), Clippy, all-target check and debug build completed.
  Existing three compiler unused-variable warnings remain; Clippy reports
  20 warnings per target (duplicates across targets), matching the documented
  baseline. No new warnings were reported. This is not whole-project formatting
  or a warning-free check.
- `bash -n scripts/setup-reference-assets.sh`: passed.
- Asset identity/size checks and ignore-rule checks passed. Local documentation
  links for the changed pages were checked after writing this evidence.
- Whole-tree `git diff --check` reports existing trailing whitespace in
  `src/loader/obj.rs:46` and `src/renderer/rasterizer.rs:28`, both modified before
  CE-003 and untouched here. The focused tracked-file whitespace check passes;
  new test formatting passes the required script. No broad cleanup was made.

## Limits and disposition

All CE-003 criteria are satisfied by the delivered bundle, isolated export and
headless checks. New files are present and eligible for tracking but intentionally
not staged or committed; a subsequent reviewed source snapshot must include them.
This is implementation evidence under the existing owner-authorized Q2 route,
not a new owner gate approval. Native `cargo run --locked` was not performed:
startup still selects local art, and switching it is explicitly CE-006 after
CE-004/005. No native reference launch, lifecycle, release timing, general hostile
import validation, or G1 readiness is claimed. Those tasks and gates remain open.
