# CE-024 editor integration — owner approved

[FR-08 / Q8](PRD.md): the owner approved the proposed tools/strokes/validity,
preview transitions, and persistence/dirty-state rules in three structured
replies on 2026-12-30. This specification applies to a separate
future editor feature. It changes no demo controls, selects no prototype
implementation or file encoding and passes no readiness gate. It uses the
[world contract](WORLD-CONTRACT.md) and [Q4 lifecycle](DECISIONS.md).

## First authoring tools

Start in authoring with a visible free cursor. New creates an empty draft
with user-selected width and depth, each 1–64. Mark the missing spawn.
Show a scrollable top-down grid with +X right and +Z down, separate floor
and block layers, heights, material keys, spawn direction and diagnostics.
Keep the covered floor inspectable. Include a key picker, layer paint/erase,
height adjustment, spawn placement and yaw, Undo/Redo, New/Open, Save/Save As
and Preview. No live preview editing, texture authoring, stacking or slopes.

| Command | Draft effect |
| --- | --- |
| Paint | Set the selected material on the selected layer. Preserve existing height on repaint. When adding a layer, use the other layer's height if present, otherwise use the selected height. |
| Erase | Remove only the selected layer. Removing a floor leaves an existing block at its current base. |
| Raise or lower | Change the selected present layer by 0.5 m. If both exist, move terrain and block base together. A block alone moves independently. Refuse changes outside [−8,+8] with feedback. |
| Place or edit spawn | Set the one start on a chosen exposed floor at the selected subcell position, with Y from that surface and explicit yaw in radians. A later edit that invalidates this pose flags it for repair. Never move it silently. |

Show provisional strokes immediately on the draft grid. Apply each tool
once per visited cell per stroke. On release inside the grid commit the
complete change as one command. A discrete edit such as a yaw change is
one command too. A no-op adds no history. Escape, leaving the editable
grid, switching tools, resize, DPI change, interruption or close rolls
back the whole pending stroke. Ignore its later release. File, history and
preview actions require an idle editor. Prevent a canceled gesture from
triggering a second action.

Validate every committed change, undo and redo. Mark invalid cells or fields
and show a corrective reason. Invalid drafts remain editable. They cannot be
saved, published or previewed. Retain the latest 100 changes per document.
Undo/redo restores the entire command including coupled layer changes.
New edits after undo drop the redo branch. Scrolling, tool selection, canceled
strokes and preview do not affect history or dirty state.

## Screen and pointer

Fit authoring and preview into the same 800×600 internal frame. Keep tools,
status, validation messages and file prompts reachable at this size. Scroll
or page the map and long palettes. Clip drawing and hit testing to the
same panels. A physical pointer event uses the current client coordinates.
Convert logical events to physical once using current DPI. Never multiply
already physical events by DPI again.

Use the same centered nearest-sampling transform as presentation. For a
nonzero W×H surface, ideal scale is min(W/800,H/600), with centered offsets
((W−800s)/2,(H−600s)/2) for scale s. Invert the actual displayed transform,
including any rounding. Reject bars and points outside the half-open image
before flooring internal coordinates. Route UI hits first. For grid hits,
subtract the grid origin, add scroll in internal pixels and divide by the
cell pitch. Floor for cell indices and preserve the fractional part for
subcell placement. Reject out-of-map positions. Recompute after resize or
DPI change. Reject input while suspended. Preview look uses relative device
motion only.

## Ownership and visibility

- Editor commands change the draft and history. Validation describes invalid
  state without mutating the last usable world. The editor displays committed
  changes on the next redraw even when the draft is invalid.
- The host owns focus, capture, mode, time, input routing and file actions.
  The world builder validates and stages the full level, resolved resources,
  geometry and spawn before preview. Publish only after all entry checks at
  one update/frame boundary. Never fall back to previewing a stale revision.
- Preview reads one immutable published revision. The renderer receives
  batches, transforms, textures and buffers. It never interprets tool gestures,
  decides support or modifies the level.
- Walking remains conditional G3 work. Its player consumes movement intent,
  queries that same world revision and supplies the camera eye pose. Camera
  orientation does not determine contact. Future slopes would require new
  authored surfaces, mesh conversion, support heights/normals and movement
  response. They do not belong in pointer handling or the rasterizer.

