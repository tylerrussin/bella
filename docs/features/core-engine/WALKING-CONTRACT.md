# CE-031 walking preview — approved conditional G3 contract

The project owner approved [Q9/Q10 and conditional G3 scope](PRD.md)
on 2026-12-30 in three structured replies.

- “Approve this conditional G3 scope and movement proposal”
- “Approve proposed timing, contacts and gravity”
- “Approve proposed fall recovery and mode behavior”

The requirements below make those decisions testable with the [world](WORLD-CONTRACT.md)
and [editor](EDITOR-INTEGRATION.md) contracts. No gameplay or gate is delivered.
[The plan](PLAN.md) requires G2 acceptance before CE-032 onward. Keep the
standalone demo controller unchanged.

## Q9 body and movement

Use metres and seconds. Feet are the bottom center of an upright axis-aligned
box spanning ±0.30 in X and Z and 1.80 above the feet. Derive the camera eye
1.60 above the feet. This leaves 0.20 m clearance over the eye and allows
the body to fit through a 1 m gap. Looking around never rotates the box.

Entry requires the Q7 finite pose on its specified exposed terrain floor.
Additionally require the entire footprint supported by the union of exposed
terrain floors at that height, no solid intersecting the body's interior,
and the eye strictly inside the body and clear of solids. A touch without
penetration is allowed. Block tops can support movement but cannot be starts.
Fail entry before capture with a diagnostic for missing support or obstruction.
Initialize grounded at rest with the authored yaw and zero pitch and roll.

Use relative look with yaw zero toward +Z and positive yaw toward −X. Use
yaw alone for horizontal forward and right. W/S and D/A give opposing signed
components. Cancel opposites, normalize nonzero intent and immediately set
horizontal velocity to 4 m/s times that direction each tick, including in
air. Release stops horizontal intent immediately. No acceleration ramp,
inertia, sprint, jump, climb, automatic step or slope traversal. Even a 0.5 m
rise blocks ascent from below. A drop uses gravity. This permits one-way
routes and can leave raised areas inaccessible. Ramped acceleration, limited
air steering or a step-up rule would change the scenarios below.

## Clock and movement limits

Only an active captured preview accrues monotonic elapsed time. Use fixed
1/120 s ticks. For integer nanosecond inputs add elapsed nanoseconds × 120
to a wide integer accumulator and divide by 1,000,000,000. Run at most eight
whole ticks, discard excess whole ticks and retain only the fractional
remainder. Never replace dropped time with a longer move. Record dropped
ticks. Stalls slow simulated time. Consume queued relative look once per
update before deriving tick intent, never once per catch-up tick. Clear time
and input on entry, recovery, interruption, replacement or return.

For each tick sweep horizontally at current feet height, then resolve support
and vertical motion at the resulting horizontal position. With positive Y up,
unsupported vertical velocity becomes max(−24, previous velocity − 20/120)
in m/s. Sweep by that updated velocity divided by 120. No upward impulse.

| Limit | Single tick | Eight separate ticks |
| --- | ---: | ---: |
| Horizontal path | 1/30 m | 4/15 m |
| Downward travel | 0.20 m | 1.60 m |
| Combined endpoint distance, at most | √37/30 m | 8√37/30 m |

These bounds exclude intentional pose resets. They apply before collision
shortens motion. The contract covers the two sequential segments, not an
unswept diagonal in three dimensions. A variable step would give less
repeatable edge timing. Fixed ticks alone cannot prevent tunneling.

## Contacts and failure

Read solid bounds and exposed faces from the same immutable revision as the
renderer. Include terrain from −9 to local floor h and blocks from b to b+2.5,
even without terrain. Ignore shared internal faces. No map clamp or bottom
plane. Exposed undersides bound solids but never support feet. A body below
a block can move under it when its head is at or below the base. The block
side obstructs a higher head if the body also extends below the top. There is
no upward sweep in this scope. Test the entire swept body bounds including endpoints against every
intersected cell, even when the center is outside the map.

1. For horizontal motion consider solids with positive vertical overlap.
   Expand their XZ bounds by the body half-width. Sweep the center along the
   remaining segment against these bounds. Use the earliest entry into a
   solid interior. Allow tangential and separating movement at a touch.
   Do not snag on an internal seam.
