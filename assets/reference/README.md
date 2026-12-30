# Bella reference assets — CE-003

These original reference files are supplied with the source snapshot in
`assets/reference/`. No download, private scene, texture pack or generation tool
is needed. The project owner approved this distribution route in
`docs/features/core-engine/DECISIONS.md`, Q2 (2026-12-30).

Created for Bella on 2026-12-30 by the Codex assistant at the project owner's
request: manually specified planar geometry and diagnostic RGBA pixel data.
No existing local artwork, third-party model, image, font or other external
content was used. The scene, texture and accompanying documentation are
distributed under Bella's MIT license; the full notice is included in `LICENSE`.
They may be accessed, copied, modified and redistributed under that license.
This permission does not cover the unrelated local maps or texture packs.

From the repository root, check identities with:

```bash
(cd assets/reference && sha256sum --check SHA256SUMS)
cargo test --locked reference_
```

To export the bundle to another directory (Bash and GNU coreutils on the selected
Ubuntu target; no extra package or network access):

```bash
bash scripts/setup-reference-assets.sh /tmp/bella-reference
```

The destination can be absent, empty, or contain unrelated names. Any existing
bundle filename, including a symlink, causes refusal before copying. Unrelated
files are preserved. Choose a fresh destination to repeat. The script verifies
the source and copied asset hashes and uses exclusive writes. An I/O failure or
concurrent conflicting creation can leave a partial export; it is reported as
failure and never replaces the conflicting file. No runtime asset is installed
into `assets/maps/`.

## Identity and resource envelope

| File | SHA-256 | Contents |
| --- | --- | --- |
| `scene.obj` | `50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1` | 32 positions, 4 UVs, 16 triangles; floor, rear wall, closed foreground block |
| `orientation.png` | `d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37` | 32×32, 8-bit RGBA, opaque; 4,096 decoded bytes |

OBJ contains only comments, object names, finite `v x y z`, finite `vt u v`,
and exactly triangular `f v/vt v/vt v/vt` records. Indices are positive,
one-based and refer to previously defined positions/UVs. No normals, polygons,
negative indices, MTL lookup or missing UVs are required. All UVs lie in [0,1].
Bounds are X [-6,6], Y [0,5], Z [3,14]. The file is below 4 KiB and the PNG
below 1 KiB; neither requires unbounded allocations. These are reference-content
limits, not new loader-wide limits: CE-004/005 own general import validation.

## Pose and expected appearance

Use identity mesh placement, camera eye `(0,1.7,0)`, yaw=0 and pitch=0 (look +Z),
800×600 internal extent, vertical FOV 90°, near 0.1, far 1000. The reference
headless regression calls the existing `render_mesh` entry point directly.
The demo wrapper's implicit +16 Z must not be applied to this pose.

A floor extends from Z=3 to 14. A rear wall spans X=-6 to 6 at Z=14 and rises
to Y=5. A centered foreground block spans X=-1 to 1, Y=0 to 1.2, Z=6 to 8.
The wall appears as a wide rectangle above the floor; the block covers its lower
middle and part of the floor, with its top visible from the eye height. Black
background surrounds the finite scene. Surfaces are full-bright and point sampled.

Texture row zero is v=0. Its quadrants are red (upper left), green (upper right),
blue (lower left), yellow (lower right). A white L in the red quadrant distinguishes
mirroring and rotation. On the wall and block front these orientations appear
upright, with u increasing right and v increasing down. Each planar quad maps
the full texture once; floor/block-top mapping runs from v=1 at the near edge to
v=0 at the far edge. Block side/back/bottom orientations follow the OBJ's winding.
At the stated pose, wall samples (300,230)/(500,230)/(300,320)/(500,320)
are red/green/blue/yellow. Pixel (400,340) hits the block front at Z=6;
(400,280) hits the wall at Z=14. These are tested expectations, not a claim
of native window acceptance or performance.

Default `cargo run --locked` from the repository root now validates and loads
this bundle at the pose above. App uses identity placement through `render_mesh`;
the legacy demo wrapper is not called. Asset failure exits before window creation.
