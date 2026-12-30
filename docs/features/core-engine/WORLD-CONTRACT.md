# CE-023 world contract — DRAFT pending owner review

[FR-07 and Q6/Q7](PRD.md) remain open. The owner requested variable floor
elevations or stacking on 2026-12-30; the single-height foundation below is
not accepted. Follow-up geometry and material/spawn decisions are pending.
These historical draft semantics are retained for
review before CE-024–029. No file format, implementation or gate is approved.

## Q6 extent and surfaces

Propose rectangular levels with integer width and depth each from 1 to 64
inclusive. This bounds a full rebuild to 4096 cells and allows a 64 m room
span. Use one world unit per metre, origin (0,0,0), +Y up, columns along +X
and rows along +Z. Each cell is 1 m square. Validate exact declared coverage,
reject missing, extra or duplicate cells and unsupported geometry. Empty space
must be explicit.

For finite horizontal coordinates (X,Z), lookup uses (floor(X),floor(Z)).
Cell (i,j) owns [i,i+1) × [j,j+1). Check bounds before integer conversion.
Negative coordinates and coordinates at or past the far limit are outside.
Reject nonfinite queries. Geometric faces reach both endpoints, including
shared edges. Half-open lookup selects cell identity only. G3 separately
defines touching, overlap tolerance and body footprint.

| Floor | Block | Render and later query meaning |
| --- | --- | --- |
| Absent | Absent | Empty throughout, no geometry, support or solid. Same outside the map. |
| Present | Absent | Upward floor at Y=0, support from above, no solid below. |
| Absent | Present | Solid full footprint from Y=0 through 2.5 inclusive. Exposed sides, bottom and top bound the volume. Top supports from above. No implicit floor. |
| Present | Present | Same solid and top. Retain the floor material and suppress the covered floor until the block is removed. |

Only exposed block faces are drawn, with outward normals. Omit internal
block-to-block faces. Use the block material on all exposed faces. Each visible
unit floor or block face maps its full texture once. On upward faces U grows
along +X and V toward −Z. On vertical faces V points down and U right when
viewed upright from outside. On bottoms use +X and +Z for U and V. World
space geometry uses identity placement. No boundary barrier, ceiling layer,
stacking, slopes or variable elevations are proposed.

A single grid as discussed in [architecture §5](ARCHITECTURE.md) could express
these rules. Different limits or a floor requirement under every block change
validation and the fixture. If variable heights are necessary, first specify
support elevations and exposed height transitions. Ceilings or stacking require
review of multiple vertical intervals per column before choosing storage.

## Q7 references, starting pose and replacement

Each present layer requires one exact, nonempty, case-sensitive logical key
in the candidate material set. No key belongs on an absent layer. Reject
duplicate definitions, unresolved keys and invalid textures even for covered
layers. Resolve each key to one validated texture for the revision. Multiple
keys may share a texture. Array order and file paths do not define identity.
This avoids reassignment on pack reorder. A fallback would require an explicit
owner-selected asset and visibility policy.

Require exactly one spawn with finite feet (X,0,Z) on an in-bounds floor cell
without a block and finite yaw in radians. Yaw zero faces +Z and positive yaw
turns toward −X. Start level with pitch and roll zero. Arbitrary subcell
positions allow precise placement. A center-only rule would simplify authoring.
Block tops cannot be spawn cells. G2 checks only the point and cell. G3 must
also validate body clearance, support footprint and camera eye offset before
walking. No body size, eye height, movement or recovery rule is selected.

An editor may keep a visibly invalid draft apart from the usable revision.
Report offending coordinates, layer/key or pose and corrective reason. Reject
invalid creation, loading, publication and preview without silent substitution
or relocation. If no prior revision exists, leave preview unavailable.

Validate and build the entire candidate first. On any failure keep the prior
world, resources, draw batches, view and revision intact. On success publish
the level, resolved materials, derived batches and spawn together at one
update/frame boundary with a fresh revision. Reset view to the start pose,
clear held and queued input, reset timing and invalidate transient mode state.
Future player and contact data must use that revision before use. Rendering
and contact queries share the same validated coordinates and occupancy.

## Tabletop fixture

Use width 5 and depth 4, increasing X to the right, Z downward.

```text
       0 1 2 3 4
z=0    B B B B B
z=1    B S F F B
z=2    B F . F B
z=3    B F F F .
```

B is block only with key `reference/wall`. F and S use only floor key
`reference/floor`. Bind both distinct keys to the validated
[reference texture](../../../assets/reference/README.md) for this example.
Check key assignments independently of appearance. S adds feet (1.5,0,1.5)
and yaw zero. Dots are empty. The 10 blocks, 8 floors and 2 gaps span X 0–5,
Y 0–2.5 and Z 0–4. CE-028 must later verify actual rendering.

| Case | Expected under the proposal |
| --- | --- |
| Width 0 or depth 65 | Reject dimensions. A 1×1 floor with centered spawn is valid. |
| (X,Z) from (1.99,2.5) to (2,2.5) | Cross from floor into the interior hole. At (3,2.5) support resumes. |
| (3.5,3.5) → (4,3.5) → (5,3.5) | Floor, open edge, outside. Neither latter point has support or an invisible wall. |
| (−0.01,1.5), (0,1.5), (1.5,4) | Outside, solid cell, outside. |
| Add floor under (0,1), then remove block | Solid first, then floor at Y=0. Removing the original block alone leaves empty space. |
| Reorder valid keys, then remove or rename wall to `reference/Wall` | Reorder preserves meaning. Either later change rejects publication with unresolved wall key. |
| Missing or duplicate start, NaN yaw, feet Y=1, hole, block or outside | Reject each candidate. No reset of the live view on failure. |
| Feet (1.01,0,1.5) | Valid G2 floor point. A later body extending more than 0.01 m toward −X overlaps the adjacent wall. |
