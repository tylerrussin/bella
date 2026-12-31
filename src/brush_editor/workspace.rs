//! Viewport rendering and framebuffer workspace; geometry is cached until document edits.
use super::*;
impl BrushEditor {
    pub fn render(&mut self, frame: &mut [u8], size: (u32, u32), textures: &[Texture]) {
        self.set_workspace_size(size);
        let (width, height) = (size.0 as i32, size.1 as i32);
        let footer = height - 64;
        if self.cache_doc.as_ref() != Some(&self.doc) {
            self.face_outlines.get_mut().clear();
            self.scene = self.doc.scene(textures);
            self.polygons = self
                .doc
                .brushes
                .iter()
                .map(|b| b.polygons().unwrap_or_default())
                .collect();
            self.cached_violations = self
                .doc
                .brushes
                .iter()
                .zip(&self.polygons)
                .filter(|(b, polys)| {
                    b.class == Classification::Architectural
                        && polys
                            .iter()
                            .flat_map(|p| &p.points)
                            .any(|p| !self.doc.grid.contains(*p))
                })
                .count();
            self.cache_doc = Some(self.doc.clone());
        }
        {
            let mut c = Canvas {
                frame,
                width: size.0,
                height: size.1,
            };
            c.rect(0, 0, width, height, BACKGROUND);
        }
        if !self.help && !self.palette {
            for (v, r) in self.views() {
                let mut view_depth = vec![];
                if v == 3 {
                    let extent = Extent::new(r.2 as u32, r.3 as u32).unwrap();
                    let mut pixels = vec![0; extent.pixels() * 4];
                    let mut depth = vec![f32::INFINITY; extent.pixels()];
                    let mut target = RenderTarget::new(extent, &mut pixels, &mut depth).unwrap();
                    target.clear();
                    let proj = Projection::new(90., r.3 as f32 / r.2 as f32, 0.1, 20000.).unwrap();
                    let _ = self
                        .scene
                        .render(textures, &self.camera, &proj, &mut target);
                    for y in 0..r.3 {
                        let dst = ((r.1 + y) as usize * size.0 as usize + r.0 as usize) * 4;
                        let src = y as usize * r.2 as usize * 4;
                        frame[dst..dst + r.2 as usize * 4]
                            .copy_from_slice(&pixels[src..src + r.2 as usize * 4]);
                    }
                    view_depth = depth;
                }
                let mut c = Canvas {
                    frame,
                    width: size.0,
                    height: size.1,
                };
                if v < 3 {
                    let (a, b, _) = Self::axes(v);
                    let spacing = self
                        .doc
                        .grid
                        .display_increment(self.snap, 8. / self.zoom[v]);
                    let left = self.center[a] - r.2 as f64 / 2. / self.zoom[v];
                    let right = self.center[a] + r.2 as f64 / 2. / self.zoom[v];
                    let low = self.center[b] - r.3 as f64 / 2. / self.zoom[v];
                    let high = self.center[b] + r.3 as f64 / 2. / self.zoom[v];
                    for i in ((left - self.doc.grid.origin[a]) / spacing).floor() as i32
                        ..=((right - self.doc.grid.origin[a]) / spacing).ceil() as i32
                    {
                        let mut p = self.center;
                        p[a] = self.doc.grid.origin[a] + i as f64 * spacing;
                        let (x, _) = self.screen(p, v, r);
                        grid_visual::viewport_grid_line(
                            &mut c,
                            (x, r.1),
                            (x, r.1 + r.3 - 1),
                            r,
                            if i == 0 {
                                [65, 80, 100, 255]
                            } else {
                                [32, 40, 51, 255]
                            },
                        );
                    }
                    for i in ((low - self.doc.grid.origin[b]) / spacing).floor() as i32
                        ..=((high - self.doc.grid.origin[b]) / spacing).ceil() as i32
                    {
                        let mut p = self.center;
                        p[b] = self.doc.grid.origin[b] + i as f64 * spacing;
                        let (_, y) = self.screen(p, v, r);
                        grid_visual::viewport_grid_line(
                            &mut c,
                            (r.0, y),
                            (r.0 + r.2 - 1, y),
                            r,
                            if i == 0 {
                                [65, 80, 100, 255]
                            } else {
                                [32, 40, 51, 255]
                            },
                        );
                    }
                }
                self.draw_model_grid(&mut c, v, r);
                let face_targets = if self.face.is_some_and(|(id, _)| self.selected.contains(&id)) {
                    self.selected_face_targets()
                } else {
                    BTreeSet::new()
                };
                let selected_planes: Vec<_> = face_targets
                    .iter()
                    .filter_map(|(id, f)| {
                        self.doc
                            .brushes
                            .iter()
                            .find(|b| b.id == *id)
                            .and_then(|b| b.faces.iter().find(|p| p.id == *f))
                            .map(|f| (*id, f.n, f.d))
                    })
                    .collect();
                for (brush, polys) in self.doc.brushes.iter().zip(&self.polygons) {
                    let selected = self.selected.contains(&brush.id);
                    if v == 3 && !selected {
                        continue;
                    }
                    {
                        for poly in polys {
                            if face_targets.contains(&(brush.id, brush.faces[poly.face].id)) {
                                continue;
                            }
                            let color = if selected { ACCENT } else { MUTED };
                            for i in 0..poly.points.len() {
                                let p = poly.points[i];
                                let q = poly.points[(i + 1) % poly.points.len()];
                                // The union outline below replaces member seams on the selected plane.
                                if selected_planes.iter().any(|(id, n, d)| {
                                    *id == brush.id
                                        && (dot(*n, p) - d).abs() < 1e-7
                                        && (dot(*n, q) - d).abs() < 1e-7
                                }) {
                                    continue;
                                }
                                let points = if v < 3 {
                                    Some((self.screen(p, v, r), self.screen(q, v, r)))
                                } else {
                                    self.project(p, r).zip(self.project(q, r))
                                };
                                if let Some((a, b)) = points {
                                    line(&mut c, a, b, r, color)
                                }
                            }
                        }
                    }
                }
                if v < 3 {
                    if let Some((lo, hi)) = self.selection_bounds() {
                        let (a, b, _) = Self::axes(v);
                        for x in [lo[a], hi[a]] {
                            for y in [lo[b], hi[b]] {
                                let mut p = lo;
                                p[a] = x;
                                p[b] = y;
                                let (x, y) = self.screen(p, v, r);
                                if r.contains(x, y) {
                                    c.rect(x - 3, y - 3, 6, 6, ACCENT)
                                }
                            }
                        }
                    }
                    let (x, y) = self.screen(self.doc.spawn, v, r);
                    line(&mut c, (x - 5, y), (x + 5, y), r, [90, 220, 160, 255]);
                    line(&mut c, (x, y - 5), (x, y + 5), r, [90, 220, 160, 255]);
                }
                if v == 3 {
                    self.draw_perspective_tools(&mut c, r, &view_depth);
                    self.draw_vertices(&mut c, r);
                }
                self.draw_model(&mut c, v, r);
                self.draw_face_hover(&mut c, v, r);
                // Show the user-defined clipping line, including when a cut is invalid.
                if let Some(g) = &self.gesture {
                    if g.view == v && self.tool == Tool::Clip {
                        line(
                            &mut c,
                            self.screen(g.start, v, r),
                            self.screen(g.last, v, r),
                            r,
                            [255, 80, 110, 255],
                        );
                    }
                }
                c.border(r.0, r.1, r.2, r.3, [70, 82, 100, 255]);
                c.rect(r.0 + 4, r.1 + 4, 150, 14, PANEL);
                c.text(
                    r.0 + 8,
                    r.1 + 7,
                    [
                        "TOP X/Z",
                        "FRONT X/Y",
                        "SIDE Z/Y",
                        "PERSPECTIVE - V VERTICES",
                    ][v],
                    1,
                    INK,
                );
            }
        }
        let mut c = Canvas {
            frame,
            width: size.0,
            height: size.1,
        };
        c.rect(0, 0, width, 64, PANEL);
        for (i, label) in [
            "NEW",
            "OPEN",
            "SAVE F5",
            "SAVE AS",
            "HELP F1",
            "PALETTE F3",
            "BRUSH/FACE",
            "COMMAND F2",
        ]
        .iter()
        .enumerate()
        {
            c.text(i as i32 * width / 8 + 7, 10, label, 1, INK);
        }
        let tool_count = TOOLBAR_TOOLS.len() as i32;
        for (i, (tool, shortcut)) in TOOLBAR_TOOLS.iter().enumerate() {
            let active = if self.vertex.mode && i <= 1 {
                (i == 1) == self.vertex.splice
            } else {
                !self.vertex.mode && *tool == self.tool
            };
            if active {
                c.rect(
                    i as i32 * width / tool_count,
                    31,
                    (i as i32 + 1) * width / tool_count - i as i32 * width / tool_count - 2,
                    29,
                    [69, 58, 42, 255],
                );
            }
            c.text(
                i as i32 * width / tool_count + 6,
                41,
                &if self.vertex.mode && i <= 1 {
                    ["Vertices".to_string(), "Alt+S Splice".to_string()][i].clone()
                } else {
                    format!("{} {:?}", shortcut, tool)
                },
                1,
                if active { ACCENT } else { INK },
            );
        }
        if self.help {
            c.rect(0, 64, width, height - 128, BACKGROUND);
            for (i, text) in HELP.lines().enumerate() {
                c.text(14, 76 + i as i32 * 14, text, 1, INK);
            }
        }
        if self.palette {
            c.rect(0, 64, width, height - 128, BACKGROUND);
            let items = self.filtered(textures);
            let (columns, rows, cell_width) = self.palette_layout();
            let capacity = columns * rows;
            let pages = items.len().div_ceil(capacity).max(1);
            self.page = self.page.min(pages - 1);
            c.text(
                12,
                73,
                &format!(
                    "MATERIALS {}/{} | F2: search words | wheel pages | F3 closes",
                    self.page + 1,
                    pages
                ),
                1,
                INK,
            );
            for (i, index) in items
                .iter()
                .skip(self.page * capacity)
                .take(capacity)
                .enumerate()
            {
                let x = (i % columns) as i32 * cell_width;
                let y = 90 + (i / columns) as i32 * 84;
                c.texture(x + 5, y, 54, 54, &textures[*index]);
                if *index == self.current {
                    c.border(x + 3, y - 2, 58, 58, ACCENT);
                }
                let label = textures[*index].name.rsplit('/').next().unwrap();
                c.text(
                    x + 5,
                    y + 58,
                    &label.chars().take(25).collect::<String>(),
                    1,
                    INK,
                );
            }
        }
        self.draw_model_panel(&mut c);
        c.rect(0, footer, width, 64, PANEL);
        c.text(
            8,
            footer + 6,
            &format!(
                "{} | {:?} | {} {} | snap {} | lattice {} | {} grid issues | {} selected",
                if self.dirty() { "UNSAVED" } else { "SAVED" },
                self.tool,
                if self.vertex.mode {
                    if self.vertex.splice {
                        "SPLICE (Alt+S/V)"
                    } else {
                        "VERTEX (Alt+S splice)"
                    }
                } else if self.face_mode {
                    "FACE"
                } else {
                    "BRUSH"
                },
                if self.clip.is_some() {
                    "CLIP PREVIEW"
                } else {
                    ""
                },
                self.snap,
                self.doc.grid.spacing,
                self.cached_violations,
                self.selected.len()
            ),
            1,
            ACCENT,
        );
        if let Some(command) = &self.command {
            c.text(8, footer + 23, ">", 1, ACCENT);
            c.text(
                22,
                footer + 23,
                &command
                    .chars()
                    .rev()
                    .take(((width - 28) / 6) as usize)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>(),
                1,
                INK,
            );
            c.text(
                8,
                footer + 44,
                "ENTER: execute | ESC: cancel | F1 lists command syntax",
                1,
                MUTED,
            );
        } else {
            c.wrapped(
                8,
                footer + 22,
                &self.status,
                ((width - 16) / 6) as usize,
                INK,
            );
            c.text(
                8,
                footer + 49,
                &format!(
                    "WASD MOVE | Q/E VERTICAL | RMB LOOK | WASD+WHEEL SPEED {:.2} | SPACE VIEWS",
                    self.camera_speed
                ),
                1,
                MUTED,
            );
        }
    }
    pub(super) fn project(&self, p: V, r: Rect) -> Option<(i32, i32)> {
        let camera = self.camera.position;
        let delta = sub(p, [camera.x as f64, camera.y as f64, camera.z as f64]);
        let look = self.camera.look_direction();
        let f = [look.x as f64, look.y as f64, look.z as f64];
        let right = unit(cross([0., 1., 0.], f));
        let up = cross(f, right);
        let z = dot(delta, f);
        if z < 0.1 {
            return None;
        }
        Some((
            (r.0 as f64 + r.2 as f64 / 2. + dot(delta, right) / z * r.3 as f64 / 2.).floor() as i32,
            (r.1 as f64 + r.3 as f64 / 2. - dot(delta, up) / z * r.3 as f64 / 2.).floor() as i32,
        ))
    }
}
// Liang-Barsky bounds the line before rasterization, even for geometry far offscreen.
pub(super) fn line(c: &mut Canvas<'_>, a: (i32, i32), b: (i32, i32), r: Rect, color: [u8; 4]) {
    let (x, y) = (a.0 as f64, a.1 as f64);
    let (dx, dy) = ((b.0 as f64) - x, (b.1 as f64) - y);
    let (mut lo, mut hi) = (0f64, 1f64);
    for (p, q) in [
        (-dx, x - r.0 as f64),
        (dx, (r.0 + r.2 - 1) as f64 - x),
        (-dy, y - r.1 as f64),
        (dy, (r.1 + r.3 - 1) as f64 - y),
    ] {
        if p == 0. {
            if q < 0. {
                return;
            }
        } else {
            let t = q / p;
            if p < 0. {
                lo = lo.max(t)
            } else {
                hi = hi.min(t)
            }
            if lo > hi {
                return;
            }
        }
    }
    let a = (x + dx * lo, y + dy * lo);
    let b = (x + dx * hi, y + dy * hi);
    let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.) as usize;
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        c.rect(
            (a.0 + (b.0 - a.0) * t).round() as i32,
            (a.1 + (b.1 - a.1) * t).round() as i32,
            1,
            1,
            color,
        )
    }
}
const HELP: &str = "BELLA 3D ARCHITECTURAL EDITOR - F1 closes
WASD always moves the Perspective camera; Q/E vertical, Shift fast, RMB look.
Hold WASD + wheel to change speed; wheel alone zooms. Typing pauses movement.
Space: Perspective > Top > Front > Side > four views. F4: 3D / four. F6: panel.
Choose Face Plane or World XZ/XY/ZY; Look at Plane explicitly rotates camera.
Offset Plane: signed normal distance. A local grid may lack global lattice points.
Draw Mode: choose Rectangle or Line Segments; Done requires a completed shape.
Rectangle: two clicks; or set dimensions and Enter to complete the rectangle.
Line Segments: click corners, then click the start to close (concave allowed).
Close a shape, then click elsewhere to draw another; Done retains all outlines.
Click outline edges/corners; Shift-click adds/removes sketches for Extrude/Cut.
Confirmed extrusion consumes selected sketches; changing planes clears all.
Backspace reopens a shape or removes a point. Esc keeps completed outlines.
Draw always places points, including on old corners; select outlines after Done.
Soft U/V alignment, midpoints, and parallel equal-length/size matches highlight.
Rectangle width/height match independently; SAME SIZE marks a whole match.
Standalone rectangles also snap/highlight SQUARE when width equals height.
Alt bypasses inferences and uses normal grid snapping only.
After Done, click corners: End U/V or preceding segment Length edits them.
Extrude New: selected faces or closed sketches create solids along their normals.
Cut Opening: sketches cut selected brushes; selected faces cut their own objects.
Push/Pull offsets all selected faces by the same distance along their normals.
Chamfer Edge: pick visible selected exterior edge, enter equal face setback.
Distance: A subtracts, D adds snap; wheel zooms.
Type exact distances or drag the viewport ruler.
Invalid final drags cancel; invalid numeric values remain editable.
Architecture: fixed 1/16 global lattice. Snap defaults 0.25; [ / ] change increment.
Incompatible corners are rejected. Prop explicitly exempts actual props only.
Grid Issues selects legacy violations. Resolve all architecture before V2 save.
Shift-click selects faces on any object/plane. F toggles Face mode.
Groups combine coplanar faces; Member permits individual member faces.
Undo/Redo buttons or Ctrl+Z/Y cancel previews then step document history.
1 Select  2 Box  3 Wedge  4 Move  5 Resize  6 Rotate  7 Clip  8 Spawn
Perspective: Box drags floor/workplane; Move/Resize use object or X/Y/Z handles.
Resize corners anchor the opposite corner. Rotate rings pick X/Y/Z; drag left/right.
Perspective rotation: architecture 90 degrees, props 5.
MMB drag pans any view while drawing rectangles/polygons; release to continue.
V: corner handles, Shift-click adds; drag or use X/Y/Z gizmos.
Alt+S in vertex mode / Splice: click visible edges to insert snapped vertices.
Unselected vertices stay fixed; connected faces bend around splices.
Ctrl+click add, Ctrl+A all, X clear, Home frame, Ctrl+D duplicate, Delete remove.
F3 materials; Alt+A applies, I picks face. Source Mat / Current Mat for new boundaries.
F2 commands: box/wedge x0 y0 z0 x1 y1 z1; move dx dy dz; size x y z
scale x y z; rotate x|y|z angle; clip nx ny nz d [-|+]; spawn x y z
depth thickness base; snap increment; group name; ungroup; class architecture|prop
uv u v scaleU scaleV angle; uvreset; material exact-name; search words
new; demo; open name.bbrush; save; saveas name.bbrush. F5 save. Files: assets/levels
Tab Preview at spawn: mouse/WASD, Q/E flight, G walk/fly, Space jump, Escape Edit.";
