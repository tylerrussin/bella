//! Four-view framebuffer brush workspace. Document operations are transactional snapshots.
use crate::{
    brush::*,
    camera::Camera,
    editor::{Rect, ui::*},
    math::mat4::Projection,
    renderer::{Extent, RenderTarget},
    scene::{Scene, Texture},
};
use std::{collections::BTreeSet, path::PathBuf};
use winit::event::{MouseButton, VirtualKeyCode as Key};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    Select,
    Box,
    Wedge,
    Move,
    Resize,
    Rotate,
    Clip,
    Spawn,
}
const TOOLBAR_TOOLS: [(Tool, u8); 7] = [
    (Tool::Select, 1),
    (Tool::Box, 2),
    (Tool::Move, 4),
    (Tool::Resize, 5),
    (Tool::Rotate, 6),
    (Tool::Clip, 7),
    (Tool::Spawn, 8),
];
#[derive(Clone)]
struct Gesture {
    before: Document,
    start: V,
    view: usize,
    start_pixel: (i32, i32),
    last: V,
    button: MouseButton,
    pan: V,
    material: String,
    handle: Option<(V, V)>,
    vertex: Option<vertex::VertexDrag>,
    perspective: Option<perspective::PerspectiveDrag>,
}
pub struct BrushEditor {
    pub camera_speed: f32,
    alt: bool,
    pub member_mode: bool,
    model_panel: bool,
    model: modeling::Modeling,
    pub doc: Document,
    pub path: PathBuf,
    pub status: String,
    pub selected: BTreeSet<u64>,
    pub face: Option<(u64, u64)>,
    face_selection: BTreeSet<(u64, u64)>,
    pub face_mode: bool,
    face_outlines: std::cell::RefCell<face::OutlineCache>,
    vertex: vertex::VertexState,
    pub tool: Tool,
    pub snap: f64,
    pub depth: f64,
    pub base: f64,
    pub current: usize,
    pub flight: bool,
    saved: Option<Document>,
    migration: bool,
    undo: Vec<Document>,
    redo: Vec<Document>,
    gesture: Option<Gesture>,
    pub pointer: (i32, i32),
    center: V,
    zoom: [f64; 3],
    maximized: Option<usize>,
    workspace_size: (u32, u32),
    pub camera: Camera,
    scene: Scene,
    polygons: Vec<Vec<Polygon>>,
    cache_doc: Option<Document>,
    pub revision: u64,
    cached_violations: usize,
    pub command: Option<String>,
    pub help: bool,
    pub palette: bool,
    filter: String,
    page: usize,
    clip: Option<(Document, Face)>,
    clip_flip: bool,
    cycle: usize,
    last_pick: (i32, i32),
    confirm: Option<String>,
}
impl BrushEditor {
    pub fn new(doc: Document, path: PathBuf, saved: bool) -> Self {
        let migration =
            !doc.violations().is_empty() || (saved && crate::brush_io::needs_conversion(&path));
        let saved = (saved && !migration).then(|| doc.clone());
        let snap = doc.grid.increment(0.25);
        let depth = doc.grid.increment(2.);
        let base = doc.grid.origin[1];
        Self {
            camera_speed: 5.,
            alt: false,
            member_mode: false,
            model_panel: true,
            model: modeling::Modeling::default(),
            doc,
            path,
            status: "F1 HELP | F2 COMMAND | F3 MATERIALS | TAB PREVIEW".into(),
            selected: BTreeSet::new(),
            face: None,
            face_selection: BTreeSet::new(),
            face_mode: false,
            face_outlines: Default::default(),
            vertex: vertex::VertexState::default(),
            tool: Tool::Select,
            snap,
            depth,
            base,
            current: 0,
            flight: true,
            saved,
            migration,
            undo: vec![],
            redo: vec![],
            gesture: None,
            pointer: (-1, -1),
            center: [0., 2., 8.],
            zoom: [16.; 3],
            maximized: Some(3),
            workspace_size: (800, 600),
            camera: {
                let mut c = Camera::new(vec([0., 4., -5.]));
                c.pitch = -0.12;
                c
            },
            scene: Scene {
                batches: vec![],
                repeat: true,
            },
            polygons: vec![],
            cache_doc: None,
            revision: 0,
            cached_violations: 0,
            command: None,
            help: false,
            palette: false,
            filter: String::new(),
            page: 0,
            clip: None,
            clip_flip: false,
            cycle: 0,
            last_pick: (-100, -100),
            confirm: None,
        }
    }
    pub fn dirty(&self) -> bool {
        self.migration || self.saved.as_ref() != Some(&self.doc)
    }
    fn changed(&mut self) {
        self.reconcile_model();
        self.clear_vertices();
        self.selected
            .retain(|id| self.doc.brushes.iter().any(|b| b.id == *id));
        if self.face.is_some_and(|(id, f)| {
            !self.selected.contains(&id)
                || !self
                    .doc
                    .brushes
                    .iter()
                    .any(|b| b.id == id && b.faces.iter().any(|p| p.id == f))
        }) {
            self.face = None;
        }
        self.face_selection.retain(|(id, f)| {
            self.selected.contains(id)
                && self
                    .doc
                    .brushes
                    .iter()
                    .any(|b| b.id == *id && b.faces.iter().any(|p| p.id == *f))
        });
        if self.face.is_none() && !self.face_selection.is_empty() {
            self.face = self.face_selection.last().copied();
        }
        self.revision = self.revision.wrapping_add(1);
        self.confirm = None;
    }
    pub fn commit(&mut self, before: Document) -> bool {
        self.doc.clean_groups();
        match self.doc.accept_from(&before) {
            Ok(()) => {
                if self.doc != before {
                    self.undo.push(before);
                    self.trim_history();
                    self.redo.clear();
                    self.changed();
                    true
                } else {
                    false
                }
            }
            Err(e) => {
                self.doc = before;
                self.status = e;
                false
            }
        }
    }
    pub fn cancel(&mut self) -> bool {
        if self
            .gesture
            .as_ref()
            .is_some_and(|g| g.button == MouseButton::Middle)
        {
            self.gesture = None;
            self.status = if self.model.sketch.is_some() {
                "Pan stopped; sketch preserved"
            } else {
                "Pan stopped"
            }
            .into();
            return true;
        }
        if self.cancel_model() {
            self.status = "Operation cancelled".into();
            return true;
        }
        if let Some(g) = self.gesture.take() {
            self.doc = g.before;
            if g.vertex.is_some() {
                self.clear_vertices();
            }
            self.clip = None;
            self.status = "Gesture cancelled".into();
            return true;
        }
        if let Some((before, _)) = self.clip.take() {
            self.doc = before;
            self.status = "Clip cancelled".into();
            return true;
        }
        if self.command.take().is_some() {
            return true;
        }
        if self.help || self.palette {
            self.help = false;
            self.palette = false;
            return true;
        }
        false
    }
    pub fn interrupt(&mut self) {
        while self.cancel() {}
        self.pointer = (-1, -1);
        self.vertex.shift = false;
        self.alt = false;
    }
    pub fn request_exit(&mut self) -> bool {
        if self.cancel() {
            return false;
        }
        if self.dirty() && self.confirm.as_deref() != Some("exit") {
            self.confirm = Some("exit".into());
            self.status =
                "Unsaved work. Save with F5 or press Escape/close again to discard.".into();
            false
        } else {
            true
        }
    }
    /// Reflow geometry views without scaling fonts, handles, or construction zoom.
    pub fn set_workspace_size(&mut self, size: (u32, u32)) {
        let size = (size.0.max(800), size.1.max(600));
        if size != self.workspace_size {
            self.interrupt();
            self.workspace_size = size;
        }
    }
    fn palette_layout(&self) -> (usize, usize, i32) {
        let columns = (self.workspace_size.0 / 160) as usize;
        let rows = ((self.workspace_size.1 - 154) / 84) as usize;
        (columns, rows, self.workspace_size.0 as i32 / columns as i32)
    }
    pub fn views(&self) -> Vec<(usize, Rect)> {
        let (width, height) = (self.workspace_size.0 as i32, self.workspace_size.1 as i32);
        let width = if self.model_panel { width - 248 } else { width };
        let available = height - 128;
        if let Some(v) = self.maximized {
            vec![(v, Rect(0, 64, width, available))]
        } else {
            let (left, top) = (width / 2, available / 2);
            vec![
                (0, Rect(0, 64, left, top)),
                (1, Rect(left, 64, width - left, top)),
                (2, Rect(0, 64 + top, left, available - top)),
                (3, Rect(left, 64 + top, width - left, available - top)),
            ]
        }
    }
    pub fn view_at(&self, p: (i32, i32)) -> Option<(usize, Rect)> {
        self.views().into_iter().find(|(_, r)| r.contains(p.0, p.1))
    }
    fn axes(view: usize) -> (usize, usize, usize) {
        match view {
            0 => (0, 2, 1),
            1 => (0, 1, 2),
            _ => (2, 1, 0),
        }
    }
    pub fn world(&self, p: (i32, i32), view: usize, r: Rect, snap: bool) -> V {
        let (a, b, _) = Self::axes(view);
        let mut out = self.center;
        out[a] += (p.0 - r.0 - r.2 / 2) as f64 / self.zoom[view];
        out[b] -= (p.1 - r.1 - r.3 / 2) as f64 / self.zoom[view];
        if snap {
            out[a] = self.doc.grid.snap_coordinate(out[a], a, self.snap);
            out[b] = self.doc.grid.snap_coordinate(out[b], b, self.snap);
        }
        out
    }
    fn screen(&self, p: V, v: usize, r: Rect) -> (i32, i32) {
        let (a, b, _) = Self::axes(v);
        (
            r.0 + r.2 / 2 + ((p[a] - self.center[a]) * self.zoom[v]) as i32,
            r.1 + r.3 / 2 - ((p[b] - self.center[b]) * self.zoom[v]) as i32,
        )
    }
    pub fn ray(&self, p: (i32, i32), v: usize, r: Rect) -> (V, V) {
        if v < 3 {
            let (_, _, d) = Self::axes(v);
            let mut origin = self.world(p, v, r, false);
            origin[d] = if v == 0 { LIMIT * 2. } else { -LIMIT * 2. };
            let mut dir = [0.; 3];
            dir[d] = if v == 0 { -1. } else { 1. };
            (origin, dir)
        } else {
            let look = self.camera.look_direction();
            let f = [look.x as f64, look.y as f64, look.z as f64];
            let right = unit(cross([0., 1., 0.], f));
            let up = cross(f, right);
            let x = (2. * (p.0 - r.0) as f64 / r.2 as f64 - 1.) * r.2 as f64 / r.3 as f64;
            let y = 1. - 2. * (p.1 - r.1) as f64 / r.3 as f64;
            let pos = self.camera.position;
            (
                [pos.x as f64, pos.y as f64, pos.z as f64],
                unit(add(add(f, mul(right, x)), mul(up, y))),
            )
        }
    }
    pub fn pick(&mut self, additive: bool) {
        let Some((v, r)) = self.view_at(self.pointer) else {
            return;
        };
        let (o, d) = self.ray(self.pointer, v, r);
        let mut hits: Vec<_> = self
            .doc
            .brushes
            .iter()
            .filter_map(|b| b.ray(o, d).map(|(t, f)| (t, b.id, b.faces[f].id)))
            .collect();
        // A bounded pixel neighborhood keeps thin faces selectable at small projected sizes.
        if hits.is_empty() && v == 3 {
            for (dx, dy) in [
                (-3, 0),
                (3, 0),
                (0, -3),
                (0, 3),
                (-3, -3),
                (3, 3),
                (-3, 3),
                (3, -3),
            ] {
                let (o, d) = self.ray((self.pointer.0 + dx, self.pointer.1 + dy), v, r);
                for b in &self.doc.brushes {
                    if let Some((t, f)) = b.ray(o, d) {
                        if !hits.iter().any(|(_, id, _)| *id == b.id) {
                            hits.push((t, b.id, b.faces[f].id));
                        }
                    }
                }
            }
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        if self.last_pick == self.pointer && !self.vertex.shift {
            self.cycle += 1
        } else {
            self.cycle = 0
        }
        self.last_pick = self.pointer;
        if self.face_mode || self.vertex.shift {
            if self.vertex.shift {
                self.face_mode = true;
            }
            if let Some((_, id, f)) = hits.get(self.cycle % hits.len().max(1)) {
                self.pick_face((*id, *f), additive || self.vertex.shift);
            } else if !additive && !self.vertex.shift {
                self.selected.clear();
                self.face_selection.clear();
                self.face = None;
            }
            return;
        }
        if !additive {
            self.selected.clear();
            self.face_selection.clear();
            self.face = None
        }
        if !hits.is_empty() {
            let (_, id, f) = hits[self.cycle % hits.len()];
            if additive && !self.selected.insert(id) {
                self.selected.remove(&id);
            } else {
                self.selected.insert(id);
            }
            if !self.member_mode && !self.vertex.mode {
                if let Some(g) = self.doc.groups.iter().find(|g| g.members.contains(&id)) {
                    if self.selected.contains(&id) {
                        self.selected.extend(&g.members);
                    } else {
                        for id in &g.members {
                            self.selected.remove(id);
                        }
                    }
                }
            }
            self.face = self.selected.contains(&id).then_some((id, f));
            self.face_selection.clear();
            if let Some(anchor) = self.face {
                self.face_selection.insert(anchor);
            }
            let face = self
                .doc
                .brushes
                .iter()
                .find(|b| b.id == id)
                .unwrap()
                .faces
                .iter()
                .find(|p| p.id == f)
                .unwrap();
            self.status = format!(
                "Brush {id}, face {f}; hit {}/{} | {} | UV offset {:?} scale {:?} angle {}",
                self.cycle % hits.len() + 1,
                hits.len(),
                face.material,
                face.mapping.offset,
                face.mapping.scale,
                face.mapping.rotation
            );
        } else {
            self.status = "No brush under pointer".into()
        }
    }
    pub fn pointer(&mut self, p: (i32, i32)) {
        let old = self.pointer;
        self.pointer = p;
        if self
            .gesture
            .as_ref()
            .is_some_and(|g| g.button == MouseButton::Middle)
        {
            self.pan_pointer(p);
            return;
        }
        self.model_pointer();
        let Some(g) = self.gesture.clone() else {
            return;
        };
        if g.vertex.is_some() {
            self.vertex_pointer(&g, p);
            return;
        }
        if g.perspective.is_some() {
            self.perspective_pointer(&g, p);
            return;
        }
        let Some((_, r)) = self.views().into_iter().find(|(v, _)| *v == g.view) else {
            return;
        };
        if p.0 < 0 || !r.contains(p.0, p.1) {
            return;
        }
        if g.button == MouseButton::Right && g.view == 3 {
            self.camera
                .rotate(-(p.0 - old.0) as f32 * 0.006, -(p.1 - old.1) as f32 * 0.006);
            return;
        }
        let point = self.world(p, g.view, r, true);
        if let Some(active) = &mut self.gesture {
            active.last = point;
        }
        self.doc = g.before.clone();
        let material = g.material.clone();
        let (a, b, d) = Self::axes(g.view);
        let result: Result<(), String> = (|| {
            match self.tool {
                Tool::Box | Tool::Wedge => {
                    let mut lo = [0.; 3];
                    let mut hi = [0.; 3];
                    lo[a] = g.start[a].min(point[a]);
                    hi[a] = g.start[a].max(point[a]);
                    lo[b] = g.start[b].min(point[b]);
                    hi[b] = g.start[b].max(point[b]);
                    lo[d] = self.base;
                    hi[d] = self.base + self.depth;
                    if hi[a] - lo[a] < EPS || hi[b] - lo[b] < EPS {
                        return Ok(());
                    }
                    let mut brush = Brush::cuboid(0, lo, hi, &material);
                    if self.tool == Tool::Wedge {
                        let mut n = [0.; 3];
                        n[1] = 1.;
                        n[2] = -(hi[1] - lo[1]) / (hi[2] - lo[2]);
                        let dist = lo[1] + n[2] * lo[2];
                        brush = brush.clip(Face::new(7, n, dist, &material))?;
                    }
                    self.doc.insert(brush);
                }
                Tool::Move => {
                    let mut delta = sub(point, g.start);
                    delta[d] = 0.;
                    self.transform_in_place(delta, [1.; 3], 1, 0.)?;
                }
                Tool::Resize => {
                    let (lo, hi) = self.selection_bounds().ok_or("Select brushes first")?;
                    let mut scale = [1.; 3];
                    scale[a] =
                        ((hi[a] - lo[a] + point[a] - g.start[a]) / (hi[a] - lo[a])).max(0.01);
                    scale[b] =
                        ((hi[b] - lo[b] + point[b] - g.start[b]) / (hi[b] - lo[b])).max(0.01);
                    if let Some((pivot, sign)) = g.handle {
                        scale[a] = ((hi[a] - lo[a] + (point[a] - g.start[a]) * sign[a])
                            / (hi[a] - lo[a]))
                            .max(0.01);
                        scale[b] = ((hi[b] - lo[b] + (point[b] - g.start[b]) * sign[b])
                            / (hi[b] - lo[b]))
                            .max(0.01);
                        for brush in &mut self.doc.brushes {
                            if self.selected.contains(&brush.id) {
                                brush.transform([0.; 3], scale, d, 0., pivot)?;
                            }
                        }
                    } else {
                        self.transform_in_place([0.; 3], scale, d, 0.)?;
                    }
                }
                Tool::Rotate => self.transform_in_place(
                    [0.; 3],
                    [1.; 3],
                    d,
                    ((p.0 - g.start_pixel.0) as f64 / 5.).round() * 5.,
                )?,
                Tool::Clip => {
                    let delta = sub(point, g.start);
                    if dot(delta, delta) < EPS {
                        return Ok(());
                    }
                    let mut n = [0.; 3];
                    n[a] = delta[b];
                    n[b] = -delta[a];
                    if self.clip_flip {
                        n = mul(n, -1.)
                    }
                    let plane = Face::new(0, n, dot(n, g.start), &material);
                    self.preview_clip(&g.before, plane)?;
                }
                Tool::Spawn => {
                    let mut spawn = point;
                    spawn[d] = self.base;
                    if g.view == 0 {
                        spawn[1] = self.base + 1.7;
                    }
                    self.doc.spawn = spawn;
                }
                Tool::Select => {}
            }
            self.doc.accept_from(&g.before)
        })();
        if let Err(e) = result {
            self.doc = g.before;
            if self.tool == Tool::Clip {
                self.clip = None;
            }
            self.status = e;
        } else {
            self.status = format!(
                "{:?}: {:.2} {:.2} {:.2} | release to finish",
                self.tool, point[0], point[1], point[2]
            );
        }
    }
    fn preview_clip(&mut self, before: &Document, mut plane: Face) -> Result<(), String> {
        if self.selected.is_empty() {
            return Err("Select a brush before clipping".into());
        }
        if plane.material.is_empty() {
            plane.material = before.brushes[0].faces[0].material.clone()
        }
        let mut next = before.clone();
        for b in &mut next.brushes {
            if self.selected.contains(&b.id) {
                plane.material = b.faces[0].material.clone();
                *b = b.clip(plane.clone())?;
            }
        }
        next.accept_from(before)?;
        self.doc = next;
        self.clip = Some((before.clone(), plane));
        Ok(())
    }
    pub fn mouse(&mut self, button: MouseButton, pressed: bool, ctrl: bool, textures: &[Texture]) {
        if self
            .gesture
            .as_ref()
            .is_some_and(|g| g.button == MouseButton::Middle)
            && button != MouseButton::Middle
        {
            return;
        }
        if self.model_mouse(button, pressed, textures) {
            return;
        }
        if pressed
            && button == MouseButton::Left
            && self.command.is_none()
            && !self.help
            && !self.palette
        {
            if self.panel_hit(textures) {
                return;
            }
            if self.view_at(self.pointer).is_some() && self.model_click(textures) {
                return;
            }
        }
        if pressed && !(0..self.workspace_size.0 as i32).contains(&self.pointer.0) {
            return;
        }
        if pressed && !(0..self.workspace_size.1 as i32).contains(&self.pointer.1) {
            return;
        }
        if self.command.is_some() || self.help {
            return;
        }
        if self.palette {
            if pressed && button == MouseButton::Left {
                if self.pointer.1 < 64 {
                    self.toolbar(textures);
                    return;
                }
                let items = self.filtered(textures);
                let (columns, rows, cell_width) = self.palette_layout();
                let col = self.pointer.0 / cell_width;
                let row = (self.pointer.1 - 90) / 84;
                if self.pointer.1 >= 90
                    && col >= 0
                    && col < columns as i32
                    && row >= 0
                    && row < rows as i32
                {
                    let idx = self.page * (columns * rows) + (row * columns as i32 + col) as usize;
                    if let Some(i) = items.get(idx) {
                        self.current = *i;
                        self.status =
                            format!("Current: {} | A applies to selection", textures[*i].name);
                    }
                }
            }
            return;
        }
        if !pressed {
            if self.gesture.as_ref().is_some_and(|g| {
                g.button == button && button == MouseButton::Left && self.tool == Tool::Spawn
            }) {
                self.pointer(self.pointer);
            }
            if let Some(g) = self.gesture.take() {
                if g.button != button {
                    self.gesture = Some(g);
                    return;
                }
                if g.vertex.is_some() {
                    self.vertex_finish(g);
                    return;
                }
                if g.perspective.is_some() {
                    self.perspective_finish(g);
                    return;
                }
                if button == MouseButton::Middle {
                    self.model_pointer();
                    self.status = if self.model.sketch.is_some() {
                        "View panned; continue drawing your sketch"
                    } else {
                        "View panned"
                    }
                    .into();
                    return;
                }
                if button == MouseButton::Right {
                    return;
                }
                if self.tool == Tool::Clip {
                    if self.clip.is_some() {
                        self.status =
                            "Clip preview: Enter commits, X flips retained side, Escape cancels"
                                .into();
                    }
                    return;
                }
                if matches!(self.tool, Tool::Box | Tool::Wedge) {
                    if let Some(b) = self.doc.brushes.last_mut() {
                        if self.doc.next_id != g.before.next_id {
                            for f in &mut b.faces {
                                f.material = textures[self.current].name.clone()
                            }
                            self.selected.clear();
                            self.selected.insert(b.id);
                        }
                    }
                }
                self.commit(g.before);
            }
            return;
        }
        if pressed && self.gesture.is_some() {
            return;
        }
        if self.pointer.0 < 0 || self.pointer.1 < 0 {
            return;
        }
        if self.clip.is_some() {
            self.status = "Finish clip with Enter or Escape first".into();
            return;
        }
        if self.pointer.1 < 64 && button == MouseButton::Left {
            self.toolbar(textures);
            return;
        }
        let Some((v, r)) = self.view_at(self.pointer) else {
            return;
        };
        if button == MouseButton::Right && v != 3 {
            return;
        }
        if !matches!(
            button,
            MouseButton::Left | MouseButton::Middle | MouseButton::Right
        ) {
            return;
        }
        if button == MouseButton::Middle {
            if self.model.distance_drag.is_none() {
                self.start_pan(v, r, textures);
            }
            return;
        }
        if self.vertex.mode && button == MouseButton::Left {
            if v == 3 {
                self.vertex_mouse(r, textures);
            }
            return;
        }
        let mut handle = None;
        if button == MouseButton::Left
            && v < 3
            && matches!(self.tool, Tool::Select | Tool::Resize)
            && !ctrl
        {
            if let Some((lo, hi)) = self.selection_bounds() {
                let (a, b, _) = Self::axes(v);
                for x in [lo[a], hi[a]] {
                    for y in [lo[b], hi[b]] {
                        let mut corner = lo;
                        corner[a] = x;
                        corner[b] = y;
                        let pixel = self.screen(corner, v, r);
                        if (pixel.0 - self.pointer.0).abs() <= 5
                            && (pixel.1 - self.pointer.1).abs() <= 5
                        {
                            let mut pivot = mul(add(lo, hi), 0.5);
                            let mut sign = [1.; 3];
                            for i in [a, b] {
                                sign[i] = if corner[i] == lo[i] { -1. } else { 1. };
                                pivot[i] = if sign[i] < 0. { hi[i] } else { lo[i] };
                            }
                            handle = Some((pivot, sign));
                            self.tool = Tool::Resize;
                        }
                    }
                }
            }
        }
        if button == MouseButton::Left && self.tool == Tool::Select {
            self.pick(ctrl);
            return;
        }
        if v == 3
            && button == MouseButton::Left
            && matches!(
                self.tool,
                Tool::Box | Tool::Move | Tool::Resize | Tool::Rotate
            )
        {
            self.perspective_mouse(r, textures);
            return;
        }
        if v == 3 && button != MouseButton::Right {
            return;
        }
        let point = if v < 3 {
            self.world(self.pointer, v, r, true)
        } else {
            [0.; 3]
        };
        self.gesture = Some(Gesture {
            before: self.doc.clone(),
            start: point,
            last: point,
            view: v,
            start_pixel: self.pointer,
            button,
            pan: self.center,
            material: textures[self.current].name.clone(),
            handle,
            vertex: None,
            perspective: None,
        });
    }
    fn toolbar(&mut self, textures: &[Texture]) {
        if self.pointer.1 < 30 {
            match ((self.pointer.0 + 1) * 8 - 1) / self.workspace_size.0 as i32 {
                0 => self.command = Some("new".into()),
                1 => self.command = Some("open ".into()),
                2 => self.save(),
                3 => self.command = Some("saveas ".into()),
                4 => self.help = !self.help,
                5 => self.palette = !self.palette,
                6 => {
                    if self.vertex.mode {
                        self.toggle_vertices();
                    }
                    self.face_mode = !self.face_mode;
                }
                _ => self.command = Some(String::new()),
            }
        } else {
            if self.model.draw_mode {
                self.status =
                    "Draw mode is active: complete the shape and click Done, or Esc to cancel"
                        .into();
                return;
            }
            let count = TOOLBAR_TOOLS.len() as i32;
            let slot = (((self.pointer.0 + 1) * count - 1) / self.workspace_size.0 as i32)
                .clamp(0, count - 1);
            if self.vertex.mode && slot <= 1 {
                if slot == 1 {
                    self.toggle_splice();
                } else if self.vertex.splice {
                    self.toggle_splice();
                }
                return;
            }
            if self.vertex.mode {
                self.toggle_vertices();
            }
            self.cancel();
            self.tool = TOOLBAR_TOOLS[slot as usize].0;
            self.status = format!(
                "{:?} | base {} depth {} | F2 for numeric values",
                self.tool, self.base, self.depth
            );
        }
        let _ = textures;
    }
    pub fn wheel(&mut self, amount: f64) {
        if !amount.is_finite() {
            return;
        }
        if self
            .gesture
            .as_ref()
            .is_some_and(|g| g.button != MouseButton::Right)
            || self.clip.is_some()
            || !amount.is_finite()
        {
            return;
        }
        if self.palette {
            if amount < 0. {
                self.page += 1
            } else {
                self.page = self.page.saturating_sub(1)
            }
            return;
        }
        if let Some((v, _)) = self.view_at(self.pointer) {
            if v < 3 {
                self.zoom[v] = (self.zoom[v] * 1.15f64.powf(amount)).clamp(2., 256.)
            } else {
                let d = self.camera.look_direction();
                self.camera.position = self.camera.position + d * amount as f32;
            }
            self.model_pointer();
        }
    }
    pub fn selection_bounds(&self) -> Option<(V, V)> {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        let mut found = false;
        for b in &self.doc.brushes {
            if self.selected.contains(&b.id) {
                if let Ok((a, c)) = b.bounds() {
                    found = true;
                    for i in 0..3 {
                        lo[i] = lo[i].min(a[i]);
                        hi[i] = hi[i].max(c[i]);
                    }
                }
            }
        }
        found.then_some((lo, hi))
    }
    fn transform_in_place(&mut self, t: V, s: V, axis: usize, angle: f64) -> Result<(), String> {
        let (lo, hi) = self.selection_bounds().ok_or("Select at least one brush")?;
        let pivot = mul(add(lo, hi), 0.5);
        for b in &mut self.doc.brushes {
            if self.selected.contains(&b.id) {
                b.transform(t, s, axis, angle, pivot)?
            }
        }
        Ok(())
    }
    fn apply_faces(&mut self, mut op: impl FnMut(&mut Face)) -> Result<bool, String> {
        let before = self.doc.clone();
        let targets = self.selected_face_targets();
        for b in &mut self.doc.brushes {
            for f in &mut b.faces {
                if if self.face_mode {
                    targets.contains(&(b.id, f.id))
                } else {
                    self.selected.contains(&b.id)
                } {
                    op(f);
                }
            }
        }
        if let Err(e) = self.doc.accept_from(&before) {
            self.doc = before;
            return Err(e);
        }
        Ok(self.commit(before))
    }
    fn filtered(&self, textures: &[Texture]) -> Vec<usize> {
        textures
            .iter()
            .enumerate()
            .filter(|(_, t)| t.name.to_lowercase().contains(&self.filter.to_lowercase()))
            .map(|(i, _)| i)
            .collect()
    }
    pub fn save(&mut self) {
        if self.gesture.is_some()
            || self.clip.is_some()
            || self
                .model
                .sketch
                .as_ref()
                .is_some_and(|s| self.model.draw_mode || !s.closed || self.model.error.is_some())
            || self.model.operation.is_some()
        {
            self.status = "Finish or cancel the edit before saving".into();
            return;
        }
        match self.doc.save(&self.path) {
            Ok(()) => {
                self.saved = Some(self.doc.clone());
                self.migration = false;
                self.confirm = None;
                self.status = format!("Saved {}", self.path.display())
            }
            Err(e) => self.status = e,
        }
    }
    pub fn character(&mut self, c: char) {
        if self.model.field.is_some() {
            return;
        }
        if let Some(s) = &mut self.command {
            if !c.is_control() && s.len() < 512 {
                s.push(c)
            }
        }
    }
    pub fn key(&mut self, key: Key, ctrl: bool, textures: &[Texture]) {
        if key == Key::Escape {
            self.cancel();
            return;
        }
        if self.model.field.is_some() && ctrl && key == Key::A {
            self.model.select_all = true;
            return;
        }
        if ctrl && key == Key::Z {
            self.undo();
            return;
        }
        if ctrl && key == Key::Y {
            self.redo();
            return;
        }
        if self.model_key(key, ctrl, textures) {
            return;
        }
        if self.model.operation.is_some() {
            self.status = "Finish or cancel the modeling preview first".into();
            return;
        }
        if self.model.sketch.is_some()
            && matches!(
                key,
                Key::Delete
                    | Key::V
                    | Key::F
                    | Key::Key1
                    | Key::Key2
                    | Key::Key3
                    | Key::Key4
                    | Key::Key5
                    | Key::Key6
                    | Key::Key7
                    | Key::Key8
            )
        {
            if self.model.draw_mode {
                self.status =
                    "Complete the shape and click Done, or Esc to cancel Draw mode".into();
                return;
            }
            self.cancel_model();
        }
        if self
            .gesture
            .as_ref()
            .is_some_and(|g| g.vertex.is_some() || g.perspective.is_some())
        {
            if matches!(
                key,
                Key::V
                    | Key::S
                    | Key::F
                    | Key::F1
                    | Key::F2
                    | Key::F3
                    | Key::F4
                    | Key::F6
                    | Key::F9
                    | Key::Space
                    | Key::Home
                    | Key::Delete
                    | Key::Key1
                    | Key::Key2
                    | Key::Key3
                    | Key::Key4
                    | Key::Key5
                    | Key::Key6
                    | Key::Key7
                    | Key::Key8
            ) || ctrl
            {
                self.cancel();
            }
        }
        if self.command.is_some() {
            match key {
                Key::Back => {
                    self.command.as_mut().unwrap().pop();
                }
                Key::Return => {
                    let cmd = self.command.take().unwrap();
                    if let Err(e) = self.execute(&cmd, textures) {
                        self.status = e;
                    }
                }
                _ => {}
            }
            return;
        }
        if self.gesture.is_some() {
            self.status = "Finish or cancel the active drag first".into();
            return;
        }
        if key == Key::Return {
            if let Some((before, _)) = self.clip.take() {
                self.commit(before);
                self.status = "Clip committed".into();
            }
            return;
        }
        if key == Key::X && self.clip.is_some() {
            let old_doc = self.doc.clone();
            let (before, mut plane) = self.clip.take().unwrap();
            let old_plane = plane.clone();
            plane.n = mul(plane.n, -1.);
            plane.d = -plane.d;
            self.doc = before.clone();
            match self.preview_clip(&before, plane.clone()) {
                Ok(()) => self.status = "Clip side flipped; Enter commits".into(),
                Err(e) => {
                    self.doc = old_doc;
                    self.clip = Some((before, old_plane));
                    self.status = e
                }
            }
            return;
        }
        if self.clip.is_some() {
            return;
        }
        if self.vertex.mode
            && matches!(
                key,
                Key::Key1
                    | Key::Key2
                    | Key::Key3
                    | Key::Key4
                    | Key::Key5
                    | Key::Key6
                    | Key::Key7
                    | Key::Key8
            )
        {
            self.toggle_vertices();
        }
        match key {
            Key::V => self.toggle_vertices(),
            Key::S if self.vertex.mode && self.alt => self.toggle_splice(),
            Key::F1 => self.help = !self.help,
            Key::F2 => self.command = Some(String::new()),
            Key::F3 => self.palette = !self.palette,
            Key::F5 => self.save(),
            Key::F9 => {
                self.command = Some(format!(
                    "open {}",
                    self.path.file_name().unwrap_or_default().to_string_lossy()
                ))
            }
            Key::Z if ctrl => self.undo(),
            Key::Y if ctrl => self.redo(),
            Key::A if ctrl => self.selected = self.doc.brushes.iter().map(|b| b.id).collect(),
            Key::A if self.alt => {
                let name = textures[self.current].name.clone();
                self.status = match self.apply_faces(|f| f.material = name.clone()) {
                    Ok(true) => "Material applied".into(),
                    Ok(false) => "No material change".into(),
                    Err(e) => e,
                };
            }
            Key::I => {
                if let Some((id, face)) = self.face {
                    if let Some(f) = self
                        .doc
                        .brushes
                        .iter()
                        .find(|b| b.id == id)
                        .and_then(|b| b.faces.iter().find(|f| f.id == face))
                    {
                        self.current = textures
                            .iter()
                            .position(|t| t.name == f.material)
                            .unwrap_or(0);
                        self.status = format!("Picked {}", f.material);
                    }
                }
            }
            Key::Delete => {
                let before = self.doc.clone();
                self.doc.brushes.retain(|b| !self.selected.contains(&b.id));
                self.commit(before);
                self.selected.clear();
                self.face = None;
                self.face_selection.clear();
            }
            Key::D if ctrl => {
                if let Err(e) = self.duplicate() {
                    self.status = e;
                }
            }
            Key::F => {
                if self.vertex.mode {
                    self.toggle_vertices();
                }
                self.face_mode = !self.face_mode;
                self.status = if self.face_mode {
                    "FACE selection: click a face; repeat cycles overlapping brushes"
                } else {
                    "BRUSH selection"
                }
                .into()
            }
            Key::Home => self.frame_selection(),
            Key::F4 => {
                let four = self.maximized.is_some();
                self.set_four_view_layout(four);
            }
            Key::F6 => {
                self.set_model_panel(!self.model_panel);
            }
            Key::Space => self.cycle_views(),
            Key::LBracket => self.snap = self.doc.grid.increment(self.snap / 2.),
            Key::RBracket => self.snap = self.doc.grid.increment(self.snap * 2.),
            Key::Key1 => self.tool = Tool::Select,
            Key::Key2 => self.tool = Tool::Box,
            Key::Key3 => self.tool = Tool::Wedge,
            Key::Key4 => self.tool = Tool::Move,
            Key::Key5 => self.tool = Tool::Resize,
            Key::Key6 => self.tool = Tool::Rotate,
            Key::Key7 => {
                self.tool = Tool::Clip;
                self.status =
                    "Drag a cut line in an ortho view; hidden axis extrudes the plane".into()
            }
            Key::Key8 => self.tool = Tool::Spawn,
            Key::X => {
                self.clear_vertices();
                self.selected.clear();
                self.face = None;
                self.face_selection.clear();
            }
            _ => {}
        }
    }
    pub fn frame_selection(&mut self) {
        let old_selection = self.selected.clone();
        if self.selected.is_empty() {
            self.selected.extend(self.doc.brushes.iter().map(|b| b.id));
        }
        let bounds = self.selection_bounds();
        self.selected = old_selection;
        if let Some((lo, hi)) = bounds {
            self.center = mul(add(lo, hi), 0.5);
            let span = sub(hi, lo);
            for (v, r) in self.views() {
                if v < 3 {
                    let (a, b, _) = Self::axes(v);
                    self.zoom[v] = (r.2 as f64 / (span[a] + 2.))
                        .min(r.3 as f64 / (span[b] + 2.))
                        .clamp(2., 256.)
                }
            }
            self.camera.position = vec(add(self.center, [0., 2., -span[0].max(span[2]).max(4.)]));
            self.camera.yaw = 0.;
            self.camera.pitch = -(2f64 / span[0].max(span[2]).max(4.)).atan() as f32;
            self.status = format!(
                "Bounds: {:.2?} to {:.2?} | F2: move / size / rotate",
                lo, hi
            );
        }
    }
    pub fn execute(&mut self, command: &str, textures: &[Texture]) -> Result<(), String> {
        if self.gesture.is_some()
            || self.clip.is_some()
            || self.model.operation.is_some()
            || self
                .model
                .sketch
                .as_ref()
                .is_some_and(|s| self.model.draw_mode || !s.closed || self.model.error.is_some())
        {
            return Err("Finish or cancel the edit before commands".into());
        }
        let w: Vec<_> = command.split_whitespace().collect();
        if w.is_empty() {
            return Ok(());
        }
        let n = |i: usize| -> Result<f64, String> {
            let x: f64 = w
                .get(i)
                .ok_or("Missing number; F1 lists commands")?
                .parse()
                .map_err(|_| "Expected number")?;
            if !x.is_finite() {
                return Err("Numbers must be finite".into());
            }
            Ok(x)
        };
        let vector = |i| -> Result<V, String> { Ok([n(i)?, n(i + 1)?, n(i + 2)?]) };
        let name = || -> Result<PathBuf, String> {
            let name = *w
                .get(1)
                .ok_or("Type a filename, e.g. open architecture.bbrush")?;
            if w.len() != 2 || name.starts_with('.') || name.contains('/') || name.contains('\\') {
                return Err("Use one filename inside assets/levels".into());
            }
            Ok(PathBuf::from("assets/levels").join(name))
        };
        let before = self.doc.clone();
        let before_selection = self.selected.clone();
        let before_face = self.face;
        let before_faces = self.face_selection.clone();
        let result: Result<(), String> = (|| {
            match w[0] {
                "new" | "demo" | "open" => {
                    if self.dirty() && self.confirm.as_deref() != Some(command) {
                        self.confirm = Some(command.into());
                        return Err(
                            "Unsaved work: save first, or repeat the same command to discard."
                                .into(),
                        );
                    }
                    let (doc, path, saved) = match w[0] {
                        "open" => {
                            let path = name()?;
                            let (doc, legacy) = Document::load(&path, textures)?;
                            let path = if legacy {
                                crate::brush_io::fresh_path(&path.with_extension("bbrush"))?
                            } else {
                                path
                            };
                            (doc, path, !legacy)
                        }
                        "demo" => (
                            crate::brush_io::demonstration(textures),
                            PathBuf::from("assets/levels/architecture.bbrush"),
                            false,
                        ),
                        _ => (
                            Document::empty(),
                            crate::brush_io::fresh_path(std::path::Path::new(
                                "assets/levels/untitled.bbrush",
                            ))?,
                            false,
                        ),
                    };
                    self.model = modeling::Modeling::default();
                    self.doc = doc;
                    self.snap = self.doc.grid.increment(self.snap);
                    self.path = path.clone();
                    self.migration = !self.doc.violations().is_empty()
                        || (saved && crate::brush_io::needs_conversion(&path));
                    self.saved = (saved && !self.migration).then(|| self.doc.clone());
                    self.undo.clear();
                    self.redo.clear();
                    self.selected.clear();
                    self.face = None;
                    self.face_selection.clear();
                    self.changed();
                    self.status = format!(
                        "Document opened. {} migration grid violations; GRID ISSUES selects them",
                        self.doc.violations().len()
                    );
                    return Ok(());
                }
                "save" => {
                    self.save();
                    return Ok(());
                }
                "saveas" => {
                    let path = name()?;
                    self.doc.save(&path)?;
                    self.path = path;
                    self.saved = Some(self.doc.clone());
                    self.migration = false;
                    self.status = "Saved as requested filename".into();
                    return Ok(());
                }
                "search" => {
                    self.filter = w.get(1..).unwrap_or_default().join(" ");
                    self.page = 0;
                    self.palette = true;
                    return Ok(());
                }
                "snap" => {
                    let x = n(1)?;
                    if !(self.doc.grid.spacing..=64.).contains(&x)
                        || ((x / self.doc.grid.spacing).round() - x / self.doc.grid.spacing).abs()
                            > 1e-8
                    {
                        return Err(format!(
                            "Snap must be an integer multiple of the fixed lattice ({}), up to 64",
                            self.doc.grid.spacing
                        ));
                    }
                    self.snap = x;
                    return Ok(());
                }
                "depth" => {
                    let x = n(1)?;
                    if !(0.0625..=512.).contains(&x) {
                        return Err("Depth must be 0.0625..512".into());
                    }
                    self.depth = x;
                    self.base = n(2)?;
                    return Ok(());
                }
                "box" | "wedge" => {
                    let lo = vector(1)?;
                    let hi = vector(4)?;
                    if (0..3).any(|i| hi[i] - lo[i] < 0.001) {
                        return Err("Maximum bounds must exceed minimum bounds".into());
                    }
                    let mut b = Brush::cuboid(0, lo, hi, &textures[self.current].name);
                    if w[0] == "wedge" {
                        let slope = (hi[1] - lo[1]) / (hi[2] - lo[2]);
                        b = b.clip(Face::new(
                            7,
                            [0., 1., -slope],
                            lo[1] - slope * lo[2],
                            &textures[self.current].name,
                        ))?;
                    }
                    b.polygons()?;
                    let id = self.doc.insert(b);
                    self.selected.clear();
                    self.selected.insert(id);
                }
                "move" => self.transform_in_place(vector(1)?, [1.; 3], 1, 0.)?,
                "scale" => self.transform_in_place([0.; 3], vector(1)?, 1, 0.)?,
                "size" => {
                    let (lo, hi) = self.selection_bounds().ok_or("Select a brush")?;
                    let size = vector(1)?;
                    self.transform_in_place(
                        [0.; 3],
                        std::array::from_fn(|i| size[i] / (hi[i] - lo[i])),
                        1,
                        0.,
                    )?
                }
                "rotate" => {
                    let axis = match w.get(1) {
                        Some(&"x") => 0,
                        Some(&"y") => 1,
                        Some(&"z") => 2,
                        _ => return Err("rotate x|y|z degrees".into()),
                    };
                    self.transform_in_place([0.; 3], [1.; 3], axis, n(2)?)?;
                }
                "clip" => {
                    let normal = vector(1)?;
                    if dot(normal, normal) < EPS {
                        return Err("Clip normal cannot be zero".into());
                    }
                    let mut f = Face::new(0, normal, n(4)?, &textures[self.current].name);
                    if w.get(5) == Some(&"+") {
                        f.n = mul(f.n, -1.);
                        f.d = -f.d;
                    }
                    self.preview_clip(&before, f)?;
                    self.status = "Clip preview: Enter commit, X flip, Escape cancel".into();
                    return Ok(());
                }
                "group" => {
                    self.doc.group(
                        w.get(1).ok_or("group token-name")?,
                        self.selected.iter().copied().collect(),
                    )?;
                }
                "ungroup" => {
                    self.doc
                        .groups
                        .retain(|g| !g.members.iter().any(|id| self.selected.contains(id)));
                }
                "class" => {
                    let class = match w.get(1) {
                        Some(&"architecture") => Classification::Architectural,
                        Some(&"prop") => Classification::Prop,
                        _ => return Err("class architecture|prop".into()),
                    };
                    for b in &mut self.doc.brushes {
                        if self.selected.contains(&b.id) {
                            b.class = class;
                        }
                    }
                }
                "spawn" => self.doc.spawn = vector(1)?,
                "uv" => {
                    let mapping = Mapping {
                        offset: [n(1)?, n(2)?],
                        scale: [n(3)?, n(4)?],
                        rotation: n(5)?,
                    };
                    let targets = self.selected_face_targets();
                    for b in &mut self.doc.brushes {
                        for f in &mut b.faces {
                            if if self.face_mode {
                                targets.contains(&(b.id, f.id))
                            } else {
                                self.selected.contains(&b.id)
                            } {
                                f.mapping = mapping.clone();
                            }
                        }
                    }
                }
                "uvreset" => {
                    self.apply_faces(|f| f.mapping = Mapping::default())?;
                    return Ok(());
                }
                "material" => {
                    let text = w.get(1).ok_or("material name.png")?;
                    let index = textures
                        .iter()
                        .position(|t| t.name == *text)
                        .ok_or("Unknown material")?;
                    self.current = index;
                    self.apply_faces(|f| f.material = (*text).into())?;
                    return Ok(());
                }
                _ => return Err("Unknown command; F1 lists commands".into()),
            }
            self.doc.clean_groups();
            self.doc.accept_from(&before)
        })();
        if let Err(e) = result {
            self.doc = before;
            self.selected = before_selection;
            self.face = before_face;
            self.face_selection = before_faces;
            return Err(e);
        } // replacement/file commands already manage history
        if !matches!(
            w[0],
            "new"
                | "open"
                | "demo"
                | "save"
                | "saveas"
                | "search"
                | "snap"
                | "depth"
                | "clip"
                | "uvreset"
                | "material"
        ) {
            self.commit(before);
        }
        self.status = format!("OK: {command}");
        Ok(())
    }
}

mod navigation;
mod perspective;
mod workspace;

mod vertex;

#[cfg(test)]
mod camera_controls_tests;
#[cfg(test)]
mod grid_tests;
#[cfg(test)]
mod resolution_tests;
#[cfg(test)]
mod visibility_tests;

mod actions;
mod drawing_size;
mod drawing_snap;
mod face;
mod grid_visual;
mod workplane;

mod modeling;
#[cfg(test)]
mod modeling_tests;
