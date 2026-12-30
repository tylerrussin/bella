# CE-023 editor-facing world contract

On 2026-12-30 the project owner first requested “Require variable floor
elevations or stacking before choosing representation”. In the structured
follow-up the owner selected “A: independently raised floors, one floor per
cell” (Q6) and “Approve these material, spawn and replacement rules” (Q7).
On the same date the owner selected “Approve the proposed block-base rules”
for the Q6 clarification on height increments, bounds and shared cells.
These choices supersede the uniform-height draft. See [FR-07](PRD.md) and
[the decision record](DECISIONS.md). This specifies future behavior. No
runtime implementation, file format, walking policy or gate is approved here.

## Q6 extent and surfaces

Use rectangular levels with integer width and depth each from 1 to 64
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

Each cell contains at most one floor and one solid block. A present floor
has its own horizontal elevation h in metres, one of the 33 multiples of 0.5
from −8 through +8. Its terrain fills the full footprint from Y=−9 through h.
An absent floor contributes no terrain at any height. There is no global
catch plane at −9. At the map boundary only actual terrain and block faces
exist. Outside the map and in a cell with neither layer there is no solid,
support or geometry.

A block fills its entire footprint from explicit base b through b+2.5 metres.
Base b uses the same 33 heights as h. A block without a floor may use any
allowed base and creates no terrain below it. With a floor, require b=h.
Reject a buried block or a gap above its own floor. The block covers the floor
until removed. Keep the covered floor and its material in the level. The
highest allowed block top is Y=10.5. There are no stacked floors, separately
authored ceilings or slopes.

### Derived surfaces and representation

Treat the solids as closed volumes. Only their exposed boundaries supply
faces. Exposed upward faces provide support from above, including block tops.
Do not infer step or landing behavior from surface height. Where a block
rests on its own floor omit both faces at the shared interface. On each
vertical side subtract the adjacent cell's occupied height intervals from
the source interval. Emit each positive-height remainder with outward normal
and its source layer's material. This yields a vertical riser on the higher
side of unequal terrain and full exposed sides at holes. Exposed bottoms
face down. No internal seam supplies support.

For the CE-028 fixture use world coordinates with identity placement. Map
each exposed rectangular face once over the full texture. On upward faces
U grows along +X and V toward −Z. On vertical faces V points down and U
right when viewed upright from outside. On bottoms use +X and +Z for U and V.

A rectangular grid with optional floor height and optional block base per
cell can express these semantics. A single global floor elevation or an
occupancy flag alone would lose riser and support information. Both render
conversion and later contact queries need the same height intervals. No
stacked-deck storage is needed. [Architecture §5](ARCHITECTURE.md) and
CE-025–027 cover representation review and implementation.

## Q7 references, starting pose and replacement

Each present layer requires one exact, nonempty, case-sensitive logical key
in the candidate material set. No key belongs on an absent layer. Reject
duplicate definitions, unresolved keys and invalid textures even for covered
layers. Resolve each key to one validated texture for the revision. Multiple
keys may share a texture. Array order and file paths do not define identity.
Reordering the material set preserves existing cell meanings.

Require exactly one spawn with finite feet (X,Y,Z) and finite yaw in radians.
The specified surface must be the exposed terrain floor of the cell owning
(X,Z). Require Y exactly equal to its h. Reject an absent, covered, mismatched
or out-of-bounds floor. Never snap a start to a nearby height or block top.
Yaw zero faces +Z and positive yaw turns toward −X. Start with pitch and roll
zero. G2 checks the point and surface. G3 additionally validates body clearance,
support footprint and eye offset before walking. No body size, step capability,
eye height, movement or recovery rule is selected.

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
z=1    B S F R B
z=2    B F . F B
z=3    B F F F .
```

B is block only at b=0 with key `reference/wall`. F and S are floors at h=0.
R is a raised floor at h=+0.5. All terrain uses `reference/floor`. Bind both
distinct keys to the validated [reference texture](../../../assets/reference/README.md)
for this example. Check key assignments independently of appearance. S adds
feet (1.5,0,1.5) on its floor and yaw zero. Dots are empty. The 10 blocks,
8 floors and 2 gaps span X 0–5, Y −9–2.5 and Z 0–4. CE-028 must later
verify actual rendering.

## Tabletop review

| Case | Expected result |
| --- | --- |
| Width 0 or depth 65 | Reject dimensions. A 1×1 floor with centered spawn is valid. |
| Floor h = −8, +8, +0.25, +8.5 | First two valid, with terrain thickness 1 and 17 m respectively. Reject the latter two. |
| (2,1) against R at (3,1) | The shared X=3 plane exposes R's −X riser from Y=0 to 0.5. Below 0 the overlapping terrain has no internal face. |
| R against B at (4,1) | At X=4 expose terrain below 0, suppress overlap from 0 to 0.5, expose block above 0.5 through 2.5. |
| (X,Z) from (1.99,2.5) to (2,2.5) | Cross from floor into the interior hole. No support even at −9. At (3,2.5) support resumes. |
| (3.5,3.5) → (4,3.5) → (5,3.5) | Floor, open edge, outside. Neither latter point has support or an invisible wall. |
| (−0.01,1.5), (0,1.5), (1.5,4) | Outside, block cell, outside. |
| Move block-only (0,1) to b=−1 | Solid from −1 to +1.5. Removing it leaves empty space. |
| Add a block to R | Require b=0.5. Reject b=0 or 1. Top is Y=3. R cannot host a spawn until the block is removed. |
| Block only at b=8, 8.5 or 0.25 | First valid with top 10.5. Reject out-of-range and off-grid bases. |
| Reorder keys, then remove or rename wall to `reference/Wall` | Reorder preserves meaning. Either later change rejects publication with unresolved wall key. |
| Missing or duplicate start, NaN yaw, hole, block top or outside | Reject each candidate. No reset of the live view on failure. |
| Move start to R at (3.5,0.5,1.5) | Valid on the raised floor. The same X,Z with Y=0 or a reference to S fails. |
| Feet (1.01,0,1.5) | Valid G2 floor point. A later body extending more than 0.01 m toward −X overlaps the adjacent wall. |
| Candidate batch build fails after validation | Keep old level, draw data, resources, view and revision. A subsequent successful replacement publishes only the new coherent set and clears old input. |
