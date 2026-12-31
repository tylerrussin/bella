//! Transient sketches and modeling previews share one immutable document transaction.
use super::*;
use workplane::Workplane;
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum SketchKind {
    Rectangle,
    Polygon,
}
#[derive(Clone)]
pub(super) struct Sketch {
    pub plane: Workplane,
    pub kind: SketchKind,
    pub points: Vec<V>,
    pub closed: bool,
    pub hover: Option<V>,
    pub selected: Option<usize>,
}
#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    Extrude,
    Cut,
    PushPull,
    Chamfer(u64, u64, u64),
}
impl Kind {
    fn label(self) -> &'static str {
        match self {
            Self::Extrude => "Extrude New Solid",
            Self::Cut => "Cut",
            Self::PushPull => "Push/Pull Face",
            Self::Chamfer(..) => "Chamfer Edge",
        }
    }
}
pub(super) struct Profile {
    pub sketch: Sketch,
    pub outline: Option<usize>,
    pub owner: Option<u64>,
}
pub(super) struct Operation {
    pub before: Document,
    pub kind: Kind,
    pub error: Option<String>,
    pub selection: BTreeSet<u64>,
    pub targets: BTreeSet<u64>,
    pub profiles: Vec<Profile>,
    pub faces: BTreeSet<(u64, u64)>,
}
#[derive(Default)]
pub(super) struct Modeling {
    pub plane: Option<Workplane>,
    pub draw_mode: bool,
    pub inference: Option<drawing_snap::Inference>,
    pub snap_mesh: Option<Vec<drawing_snap::Reference>>,
    pub snap_sizes: Option<drawing_size::SizeReferences>,
    pub sketch: Option<Sketch>,
    // Plane-local session outlines survive transient edits and solid operations.
    pub profiles: Vec<Sketch>,
    pub profile_index: Option<usize>,
    pub selected_profiles: BTreeSet<usize>,
    pub operation: Option<Operation>,
    pub fields: Vec<String>,
    pub field: Option<usize>,
    pub error: Option<String>,
    pub edge: Option<(u64, u64, u64)>,
    pub edge_pick: bool,
    pub prop: bool,
    pub source_material: bool,
    pub offset: bool,
    pub select_all: bool,
    pub distance_drag: Option<(i32, f64)>,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum PanelAction {
    Preview,
    Draw,
    Undo,
    Redo,
    Layout,
    Member,
    FacePlane,
    XZ,
    XY,
    ZY,
    Look,
    Offset,
    Rectangle,
    Polygon,
    Extrude,
    Cut,
    PushPull,
    Chamfer,
    Group,
    Ungroup,
    Classify,
    Diagnose,
    SourceMaterial,
    CurrentMaterial,
    Apply,
    Cancel,
}
impl BrushEditor {
    pub(super) fn panel_buttons(&self) -> Vec<(Rect, PanelAction, &'static str, bool)> {
        use PanelAction::*;
        let x = self.workspace_size.0 as i32 - 246;
        let items = [
            (Undo, "UNDO CTRL Z", self.can_undo()),
            (Redo, "REDO CTRL Y", self.can_redo()),
            (Layout, "1 / 4 VIEWS", true),
            (
                Member,
                if self.member_mode {
                    "MEMBER [ON]"
                } else {
                    "GROUP SELECT"
                },
                true,
            ),
            (FacePlane, "FACE PLANE", self.face.is_some()),
            (XZ, "WORLD XZ", true),
            (XY, "WORLD XY", true),
            (ZY, "WORLD ZY", true),
            (Look, "LOOK AT PLANE", self.model.plane.is_some()),
            (Offset, "OFFSET PLANE", self.model.plane.is_some()),
            (Rectangle, "RECTANGLE", self.model.plane.is_some()),
            (Polygon, "LINE SEGMENTS", self.model.plane.is_some()),
            (
                Extrude,
                "EXTRUDE NEW",
                !self.model.draw_mode
                    && (self.model.sketch.as_ref().is_some_and(|s| s.closed)
                        || (self.model.sketch.is_none()
                            && !self.selected_face_targets().is_empty())),
            ),
            (
                Cut,
                "CUT OPENING",
                !self.model.draw_mode
                    && (self.model.sketch.as_ref().is_some_and(|s| s.closed)
                        || (self.model.sketch.is_none()
                            && !self.selected_face_targets().is_empty()))
                    && !self.selected.is_empty(),
            ),
            (
                PushPull,
                "PUSH/PULL",
                !self.model.draw_mode && self.face.is_some(),
            ),
            (
                Chamfer,
                "CHAMFER EDGE",
                !self.model.draw_mode && !self.selected.is_empty(),
            ),
            (
                Group,
                "GROUP",
                !self.model.draw_mode && !self.selected.is_empty(),
            ),
            (
                Ungroup,
                "UNGROUP",
                !self.model.draw_mode && !self.selected.is_empty(),
            ),
            (
                Classify,
                if self.model.sketch.is_none() && !self.selected.is_empty() {
                    if self
                        .doc
                        .brushes
                        .iter()
                        .filter(|b| self.selected.contains(&b.id))
                        .all(|b| b.class == Classification::Prop)
                    {
                        "PROP > ARCH"
                    } else {
                        "ARCH/MIX > PROP"
                    }
                } else if self.model.prop {
                    "NEW: PROP"
                } else {
                    "NEW: ARCH"
                },
                self.model.operation.is_none(),
            ),
            (Diagnose, "GRID ISSUES", true),
            (SourceMaterial, "SOURCE MAT", self.face.is_some()),
            (CurrentMaterial, "CURRENT MAT", true),
        ];
        let mut result: Vec<_> = items
            .into_iter()
            .enumerate()
            .map(|(i, (a, label, on))| {
                (
                    Rect(x + (i % 2) as i32 * 121, 95 + (i / 2) as i32 * 25, 117, 22),
                    a,
                    label,
                    on,
                )
            })
            .collect();
        result.insert(0, (Rect(x, 70, 117, 22), Preview, "PREVIEW TAB", true));
        result.insert(
            1,
            (
                Rect(x + 121, 70, 117, 22),
                Draw,
                if self.model.draw_mode {
                    "DRAW MODE [ON]"
                } else {
                    "DRAW MODE"
                },
                self.model.operation.is_none(),
            ),
        );
        result.push((
            Rect(x, 508, 117, 23),
            Apply,
            if self.model.draw_mode {
                "DONE / ENTER"
            } else {
                "APPLY / ENTER"
            },
            self.model
                .operation
                .as_ref()
                .is_some_and(|op| op.error.is_none())
                || (self.model.operation.is_none()
                    && self.model.sketch.as_ref().is_some_and(|s| {
                        s.closed
                            || (self.model.draw_mode
                                && s.points.is_empty()
                                && !self.model.profiles.is_empty())
                    })
                    && self.model.error.is_none())
                || self.model.offset,
        ));
        result.push((
            Rect(x + 121, 508, 117, 23),
            Cancel,
            "CANCEL / ESC",
            self.model.operation.is_some()
                || self.model.sketch.is_some()
                || self.model.offset
                || self.model.edge_pick,
        ));
        result
    }
    pub(super) fn field_rect(&self, i: usize) -> Rect {
        Rect(
            self.workspace_size.0 as i32 - 161,
            401 + i as i32 * 25,
            153,
            22,
        )
    }
    pub(super) fn panel_hit(&mut self, textures: &[Texture]) -> bool {
        if !self.model_panel
            || self.pointer.0 < self.workspace_size.0 as i32 - 248
            || self.pointer.1 < 64
            || self.pointer.1 >= self.workspace_size.1 as i32 - 64
        {
            return false;
        }
        for (r, a, _, enabled) in self.panel_buttons() {
            if r.contains(self.pointer.0, self.pointer.1) {
                if !enabled {
                    self.status = match a {
                        PanelAction::Undo => "No undo history",
                        PanelAction::Redo => "No redo history",
                        PanelAction::Apply => "Complete a valid shape first; click the starting point to close the line chain",
                        PanelAction::Extrude | PanelAction::Cut => {
                            "Finish Draw mode first; Cut also requires selected targets"
                        }
                        PanelAction::FacePlane
                        | PanelAction::PushPull
                        | PanelAction::SourceMaterial => "Select a source face first",
                        PanelAction::Look
                        | PanelAction::Offset
                        | PanelAction::Rectangle
                        | PanelAction::Polygon => "Choose a world or selected-face workplane first",
                        _ => "Select the required geometry or start an operation first",
                    }
                    .into();
                    return true;
                }
                if let Err(e) = self.panel_action(a, textures) {
                    self.model.error = Some(e.clone());
                    self.status = e;
                }
                return true;
            }
        }
        for i in 0..self.model.fields.len() {
            if self.field_rect(i).contains(self.pointer.0, self.pointer.1) {
                self.model.field = Some(i);
                self.model.select_all = true;
                return true;
            }
        }
        true
    }
    pub(super) fn panel_action(
        &mut self,
        a: PanelAction,
        textures: &[Texture],
    ) -> Result<(), String> {
        use PanelAction::*;
        if self.gesture.is_some() || self.clip.is_some() {
            self.cancel();
        }
        match a {
            Preview => {} // host intercepts preview capture
            Draw => {
                if self.model.draw_mode {
                    return Ok(());
                }
                if self.model.plane.is_none() {
                    self.panel_action(XZ, textures)?;
                }
                self.model_panel = true;
                self.panel_action(Polygon, textures)?;
            }
            Undo => self.undo(),
            Redo => self.redo(),
            Layout => {
                let four = self.maximized.is_some();
                self.set_four_view_layout(four);
            }
            Member => {
                self.member_mode = !self.member_mode;
                self.status = "Member selection permits individual face/vertex edits".into();
            }
            FacePlane => {
                let anchor = self.face.ok_or("Select a face first")?;
                let targets = self.face_targets(&self.doc, anchor);
                let (b, f) = *targets.first().ok_or("Selected face disappeared")?;
                let mut plane = Workplane::face(
                    self.doc
                        .brushes
                        .iter()
                        .find(|p| p.id == b)
                        .ok_or("Source missing")?,
                    f,
                )?;
                plane.regions = self.face_regions(&targets);
                plane.region_edges = face::union_outline(&plane.regions, plane.n);
                if let Some(origin) = plane.regions.iter().flatten().min_by(|a, b| {
                    a[0].total_cmp(&b[0])
                        .then(a[1].total_cmp(&b[1]))
                        .then(a[2].total_cmp(&b[2]))
                }) {
                    plane.origin = *origin;
                }
                self.choose_sketch_plane(plane);
            }
            XZ | XY | ZY => {
                let axis = if a == XZ {
                    1
                } else if a == XY {
                    2
                } else {
                    0
                };
                let mut plane = Workplane::world(axis, self.doc.grid.origin[axis]);
                plane.origin = self.doc.grid.origin;
                self.choose_sketch_plane(plane);
            }
            Look => {
                let p = self.model.plane.as_ref().ok_or("Choose a plane")?;
                let points: Vec<_> = p.regions.iter().flatten().copied().collect();
                let target = if points.is_empty() {
                    p.origin
                } else {
                    mul(
                        points.iter().fold([0.; 3], |a, b| add(a, *b)),
                        1. / points.len() as f64,
                    )
                };
                let direction = mul(p.n, -1.);
                self.camera.position = vec(add(target, mul(p.n, 8.)));
                self.camera.yaw = (-direction[0].atan2(direction[2])) as f32;
                self.camera.pitch = direction[1].asin() as f32;
            }
            Offset => {
                self.cancel_model();
                self.model.offset = true;
                self.model.fields = vec!["0".into()];
                self.model.field = Some(0);
                self.status =
                    "Offset selected workplane along its normal; Apply establishes it".into();
            }
            Rectangle | Polygon => {
                self.remember_sketch();
                self.cancel_model();
                self.clear_vertices();
                self.vertex.mode = false;
                self.face_mode = false;
                self.tool = Tool::Select;
                let plane = self
                    .model
                    .plane
                    .clone()
                    .ok_or("Choose world or selected-face workplane")?;
                let kind = if a == Rectangle {
                    SketchKind::Rectangle
                } else {
                    SketchKind::Polygon
                };
                self.model.draw_mode = true;
                self.model.sketch = Some(Sketch {
                    plane,
                    kind,
                    points: vec![],
                    closed: false,
                    hover: None,
                    selected: None,
                });
                self.model.fields = if kind == SketchKind::Rectangle {
                    vec!["0".into(), "0".into(), "0.5".into(), "4".into()]
                } else {
                    vec!["0".into(), "0".into(), "0".into()]
                };
                self.status="Draw: reuse corners/midpoints | soft U/V guides | Alt: grid only | Done finishes; Esc cancels".into();
            }
            Extrude | Cut => {
                if self.model.draw_mode {
                    return Err("Complete the shape and click Done first".into());
                }
                if self.model.operation.is_none() {
                    self.apply_model(textures)?;
                }
                if self.model.sketch.as_ref().is_some_and(|s| !s.closed) {
                    return Err("Close the profile first".into());
                }
                self.start_model(
                    if a == Extrude {
                        Kind::Extrude
                    } else {
                        Kind::Cut
                    },
                    textures,
                )?;
            }
            PushPull => {
                self.face.ok_or("Select a face first")?;
                self.start_model(Kind::PushPull, textures)?;
                self.status =
                    "Push/Pull offsets every selected face along its own normal; Apply commits the selection"
                        .into();
            }
            Chamfer => {
                self.cancel_model();
                self.model.edge_pick = true;
                self.model.edge = None;
                self.status="Pick a visible exterior edge on a selected brush; then enter equal face setback".into();
            }
            Group => {
                self.cancel_model();
                let before = self.doc.clone();
                let mut next = before.clone();
                next.group(
                    &format!("Group{}", next.next_group),
                    self.selected.iter().copied().collect(),
                )?;
                self.doc = next;
                self.commit(before);
            }
            Ungroup => {
                self.cancel_model();
                let before = self.doc.clone();
                self.doc
                    .groups
                    .retain(|g| !g.members.iter().any(|id| self.selected.contains(id)));
                self.commit(before);
            }
            Classify => {
                if self.model.operation.is_some() {
                    return Err("Cancel preview before changing classification".into());
                }
                self.model.prop = if self.model.sketch.is_none() && !self.selected.is_empty() {
                    !self
                        .doc
                        .brushes
                        .iter()
                        .filter(|b| self.selected.contains(&b.id))
                        .all(|b| b.class == Classification::Prop)
                } else {
                    !self.model.prop
                };
                if !self.selected.is_empty() && self.model.sketch.is_none() {
                    let before = self.doc.clone();
                    for b in &mut self.doc.brushes {
                        if self.selected.contains(&b.id) {
                            b.class = if self.model.prop {
                                Classification::Prop
                            } else {
                                Classification::Architectural
                            };
                        }
                    }
                    if let Err(e) = self.doc.accept_from(&before) {
                        self.doc = before;
                        return Err(e);
                    }
                    self.commit(before);
                }
                self.status = if self.model.prop {
                    "Prop exemption explicitly enabled"
                } else {
                    "Architecture: all corners must lie on the fixed lattice"
                }
                .into();
            }
            Diagnose => {
                let ids = self.doc.violations();
                self.selected = ids.iter().copied().collect();
                self.status = format!(
                    "Migration: {} off-grid architectural brushes: {:?}. Repair or explicitly classify actual props. Save requires resolution.",
                    ids.len(),
                    ids
                );
            }
            SourceMaterial => {
                self.model.source_material = true;
                self.preview_model(textures);
            }
            CurrentMaterial => {
                self.model.source_material = false;
                self.preview_model(textures);
            }
            Apply => self.apply_model(textures)?,
            Cancel => {
                self.cancel();
            }
        }
        Ok(())
    }
    fn choose_sketch_plane(&mut self, plane: Workplane) {
        let same = self.model.plane.as_ref().is_some_and(|p| {
            p.source == plane.source
                && p.origin == plane.origin
                && p.n == plane.n
                && p.u == plane.u
                && p.v == plane.v
        });
        if same {
            self.model.plane = Some(plane);
            return;
        }
        self.cancel_model();
        self.model.profiles.clear();
        self.model.selected_profiles.clear();
        self.model.plane = Some(plane);
    }
    fn remember_sketch(&mut self) {
        let Some(s) = self.model.sketch.as_ref().filter(|s| s.closed) else {
            return;
        };
        if self.model.error.is_some()
            || crate::brush::modeling::outline(&s.points, s.plane.n).is_err()
        {
            return;
        }
        let mut saved = s.clone();
        saved.hover = None;
        if let Some(i) = self.model.profile_index {
            self.model.profiles[i] = saved;
        } else {
            self.model.profile_index = Some(self.model.profiles.len());
            self.model.profiles.push(saved);
            self.model.selected_profiles = BTreeSet::from([self.model.profiles.len() - 1]);
        }
    }
    fn select_profile(&mut self, index: usize, point: usize) {
        let mut s = self.model.profiles[index].clone();
        s.selected = Some(point);
        self.model.fields = if s.kind == SketchKind::Rectangle {
            let a = s.plane.local(s.points[0]);
            let b = s.plane.local(s.points[2]);
            vec![
                a[0].to_string(),
                a[1].to_string(),
                (b[0] - a[0]).to_string(),
                (b[1] - a[1]).to_string(),
            ]
        } else {
            let uv = s.plane.local(s.points[point]);
            vec![uv[0].to_string(), uv[1].to_string(), "0".into()]
        };
        self.model.sketch = Some(s);
        self.model.profile_index = Some(index);
        self.model.selected_profiles.insert(index);
        self.model.field = None;
        self.model.error = None;
        self.status = format!(
            "Outline {} active; {} selected. Shift-click toggles outlines; Extrude or Cut uses the selection",
            index + 1,
            self.model.selected_profiles.len()
        );
    }
    fn hit_profile(&self) -> Option<(usize, usize)> {
        let (v, r) = self.view_at(self.pointer)?;
        let project = |p| {
            if v == 3 {
                self.project(p, r)
            } else {
                Some(self.screen(p, v, r))
            }
        };
        let mut best: Option<(f64, usize, usize)> = None;
        for (index, s) in self.model.profiles.iter().enumerate() {
            for i in 0..s.points.len() {
                let Some((a, b)) =
                    project(s.points[i]).zip(project(s.points[(i + 1) % s.points.len()]))
                else {
                    continue;
                };
                let dx = (b.0 - a.0) as f64;
                let dy = (b.1 - a.1) as f64;
                let px = (self.pointer.0 - a.0) as f64;
                let py = (self.pointer.1 - a.1) as f64;
                let t = ((px * dx + py * dy) / (dx * dx + dy * dy).max(1.)).clamp(0., 1.);
                let distance = (px - t * dx).powi(2) + (py - t * dy).powi(2);
                if distance <= 64. && best.as_ref().is_none_or(|b| distance < b.0) {
                    best = Some((
                        distance,
                        index,
                        if t > 0.5 { (i + 1) % s.points.len() } else { i },
                    ));
                }
            }
        }
        best.map(|(_, i, p)| (i, p))
    }
    pub(super) fn cancel_model(&mut self) -> bool {
        let active = self.model.operation.is_some()
            || self.model.sketch.is_some()
            || self.model.offset
            || self.model.edge_pick;
        if let Some(op) = self.model.operation.take() {
            self.doc = op.before;
        }
        self.model.sketch = None;
        self.model.inference = None;
        self.model.snap_mesh = None;
        self.model.snap_sizes = None;
        self.model.profile_index = None;
        self.model.selected_profiles.clear();
        self.model.draw_mode = false;
        self.model.fields.clear();
        self.model.field = None;
        self.model.error = None;
        self.model.edge_pick = false;
        self.model.edge = None;
        self.model.offset = false;
        self.model.distance_drag = None;
        active
    }
    pub(super) fn start_model(&mut self, kind: Kind, textures: &[Texture]) -> Result<(), String> {
        if let Some(op) = self.model.operation.take() {
            self.doc = op.before;
        }
        let faces = self.selected_face_targets();
        let profiles = if matches!(kind, Kind::Extrude | Kind::Cut) {
            self.remember_sketch();
            let mut profiles: Vec<_> = self
                .model
                .selected_profiles
                .iter()
                .map(|&i| Profile {
                    outline: Some(i),
                    owner: None,
                    sketch: self.model.profiles[i].clone(),
                })
                .collect();
            if profiles.is_empty() {
                for &(id, f) in &faces {
                    let brush = self
                        .doc
                        .brushes
                        .iter()
                        .find(|b| b.id == id)
                        .ok_or("Face source missing")?;
                    let plane = Workplane::face(brush, f)?;
                    let points = plane.region.clone().ok_or("Face outline missing")?;
                    profiles.push(Profile {
                        outline: None,
                        owner: Some(id),
                        sketch: Sketch {
                            plane,
                            points,
                            kind: SketchKind::Polygon,
                            closed: true,
                            hover: None,
                            selected: None,
                        },
                    });
                }
            }
            if profiles.is_empty() {
                return Err("Select faces or closed sketches first".into());
            }
            profiles
        } else {
            vec![]
        };
        let mut targets = self.selected.clone();
        targets.extend(profiles.iter().filter_map(|p| p.owner));
        self.model.operation = Some(Operation {
            before: self.doc.clone(),
            kind,
            error: None,
            selection: targets.clone(),
            targets,
            profiles,
            faces: if matches!(kind, Kind::PushPull) {
                faces
            } else {
                BTreeSet::new()
            },
        });
        self.model.fields = vec![
            match kind {
                Kind::Chamfer(..) => "0.25",
                Kind::Cut => "-1",
                _ => "1",
            }
            .into(),
        ];
        self.model.field = Some(0);
        self.model.select_all = true;
        self.preview_model(textures);
        Ok(())
    }
    fn number(&self, i: usize) -> Result<f64, String> {
        let x: f64 = self
            .model
            .fields
            .get(i)
            .ok_or("Missing dimension")?
            .parse()
            .map_err(|_| "Enter a finite dimension")?;
        if !x.is_finite() {
            return Err("Enter a finite dimension".into());
        }
        Ok(x)
    }
    pub(super) fn preview_model(&mut self, textures: &[Texture]) {
        let Some(op) = self.model.operation.as_ref() else {
            return;
        };
        let before = op.before.clone();
        let kind = op.kind;
        let mut selection = op.targets.clone();
        let result = (|| {
            let h = self.number(0)?;
            let material = if self.model.source_material {
                self.face
                    .and_then(|(b, f)| {
                        before
                            .brushes
                            .iter()
                            .find(|p| p.id == b)
                            .and_then(|p| p.faces.iter().find(|p| p.id == f))
                    })
                    .map(|p| p.material.as_str())
                    .ok_or("Source material face missing")?
            } else {
                &textures[self.current].name
            };
            let mut next = before.clone();
            match kind {
                Kind::Extrude | Kind::Cut => {
                    let mut created_all = BTreeSet::new();
                    let mut owners: std::collections::BTreeMap<u64, BTreeSet<u64>> = op
                        .profiles
                        .iter()
                        .filter_map(|p| p.owner.map(|id| (id, BTreeSet::from([id]))))
                        .collect();
                    for profile in &op.profiles {
                        let s = &profile.sketch;
                        let parts = if matches!(kind, Kind::Cut) {
                            crate::brush::modeling::cut_profile_parts(&s.points, s.plane.n)?
                        } else {
                            crate::brush::modeling::profile_parts(&s.points, s.plane.n)?
                        };
                        let mut created = vec![];
                        for part in parts {
                            let cutter = crate::brush::modeling::extrude(
                                &part,
                                s.plane.n,
                                h,
                                material,
                                if self.model.prop {
                                    Classification::Prop
                                } else {
                                    Classification::Architectural
                                },
                            )?;
                            if matches!(kind, Kind::Cut) {
                                let targets = profile
                                    .owner
                                    .and_then(|id| owners.get(&id))
                                    .unwrap_or(&selection)
                                    .clone();
                                if targets.is_empty() {
                                    break;
                                }
                                let (q, ids) = next.cut(
                                    &targets.iter().copied().collect::<Vec<_>>(),
                                    &cutter,
                                    material,
                                )?;
                                next = q;
                                for id in &targets {
                                    selection.remove(id);
                                }
                                selection.extend(ids.iter().copied());
                                if let Some(owner) = profile.owner {
                                    owners.insert(owner, ids.into_iter().collect());
                                }
                            } else {
                                next.grid.brush(&cutter)?;
                                created.push(next.insert(cutter));
                            }
                        }
                        if matches!(kind, Kind::Extrude) {
                            if created.len() > 1 {
                                next.group(
                                    &format!("Polygon{}", next.next_group),
                                    created.clone(),
                                )?;
                            }
                            created_all.extend(created);
                        }
                    }
                    if matches!(kind, Kind::Extrude) {
                        selection = created_all;
                    }
                }
                Kind::PushPull => {
                    if op.faces.is_empty() {
                        return Err("Selected face disappeared".into());
                    }
                    for brush in &mut next.brushes {
                        let faces: Vec<_> = op
                            .faces
                            .iter()
                            .filter(|(id, _)| *id == brush.id)
                            .map(|(_, f)| *f)
                            .collect();
                        if !faces.is_empty() {
                            *brush = if faces.len() == 1 {
                                brush.push_pull(faces[0], h)?
                            } else {
                                brush.push_pull_faces(&faces, h)?
                            };
                        }
                    }
                }
                Kind::Chamfer(b, a, c) => {
                    let brush = next
                        .brushes
                        .iter_mut()
                        .find(|p| p.id == b)
                        .ok_or("Edge source missing")?;
                    *brush = brush.chamfer(a, c, h, material)?;
                }
            }
            next.accept_from(&before)?;
            Ok::<_, String>(next)
        })();
        match result {
            Ok(doc) => {
                self.doc = doc;
                self.model.operation.as_mut().unwrap().error = None;
                self.model.operation.as_mut().unwrap().selection = selection;
                self.status = format!(
                    "{} accepted preview: {} brushes. Apply commits one history step",
                    kind.label(),
                    self.doc.brushes.len()
                );
            }
            Err(e) => {
                self.doc = before;
                self.model.operation.as_mut().unwrap().error = Some(e.clone());
                self.status = e;
            }
        }
    }
    pub(super) fn apply_model(&mut self, textures: &[Texture]) -> Result<(), String> {
        if self.model.operation.is_some() {
            self.preview_model(textures);
            if let Some(e) = self.model.operation.as_ref().unwrap().error.clone() {
                return Err(e);
            }
            let op = self.model.operation.take().unwrap();
            let ids = op.selection;
            self.model.sketch = None;
            self.model.profile_index = None;
            self.model.fields.clear();
            self.model.field = None;
            let changed = self.commit(op.before);
            if changed && matches!(op.kind, Kind::Extrude) {
                // Remove in descending order so untouched outline indices stay valid.
                for index in op.profiles.iter().rev().filter_map(|p| p.outline) {
                    self.model.profiles.remove(index);
                }
            }
            self.model.selected_profiles.clear();
            self.status = format!(
                "{} {}: {} brushes{}",
                op.kind.label(),
                if changed { "applied" } else { "made no change" },
                self.doc.brushes.len(),
                if self.model.plane.as_ref().is_some_and(|p| p.detached) {
                    "; workplane detached"
                } else {
                    ""
                }
            );
            self.selected = ids;
            self.face_selection
                .retain(|(id, _)| self.selected.contains(id));
            if self
                .face
                .is_some_and(|(id, _)| !self.selected.contains(&id))
            {
                self.face = self.face_selection.last().copied();
            }
            self.model.edge = None;
            return Ok(());
        }
        if self.model.offset {
            let h = self.number(0)?;
            let plane = self.model.plane.as_mut().ok_or("Choose a plane")?;
            plane.origin = add(plane.origin, mul(plane.n, h));
            plane.source = None;
            plane.detached = false;
            plane.region = None;
            plane.regions.clear();
            plane.region_edges.clear();
            if h.abs() > EPS {
                self.model.profiles.clear();
                self.model.selected_profiles.clear();
            }
            self.model.profile_index = None;
            self.model.offset = false;
            self.model.fields.clear();
            self.model.field = None;
            return Ok(());
        }
        if self.model.draw_mode
            && self
                .model
                .sketch
                .as_ref()
                .is_some_and(|s| s.points.is_empty())
            && !self.model.profiles.is_empty()
        {
            let last = self.model.profiles.len() - 1;
            self.select_profile(last, 0);
        }
        if self.model.sketch.is_some() {
            if self.model.draw_mode && !self.model.sketch.as_ref().unwrap().closed {
                return Err("Complete the shape first: use two rectangle corners or click the starting point of the line chain".into());
            }
            self.complete_sketch()?;
            self.model.draw_mode = false;
            self.status = format!(
                "{} outlines retained on this plane; click an outline to edit, Extrude or Cut",
                self.model.profiles.len()
            );
        }
        Ok(())
    }
    pub(super) fn complete_sketch(&mut self) -> Result<(), String> {
        self.update_sketch_fields()?;
        let s = self.model.sketch.as_mut().ok_or("Draw a shape first")?;
        // Keep click order and the first endpoint stable for subsequent editing.
        crate::brush::modeling::outline(&s.points, s.plane.n)?;
        s.closed = true;
        s.hover = None;
        self.model.field = None;
        self.model.error = None;
        self.remember_sketch();
        self.model.inference = None;
        self.status = "Shape closed; click elsewhere for another outline, or Done to finish".into();
        Ok(())
    }
    fn update_sketch_fields(&mut self) -> Result<(), String> {
        let Some(sketch) = self.model.sketch.as_ref() else {
            return Ok(());
        };
        let kind = sketch.kind;
        let p = sketch.plane.clone();
        let u = self.number(0)?;
        let v = self.number(1)?;
        let points = if kind == SketchKind::Rectangle {
            let w = self.number(2)?;
            let h = self.number(3)?;
            vec![
                p.point(u, v),
                p.point(u + w, v),
                p.point(u + w, v + h),
                p.point(u, v + h),
            ]
        } else {
            let mut points = sketch.points.clone();
            let end = p.point(u, v);
            if !self.model.prop && !p.compatible(&self.doc.grid, end) {
                return Err("Exact endpoint is off the global lattice".into());
            }
            if !points.is_empty() {
                let i = sketch
                    .selected
                    .unwrap_or(points.len() - 1)
                    .min(points.len() - 1);
                points[i] = end;
            } else {
                points.push(end);
            }
            let length = self.number(2)?;
            if length > 0. && points.len() > 1 {
                let i = sketch
                    .selected
                    .unwrap_or(points.len() - 1)
                    .min(points.len() - 1);
                let prev = if i == 0 { points.len() - 1 } else { i - 1 };
                let start = points[prev];
                let delta = sub(points[i], start);
                if dot(delta, delta) < EPS {
                    return Err("Segment has no direction".into());
                }
                points[i] = add(start, mul(unit(delta), length));
            }
            points
        };
        if !self.model.prop && points.iter().any(|x| !p.compatible(&self.doc.grid, *x)) {
            return Err("No grid-compatible result at this value".into());
        }
        if sketch.closed {
            crate::brush::modeling::outline(&points, p.n)?;
        }
        self.model.sketch.as_mut().unwrap().points = points;
        Ok(())
    }
    pub(super) fn model_character(&mut self, c: char, textures: &[Texture]) -> bool {
        // A/D are shortcuts, never numeric input, including sketch/offset fields.
        if (self.model.field.is_some() || self.model.operation.is_some())
            && self.command.is_none()
            && matches!(c, 'a' | 'A' | 'd' | 'D')
        {
            return true;
        }
        if let Some(i) = self.model.field {
            if (c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))
                && self.model.fields[i].len() < 64
            {
                if self.model.select_all {
                    self.model.fields[i].clear();
                    self.model.select_all = false;
                }
                self.model.fields[i].push(c);
                if self.model.operation.is_some() {
                    self.preview_model(textures);
                } else if self.model.sketch.is_some() {
                    if let Err(e) = self.update_sketch_fields() {
                        self.model.error = Some(e.clone());
                        self.status = e;
                    } else {
                        self.model.error = None;
                    }
                }
            }
            return true;
        }
        false
    }
    pub(super) fn model_key(&mut self, key: Key, ctrl: bool, textures: &[Texture]) -> bool {
        if self.model.operation.is_some()
            && matches!(key, Key::A | Key::D)
            && self.command.is_none()
            && !ctrl
            && !self.alt
            && !self.help
            && !self.palette
        {
            if self.model.distance_drag.is_none() {
                match self.number(0) {
                    Ok(h) => {
                        let step = if key == Key::D { self.snap } else { -self.snap };
                        self.model.fields[0] = (h + step).to_string();
                        self.preview_model(textures);
                    }
                    Err(e) => self.status = e,
                }
            }
            return true;
        }
        if let Some(i) = self.model.field {
            match key {
                Key::Back => {
                    if self.model.select_all {
                        self.model.fields[i].clear();
                        self.model.select_all = false;
                    } else {
                        self.model.fields[i].pop();
                    }
                    if self.model.sketch.is_some() && self.model.operation.is_none() {
                        match self.update_sketch_fields() {
                            Ok(()) => self.model.error = None,
                            Err(e) => {
                                self.model.error = Some(e.clone());
                                self.status = e;
                            }
                        }
                    } else {
                        self.preview_model(textures);
                    }
                }
                Key::Return => {
                    let result = if self.model.draw_mode && self.model.sketch.is_some() {
                        self.complete_sketch()
                    } else {
                        self.apply_model(textures)
                    };
                    if let Err(e) = result {
                        self.model.error = Some(e.clone());
                        self.status = e;
                    }
                }
                Key::Tab => {
                    self.model.field = Some((i + 1) % self.model.fields.len());
                    self.model.select_all = true;
                }
                _ => {}
            }
            return true;
        }
        if self.model.operation.is_some() && key == Key::Return {
            if let Err(e) = self.apply_model(textures) {
                self.status = e;
            }
            return true;
        }
        if self.model.sketch.is_some() {
            match key {
                Key::Return => {
                    if let Err(e) = self.apply_model(textures) {
                        self.model.error = Some(e.clone());
                        self.status = e;
                    }
                }
                Key::Back => {
                    let s = self.model.sketch.as_mut().unwrap();
                    if s.kind == SketchKind::Polygon {
                        if !s.closed {
                            s.points.pop();
                        }
                        s.closed = false;
                        self.model.draw_mode = true;
                        s.selected = s.points.len().checked_sub(1);
                        let uv = s
                            .points
                            .last()
                            .map(|p| s.plane.local(*p))
                            .unwrap_or([0.; 2]);
                        self.model.fields = vec![uv[0].to_string(), uv[1].to_string(), "0".into()];
                        self.model.error = None;
                    }
                }
                _ => return false,
            }
            return true;
        }
        false
    }
    pub(super) fn model_pointer(&mut self) {
        if let Some((start, h)) = self.model.distance_drag {
            self.model.fields[0] =
                (h + ((self.pointer.0 - start) as f64 / 12.).round() * self.snap).to_string();
            return;
        }
        let Some(s) = self.model.sketch.as_ref() else {
            self.model.inference = None;
            return;
        };
        if s.closed && !self.model.draw_mode {
            self.model.inference = None;
            return;
        }
        let plane = s.plane.clone();
        let Some((v, r)) = self.view_at(self.pointer) else {
            self.model.sketch.as_mut().unwrap().hover = None;
            self.model.inference = None;
            return;
        };
        let (o, d) = self.ray(self.pointer, v, r);
        let Some(raw) = plane.hit(o, d) else {
            self.model.sketch.as_mut().unwrap().hover = None;
            self.model.inference = None;
            return;
        };
        let projected = plane.projected_snap(&self.doc.grid, raw, self.snap);
        let baseline = if self.model.prop || plane.compatible(&self.doc.grid, projected) {
            Some(projected)
        } else {
            plane.snapped(&self.doc.grid, raw, self.snap)
        };
        let inference = if self.model.draw_mode {
            self.infer_draw_point(&plane, raw, baseline, v, r)
        } else {
            drawing_snap::Inference {
                point: baseline,
                ..Default::default()
            }
        };
        self.model.sketch.as_mut().unwrap().hover = inference.point;
        self.model.inference = Some(inference);
    }
    pub(super) fn model_click(&mut self, textures: &[Texture]) -> bool {
        if self.model.edge_pick {
            if let Some((b, a, c)) = self.hit_edge() {
                self.model.edge = Some((b, a, c));
                self.model.edge_pick = false;
                if let Err(e) = self.start_model(Kind::Chamfer(b, a, c), textures) {
                    self.status = e;
                }
            } else {
                self.status = "No visible selected exterior edge within 8 pixels".into();
            }
            return true;
        }
        self.model.field = None;
        if self.model.operation.is_some() {
            return true;
        }
        if self.model.draw_mode {
            self.model_pointer();
        }
        if !self.model.draw_mode
            && (self.tool != Tool::Select || self.vertex.mode || self.face_mode)
        {
            return false;
        }
        let drawing_chain = self.model.draw_mode
            && self
                .model
                .sketch
                .as_ref()
                .is_some_and(|s| !s.closed && !s.points.is_empty());
        if !drawing_chain {
            if let Some((index, point)) = self.hit_profile().filter(|_| !self.model.draw_mode) {
                self.remember_sketch();
                if self.vertex.shift && self.model.selected_profiles.remove(&index) {
                    if let Some(&next) = self.model.selected_profiles.iter().next_back() {
                        self.select_profile(next, 0);
                    } else {
                        self.model.sketch = None;
                        self.model.profile_index = None;
                        self.model.fields.clear();
                        self.model.error = None;
                    }
                    self.status = format!(
                        "{} outlines selected; Shift-click to add/remove",
                        self.model.selected_profiles.len()
                    );
                } else {
                    if !self.vertex.shift {
                        self.model.selected_profiles.clear();
                    }
                    self.select_profile(index, point);
                }
                return true;
            }
            if self.model.draw_mode && self.model.sketch.as_ref().is_none_or(|s| s.closed) {
                let kind = self
                    .model
                    .sketch
                    .as_ref()
                    .map(|s| s.kind)
                    .unwrap_or(SketchKind::Polygon);
                let action = if kind == SketchKind::Rectangle {
                    PanelAction::Rectangle
                } else {
                    PanelAction::Polygon
                };
                if let Err(e) = self.panel_action(action, textures) {
                    self.status = e;
                    return true;
                }
                self.model_pointer();
            } else if !self.model.draw_mode {
                // Blank clicks remain available for ordinary face/solid selection.
                self.cancel_model();
                return false;
            }
        }
        let Some(s) = self.model.sketch.as_ref() else {
            return false;
        };
        if self.model.draw_mode
            && s.kind == SketchKind::Polygon
            && !s.closed
            && s.points.len() >= 3
            && s.hover
                .is_some_and(|p| dot(sub(p, s.points[0]), sub(p, s.points[0])) < 1e-14)
        {
            if let Err(e) = self.complete_sketch() {
                self.model.error = Some(e.clone());
                self.status = e;
            }
            return true;
        }
        if s.closed {
            return true;
        }
        let Some(p) = s.hover else {
            self.status = "No compatible grid point here (or view is parallel to the plane)".into();
            return true;
        };
        let s = self.model.sketch.as_mut().unwrap();
        if s.kind == SketchKind::Rectangle && !s.points.is_empty() {
            let a = s.plane.local(s.points[0]);
            let b = s.plane.local(p);
            self.model.fields = vec![
                a[0].to_string(),
                a[1].to_string(),
                (b[0] - a[0]).to_string(),
                (b[1] - a[1]).to_string(),
            ];
            if let Err(e) = self.complete_sketch() {
                self.model.error = Some(e.clone());
                self.status = e;
            }
        } else {
            if s.points
                .last()
                .is_some_and(|q| dot(sub(*q, p), sub(*q, p)) < EPS * EPS)
            {
                self.status = "Place the next point at a different grid position".into();
                return true;
            }
            if s.points.len() >= 30 {
                self.status = "Shape limit: 30 corners; click the start to close".into();
                return true;
            }
            s.points.push(p);
            s.selected = Some(s.points.len() - 1);
            let uv = s.plane.local(p);
            self.model.fields[0] = uv[0].to_string();
            self.model.fields[1] = uv[1].to_string();
            if s.kind == SketchKind::Polygon {
                self.model.fields[2] = "0".into();
            }
            self.model.error = None;
            self.status = format!(
                "{} corners; click the starting point to close, Backspace removes the last",
                s.points.len()
            );
        }
        true
    }
    fn hit_edge(&self) -> Option<(u64, u64, u64)> {
        let (v, r) = self.view_at(self.pointer)?;
        if v != 3 {
            return None;
        }
        let mut hits = vec![];
        for b in self
            .doc
            .brushes
            .iter()
            .filter(|b| self.selected.contains(&b.id))
        {
            for (a, c, p, q) in b.edges().ok()? {
                let Some((x, y)) = self.project(p, r).zip(self.project(q, r)) else {
                    continue;
                };
                let dx = (y.0 - x.0) as f64;
                let dy = (y.1 - x.1) as f64;
                let length = dx * dx + dy * dy;
                if length < 1. {
                    continue;
                }
                let t = (((self.pointer.0 - x.0) as f64 * dx + (self.pointer.1 - x.1) as f64 * dy)
                    / length)
                    .clamp(0., 1.);
                let pixel = (
                    (x.0 as f64 + dx * t).round() as i32,
                    (x.1 as f64 + dy * t).round() as i32,
                );
                let distance =
                    ((pixel.0 - self.pointer.0).pow(2) + (pixel.1 - self.pointer.1).pow(2)) as f64;
                if distance > 64. {
                    continue;
                }
                let point = add(p, mul(sub(q, p), t));
                let camera = self.camera.position;
                let o = [camera.x as f64, camera.y as f64, camera.z as f64];
                let delta = sub(point, o);
                let depth = dot(delta, delta).sqrt();
                let dir = unit(delta);
                if self
                    .doc
                    .brushes
                    .iter()
                    .filter_map(|b| b.ray(o, dir))
                    .any(|(d, _)| d < depth - 0.01)
                {
                    continue;
                }
                hits.push((distance, depth, b.id, a, c));
            }
        }
        hits.sort_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then(a.1.total_cmp(&b.1))
                .then(a.2.cmp(&b.2))
        });
        hits.first().map(|x| (x.2, x.3, x.4))
    }
    pub(super) fn reconcile_model(&mut self) {
        if let Some(p) = &mut self.model.plane {
            if let Some((b, f)) = p.source {
                if !self.doc.brushes.iter().any(|a| {
                    a.id == b
                        && a.faces.iter().any(|a| {
                            a.id == f
                                && dot(a.n, p.n) > 1. - 1e-10
                                && (dot(a.n, p.origin) - a.d).abs() < 1e-7
                        })
                }) {
                    p.source = None;
                    p.detached = true;
                    p.region = None;
                    p.regions.clear();
                    p.region_edges.clear();
                    self.status = "Source face disappeared; workplane is detached".into();
                }
            }
        }
        self.model.edge = None;
    }
    pub(super) fn draw_model_grid(&self, c: &mut Canvas<'_>, v: usize, r: Rect) {
        if let Some(p) = &self.model.plane {
            let anchor = self
                .model
                .sketch
                .as_ref()
                .and_then(|s| s.hover.or(s.points.first().copied()))
                .unwrap_or(p.origin);
            let step = self.doc.grid.display_increment(self.snap, 0.25);
            let patch = self.grid_patch(p, anchor, step, 10);
            self.draw_grid_patch(c, v, r, &patch, [52, 90, 96, 255], None);
        }
    }
    pub(super) fn draw_model(&self, c: &mut Canvas<'_>, v: usize, r: Rect) {
        let project = |p| {
            if v == 3 {
                self.project(p, r)
            } else {
                Some(self.screen(p, v, r))
            }
        };
        for (index, s) in self.model.profiles.iter().enumerate() {
            if self.model.profile_index == Some(index) && self.model.sketch.is_some() {
                continue;
            }
            let color = if self.model.selected_profiles.contains(&index) {
                ACCENT
            } else {
                [100, 190, 210, 255]
            };
            for i in 0..s.points.len() {
                if let Some((a, b)) =
                    project(s.points[i]).zip(project(s.points[(i + 1) % s.points.len()]))
                {
                    workspace::line(c, a, b, r, color);
                    c.border(a.0 - 3, a.1 - 3, 7, 7, color);
                }
            }
            if let Some(a) = project(s.points[0]) {
                c.text(
                    a.0 + 7,
                    a.1 - 12,
                    &format!("OUTLINE {}", index + 1),
                    1,
                    color,
                );
            }
        }
        if let Some(op) = &self.model.operation {
            let ruler = self.ruler(r);
            c.rect(ruler.0, ruler.1, ruler.2, ruler.3, PANEL);
            let value = self.model.fields.first().map(String::as_str).unwrap_or("?");
            c.text(
                ruler.0 + 4,
                ruler.1 + 5,
                &format!(
                    "{} DISTANCE {}",
                    if op.error.is_some() {
                        "X INVALID"
                    } else {
                        "VALID"
                    },
                    value
                ),
                1,
                if op.error.is_some() {
                    [255, 120, 110, 255]
                } else {
                    ACCENT
                },
            );
            c.text(ruler.0 + 4, ruler.1 + 17, "A - / D + / WHEEL ZOOM", 1, INK);
        }
        if let Some(s) = &self.model.sketch {
            if self.model.error.is_some() {
                c.text(
                    r.0 + 12,
                    r.1 + 30,
                    "X INVALID DIMENSION - CORRECT OR CANCEL",
                    1,
                    [255, 120, 110, 255],
                );
            }
            let mut points = s.points.clone();
            if !s.closed {
                if let Some(p) = s.hover {
                    if s.kind == SketchKind::Rectangle && !points.is_empty() {
                        let a = s.plane.local(points[0]);
                        let b = s.plane.local(p);
                        points = vec![
                            s.plane.point(a[0], a[1]),
                            s.plane.point(b[0], a[1]),
                            s.plane.point(b[0], b[1]),
                            s.plane.point(a[0], b[1]),
                            s.plane.point(a[0], a[1]),
                        ];
                    } else {
                        points.push(p);
                    }
                }
            }
            for i in 0..points.len() {
                if let Some(a) = project(points[i]) {
                    c.border(a.0 - 4, a.1 - 4, 9, 9, ACCENT);
                    if i > 0 {
                        if let Some(b) = project(points[i - 1]) {
                            workspace::line(c, a, b, r, ACCENT);
                        }
                    }
                    if s.closed {
                        if let Some(b) = project(points[(i + 1) % points.len()]) {
                            workspace::line(c, a, b, r, [90, 255, 190, 255]);
                        }
                    }
                }
            }
            if self.model.draw_mode
                && !s.closed
                && s.kind == SketchKind::Polygon
                && s.points.len() >= 3
            {
                if let Some(a) = project(s.points[0]) {
                    c.border(a.0 - 7, a.1 - 7, 15, 15, [90, 255, 190, 255]);
                    c.text(a.0 + 10, a.1 - 12, "CLOSE", 1, [90, 255, 190, 255]);
                }
            }
            if let Some(i) = s.selected.filter(|i| *i < s.points.len()) {
                if let Some(a) = project(s.points[i]) {
                    c.border(a.0 - 6, a.1 - 6, 13, 13, [230, 245, 255, 255]);
                    c.text(a.0 + 9, a.1 + 5, &format!("P{}", i + 1), 1, INK);
                    if i > 0 || s.closed {
                        let j = if i == 0 { s.points.len() - 1 } else { i - 1 };
                        if let Some(b) = project(s.points[j]) {
                            workspace::line(c, a, b, r, [230, 245, 255, 255]);
                        }
                    }
                }
            }
            if !s.closed && s.hover.is_none() && r.contains(self.pointer.0, self.pointer.1) {
                c.text(
                    self.pointer.0 + 8,
                    self.pointer.1,
                    "X NO GRID POINT",
                    1,
                    [255, 120, 110, 255],
                );
            }
        }
        self.draw_inferences(c, v, r);
        if self.model.edge_pick {
            if let Some((b, a, d)) = self.hit_edge() {
                if let Some(brush) = self.doc.brushes.iter().find(|p| p.id == b) {
                    if let Ok(edges) = brush.edges() {
                        if let Some((_, _, p, q)) = edges.iter().find(|e| e.0 == a && e.1 == d) {
                            if let Some((a, b)) = project(*p).zip(project(*q)) {
                                workspace::line(c, a, b, r, [90, 255, 190, 255]);
                            }
                        }
                    }
                }
            }
        }
    }
    pub(super) fn draw_model_panel(&self, c: &mut Canvas<'_>) {
        if !self.model_panel {
            return;
        }
        let x = self.workspace_size.0 as i32 - 248;
        c.rect(x, 64, 248, self.workspace_size.1 as i32 - 128, PANEL);
        for (r, action, label, enabled) in self.panel_buttons() {
            let active = self.model.draw_mode
                && (action == PanelAction::Draw
                    || self.model.sketch.as_ref().is_some_and(|s| {
                        (action == PanelAction::Rectangle && s.kind == SketchKind::Rectangle)
                            || (action == PanelAction::Polygon && s.kind == SketchKind::Polygon)
                    }));
            c.rect(
                r.0,
                r.1,
                r.2,
                r.3,
                if active {
                    [69, 58, 42, 255]
                } else if enabled {
                    [40, 52, 65, 255]
                } else {
                    [28, 33, 40, 255]
                },
            );
            c.text(
                r.0 + 4,
                r.1 + 7,
                label,
                1,
                if enabled { INK } else { MUTED },
            );
        }
        let title = if let Some(op) = &self.model.operation {
            format!(
                "{} {}",
                op.kind.label(),
                if op.error.is_none() {
                    "VALID"
                } else {
                    "INVALID X"
                }
            )
        } else if self.model.sketch.is_none() && self.selected_face_targets().len() > 1 {
            format!("{} FACES SELECTED", self.selected_face_targets().len())
        } else if self.model.selected_profiles.len() > 1 {
            format!("{} OUTLINES SELECTED", self.model.selected_profiles.len())
        } else if let Some(s) = &self.model.sketch {
            format!(
                "{:?}: {} corners {}",
                s.kind,
                s.points.len(),
                if s.closed { "CLOSED" } else { "OPEN" }
            )
        } else if self.model.offset {
            "PLANE OFFSET".into()
        } else if !self.model.profiles.is_empty() {
            format!("{} OUTLINES: CLICK TO SELECT", self.model.profiles.len())
        } else {
            if self.model.plane.as_ref().is_some_and(|p| p.detached) {
                "DETACHED WORKPLANE"
            } else {
                "WORKPLANE / DIMENSIONS"
            }
            .into()
        };
        c.text(x + 5, 378, &title, 1, ACCENT);
        let labels = if self.model.operation.is_some() {
            vec!["Distance"]
        } else if self.model.offset {
            vec!["Offset"]
        } else if self
            .model
            .sketch
            .as_ref()
            .is_some_and(|s| s.kind == SketchKind::Polygon)
        {
            vec!["End U", "End V", "Length"]
        } else {
            vec!["Start U", "Start V", "Width U", "Height V"]
        };
        for (i, value) in self.model.fields.iter().enumerate() {
            let r = self.field_rect(i);
            c.text(x + 5, r.1 + 7, labels.get(i).unwrap_or(&"Value"), 1, INK);
            c.rect(r.0, r.1, r.2, r.3, BACKGROUND);
            c.border(
                r.0,
                r.1,
                r.2,
                r.3,
                if self.model.field == Some(i) {
                    ACCENT
                } else {
                    MUTED
                },
            );
            c.text(
                r.0 + 3,
                r.1 + 7,
                &value.chars().take(24).collect::<String>(),
                1,
                INK,
            );
        }
        c.text(
            x + 5,
            494,
            if self.model.source_material {
                "MAT: SOURCE FACE"
            } else {
                "MAT: CURRENT PALETTE"
            },
            1,
            MUTED,
        );
    }
}
impl BrushEditor {
    pub(super) fn ruler(&self, r: Rect) -> Rect {
        Rect(r.0 + 24, r.1 + r.3 - 40, (r.2 - 48).min(280), 28)
    }
    pub(super) fn model_mouse(
        &mut self,
        button: MouseButton,
        pressed: bool,
        textures: &[Texture],
    ) -> bool {
        if button == MouseButton::Left && !pressed && self.model.distance_drag.take().is_some() {
            if self
                .model
                .operation
                .as_ref()
                .is_some_and(|op| op.error.is_some())
            {
                self.cancel_model();
                self.status = "Invalid final distance: operation cancelled".into();
            } else if let Err(e) = self.apply_model(textures) {
                self.status = e;
            }
            return true;
        }
        if button != MouseButton::Left
            || !pressed
            || self.model.operation.is_none()
            || self.command.is_some()
            || self.help
            || self.palette
        {
            return false;
        }
        if let Some((_, r)) = self.view_at(self.pointer) {
            if self.ruler(r).contains(self.pointer.0, self.pointer.1) {
                if let Ok(h) = self.number(0) {
                    self.model.distance_drag = Some((self.pointer.0, h));
                    self.model.field = None;
                    return true;
                }
            }
        }
        false
    }
}
impl BrushEditor {
    pub(super) fn draw_face_hover(&self, c: &mut Canvas<'_>, v: usize, r: Rect) {
        let project = |p| {
            if v == 3 {
                self.project(p, r)
            } else {
                Some(self.screen(p, v, r))
            }
        };
        for anchor in self
            .face_anchors()
            .into_iter()
            .filter(|(id, _)| self.selected.contains(id))
        {
            for (a, b) in self.face_outline(anchor) {
                if let Some((a, b)) = project(a).zip(project(b)) {
                    workspace::line(c, a, b, r, [180, 215, 245, 255]);
                }
            }
        }
        if v != 3
            || self.vertex.mode
            || self.model.sketch.is_some()
            || self.model.operation.is_some()
            || self.model.edge_pick
            || self.tool != Tool::Select
            || !r.contains(self.pointer.0, self.pointer.1)
        {
            return;
        }
        let (o, d) = self.ray(self.pointer, v, r);
        let hit = self
            .doc
            .brushes
            .iter()
            .filter_map(|b| b.ray(o, d).map(|(t, f)| (t, (b.id, b.faces[f].id))))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, anchor)) = hit {
            for (a, b) in self.face_outline(anchor) {
                if let Some((a, b)) = project(a).zip(project(b)) {
                    workspace::line(c, a, b, r, [180, 215, 245, 255]);
                }
            }
            let label = if self.face_targets(&self.doc, anchor).len() > 1 {
                "HOVER GROUP FACE"
            } else {
                "HOVER FACE"
            };
            c.text(
                self.pointer.0 + 10,
                self.pointer.1 + 8,
                label,
                1,
                [180, 215, 245, 255],
            );
        }
    }
}
