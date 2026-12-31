//! Shared document actions for keyboard and visible controls.
use super::*;
impl BrushEditor {
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub(super) fn document_cost(d: &Document) -> usize {
        std::mem::size_of::<Document>()
            + d.brushes
                .iter()
                .map(|b| {
                    std::mem::size_of::<Brush>()
                        + b.edge_points.len() * std::mem::size_of::<V>()
                        + b.topology.len() * std::mem::size_of::<[V; 3]>()
                        + b.faces
                            .iter()
                            .map(|f| std::mem::size_of::<Face>() + f.material.len())
                            .sum::<usize>()
                })
                .sum::<usize>()
            + d.groups
                .iter()
                .map(|g| std::mem::size_of::<Group>() + g.name.len() + g.members.len() * 8)
                .sum::<usize>()
    }
    pub(super) fn trim_history(&mut self) {
        while self.undo.len() > 1
            && (self.undo.len() > 100
                || self.undo.iter().map(Self::document_cost).sum::<usize>() > 64 * 1024 * 1024)
        {
            self.undo.remove(0);
        }
    }
    pub fn undo(&mut self) {
        while self.cancel() {}
        if let Some(d) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.doc, d));
            self.changed();
        }
    }
    pub fn redo(&mut self) {
        while self.cancel() {}
        if let Some(d) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.doc, d));
            self.trim_history();
            self.changed();
        }
    }
    pub fn duplicate(&mut self) -> Result<(), String> {
        let before = self.doc.clone();
        let mut candidate = before.clone();
        let mut ids = std::collections::BTreeMap::new();
        for b in before
            .brushes
            .iter()
            .filter(|b| self.selected.contains(&b.id))
        {
            let mut copy = b.clone();
            copy.transform([self.snap, 0., self.snap], [1.; 3], 1, 0., [0.; 3])?;
            ids.insert(b.id, candidate.insert(copy));
        }
        for g in &before.groups {
            let members: Vec<_> = g
                .members
                .iter()
                .filter_map(|id| ids.get(id).copied())
                .collect();
            if !members.is_empty() {
                candidate.group(&g.name, members)?;
            }
        }
        candidate.accept_from(&before)?;
        self.doc = candidate;
        self.commit(before);
        self.selected = ids.values().copied().collect();
        Ok(())
    }
}
impl BrushEditor {
    pub fn shift_pressed(&self) -> bool {
        self.vertex.shift
    }
    pub fn text_active(&self) -> bool {
        self.command.is_some() || self.model.field.is_some()
    }
    pub fn text(&mut self, c: char, textures: &[Texture]) {
        if !self.model_character(c, textures) {
            self.character(c);
        }
    }
    pub fn host_click(&self) -> Option<Key> {
        if !self.model_panel || self.command.is_some() || self.help || self.palette {
            return None;
        }
        self.panel_buttons()
            .into_iter()
            .find(|(r, _, _, on)| *on && r.contains(self.pointer.0, self.pointer.1))
            .and_then(|(_, a, _, _)| match a {
                modeling::PanelAction::Preview => Some(Key::Tab),
                _ => None,
            })
    }
    pub fn modifiers(&mut self, shift: bool, alt: bool) {
        self.vertex_modifiers(shift);
        self.alt = alt;
        if self.model.draw_mode {
            self.model_pointer();
        }
    }
    pub fn alt_pressed(&self) -> bool {
        self.alt
    }
    pub fn modeling_distance_active(&self) -> bool {
        self.model.operation.is_some()
    }
    pub fn camera_controls_active(&self) -> bool {
        self.views().iter().any(|(v, _)| *v == 3)
            && !self.text_active()
            && !self.help
            && !self.palette
            && self
                .gesture
                .as_ref()
                .is_none_or(|g| g.button == MouseButton::Right && g.view == 3)
            && self.model.distance_drag.is_none()
    }
    pub fn adjust_camera_speed(&mut self, amount: f64) {
        if amount.is_finite() {
            self.camera_speed = (self.camera_speed * 1.2f32.powf(amount as f32)).clamp(0.25, 128.);
            self.status = format!(
                "Camera speed {:.2} | release WASD for wheel zoom",
                self.camera_speed
            );
        }
    }
    pub fn camera_moved(&mut self) {
        self.model_pointer();
    }
    pub fn refresh_model(&mut self, textures: &[Texture]) {
        self.preview_model(textures);
    }
}

impl BrushEditor {
    pub fn set_model_panel(&mut self, visible: bool) {
        if self.model_panel != visible {
            self.interrupt();
            self.model_panel = visible;
        }
    }
    pub(super) fn cycle_views(&mut self) {
        self.maximized = match self.maximized {
            Some(3) => Some(0),
            Some(0) => Some(1),
            Some(1) => Some(2),
            Some(2) => None,
            _ => Some(3),
        };
        let view = self.maximized.map_or("ALL FOUR VIEWS", |v| {
            ["TOP", "FRONT", "SIDE", "PERSPECTIVE"][v]
        });
        self.status = format!("{view} | SPACE: NEXT VIEW | F4: PERSPECTIVE / FOUR VIEWS");
    }
    pub fn set_four_view_layout(&mut self, four: bool) {
        self.interrupt();
        self.maximized = if four { None } else { Some(3) };
    }
}