2. Advance to contact and remove inward normal components of both velocity
   and remaining displacement. Preserve the tangent without renormalizing.
   At simultaneous entries apply all blocking axes together, stopping at a
   closed corner. Recompute candidates for the remainder. Touching an
   isolated corner without entering is free.
3. Use 0.0001 m as a numerical position tolerance and group competing hits
   within that travel distance of the earliest. Resolve ties conservatively
   at the earliest distance. Snap computed contacts to their actual planes.
   Do not expand support into holes or grant permission to cross thin faces.
   After four horizontal contacts with unresolved movement, discard the
   remainder, zero horizontal velocity at the last safe pose, report the
   limit and still process gravity. Nonfinite state, penetration beyond
   tolerance or no safe pose ends preview with diagnostics.
4. At the new XZ, any positive-area footprint overlap with an exposed top
   at feet height supports standing. A line or point alone does not. Keep
   exact support height and zero vertical speed. Without support apply
   gravity that tick. Land on the highest exposed top crossed on the
   downward segment, endpoints included, with positive footprint overlap.
   Set feet exactly to the surface, grounded and vertical velocity zero.
   Ignore faces above the starting feet. No upward snap onto a higher ledge.

Thus every accepted segment must avoid entering solid interiors, and a
downward crossing cannot skip the first supporting surface. Even a small
overhang can hold the player until the footprint fully clears a ledge.
A center-only rule would drop earlier. Swept boxes suit the axis-aligned
geometry in [architecture §6](ARCHITECTURE.md). Slopes would require new
surface and mesh definitions, support normals and movement response.

## Q10 recovery and host

After vertical resolution, feet Y ≤−12 m triggers one recovery attempt.
This is below the lowest terrain (−9), the lowest legal floor (−8) and all
block tops (at most 10.5). A timeout could interrupt a valid long drop.
Revalidate the current published spawn against all entry checks. A valid
destination resets feet, yaw, pitch, roll, velocity, contact state and
grounded status to the fresh start. Clear keys, deltas, pending clicks and
clock, cancel remaining ticks and require release then fresh presses for held
controls. Stay captured. Each later fall gets one new attempt. A missing,
stale or invalid destination ends preview with a reason and free pointer.
Never retry automatically or substitute a checkpoint.

Q8 exit and interruption events take precedence over recovery. Escape, focus
or grab loss, minimize or zero extent end preview and release capture without
changing the draft. Restore requires a fresh Preview click. End the old
session before changing revisions and discard its contact state. If CE-038
uses a reference harness, return to its inactive host and label the missing
editor integration. Keep Q4 fatal release handling.

## Tabletop acceptance cases

Use the CE-023 fixture unless a synthetic variant is specified. These are
predictions for future tests.

| Situation | Expected outcome |
| --- | --- |
| Start at S, then try feet (1.01,0,1.5) | S fits. The second start overlaps the adjacent wall despite passing G2. |
| Feet (1.5,0,2.5) move to (1.9,0,2.5) | End partly over the hole. Valid support while walking, insufficient coverage for a new spawn. |
| Synthetic block-only b=2 beside floor h=0 | Head Y=1.8 clears the underside. At h=0.5 the head reaches 2.3 and the side blocks entry. |
| Walk toward the raised cell at Z=1.5 from X=2.69 | Stop at X=2.70. Oblique input keeps its Z tangent. Repeated inward intent cannot cross. |
| Move diagonally from (1.31,1.31) toward both low X and low Z walls | Both contacts occur at (1.30,1.30). No motion through the corner. |
| Cross a flat seam beside a straight wall | No snag or vertical drift. |
| Approach the hole along +X at Z=2.5 | At X=2.29 support remains. At 2.30 the trailing edge only touches the floor. Fall until landing or recovery. |
| Walk from (3.5,3.5) toward +X or +Z | Lose support at center X=4.30 or Z=4.30 respectively. The opening and outer edge have no invisible wall. |
| Fall from Y=0.61 at terminal speed above R | Segment reaches 0.41, so land at 0.5. For a synthetic sweep above a block with b=8, 10.61 lands at 10.5. |
| One second stall from zero remainder | Run eight ticks and drop 112. No single 4 m sweep. Zero elapsed adds no tick. |
| Fall from −11.8 by 0.2, then repeat after fresh input | Recover at equality each time. No residual gravity, held movement or catch-up. |
| Invalidated start or focus loss during fall | Return once to inactive authoring. No recapture loop. |