## Mode transitions

Clear held actions, pending clicks and mouse deltas on every mode or focus
change. Reset timing, discard preview velocity and require release and fresh
press for held controls. Ignore synthetic presses and repeats across these
boundaries. Consume transition events once. Preserve draft, selection, scroll,
history and dirty state throughout preview.

| Event | Outcome |
| --- | --- |
| Fresh Preview click while focused and drawable | Freeze editing. Validate the current draft and build a candidate. For walking require G3 body and support validation too. Request Locked then Confined capture. Only after confirmed capture, relative-look support and a final focus, extent and candidate check, hide the pointer and publish. Start fresh from spawn, never from a previous preview pose. |
| Invalid draft, failed build or invalid body | Identify the field or cause, withhold capture and publication, remain in authoring. |
| Capture fails, relative look unavailable or entry interrupted | Discard the candidate and release any acquired grab. Show the pointer and reason, preserve prior revision and permit explicit retry. Ignore late success except to release its grab. |
| Escape during entry or preview | Cancel entry or end preview, release capture, show pointer and return to authoring. No quit or underlying tool action. |
| Focus loss, capture loss, minimize or zero extent | Cancel strokes and pending entry, end preview, release capture and request visible pointer. Ignore inactive input. Suspend rendering at zero extent or reported minimization. |
| Restore or regain focus | Reconfigure a nonzero surface as needed. Resume authoring only when drawable and focused. No automatic preview or stroke restart. |
| Nonzero resize or DPI change | Cancel any stroke, update fit and hit regions, keep existing preview if focused and still captured. |
| Close or explicit Quit | Cancel stroke or leave preview before the dirty-state check. Canceling quit returns to authoring. Escape in idle authoring does not quit. |

Use Q4 bounded display recovery. On unrecoverable host errors, including a
failed capture release, report failure, attempt pointer restoration and exit
unsuccessfully. Normal dirty prompts cannot be guaranteed on fatal exit.
The standalone demo retains its own Escape and close behavior.

## Files and unsaved edits

Use a versioned local level document. Round-trip dimensions, per-cell
presence, elevations, bases, exact material keys and the specified spawn
surface, feet and yaw. Resolve resources against the current material set.
Do not serialize derived batches, runtime handles, history or preview state.
Reject unsupported versions and malformed or invalid levels with context.
Keep the old document until the new one is ready. A successful Open resets
history and starts clean. A new unsaved draft starts dirty.

Compare committed content with the last successful save or open, even if
the history limit evicts that checkpoint. Saving keeps history. Write a
validated snapshot to a separate file in the destination directory, finish
and flush it, then atomically replace the destination. Confirm overwriting
an existing Save As target. Update path and clean checkpoint only on success.
A write or replace failure retains the old file and dirty edits. No autosave,
invalid-draft storage, automatic migration or crash-recovery guarantee.

Guard New, Open, Quit and native close when dirty. Offer Save, Discard or
Cancel. Explain why Save is unavailable for invalid content. A canceled
file picker or failed save stops the action. Discard takes effect only
when replacement or exit succeeds. If the surface is suspended, keep a
dirty close request pending until a prompt can be answered.

## Tabletop checks for review

| Sequence | Expected outcome |
| --- | --- |
| 1000×600 client, pointer X=99, 100 or 900 at Y=300 | Left bar, internal (0,300), right bar. |
| 400×300 client, physical (200,150) | Internal (400,300). No stale DPI conversion. |
| Raise a shared layer twice by revisiting in one drag, then lose focus | Provisional +0.5 once on both layers, then rollback. Late release adds no history. |
| Cover the spawn, request preview, undo | Draft flagged, no capture or publication, undo restores validity. |
| Valid entry but both capture requests fail | Free cursor, diagnostic, preserved document and runtime revision. |
| Hold movement through focus loss, restore and enter again | New spawn, no repeated motion, no stale dt. |
| Escape with mouse down in preview | Return to authoring. The pending release cannot paint. |
| Save, edit, undo, redo | Clean, dirty, clean, dirty. |
| Dirty Open, choose Discard, malformed replacement | Preserve original dirty draft and history. |
| Dirty close, choose Save, replace fails | Keep previous file, remain in authoring with dirty draft and error. |
