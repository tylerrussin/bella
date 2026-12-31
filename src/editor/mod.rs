//! Grid editing is independent of scene geometry, camera movement, and rasterization.
pub mod ui;

use std::path::PathBuf;
use winit::event::{MouseButton, VirtualKeyCode as Key};

use crate::level::{GRID, Level};
use crate::scene::Texture;
use ui::{ACCENT, BACKGROUND, Canvas, INK, MUTED, PANEL};

const GRID_X: i32 = 16;
const GRID_Y: i32 = 80;
const CELL: i32 = 28;
const PAGE_SIZE: usize = 15;
const GRID_RECT: Rect = Rect(GRID_X, GRID_Y, GRID as i32 * CELL, GRID as i32 * CELL);

#[derive(Clone, Copy)]
pub struct Rect(pub i32, pub i32, pub i32, pub i32);
impl Rect {
    pub fn contains(self, x: i32, y: i32) -> bool {
        x >= self.0 && y >= self.1 && x < self.0 + self.2 && y < self.1 + self.3
    }
    fn draw(self, c: &mut Canvas<'_>, color: [u8; 4]) {
        c.rect(self.0, self.1, self.2, self.3, color);
    }
}
fn toolbar(i: usize) -> Rect {
    Rect(16 + i as i32 * 85, 40, 80, 28)
}
fn palette(i: usize) -> Rect {
    Rect(488 + (i % 5) as i32 * 58, 100 + (i / 5) as i32 * 58, 54, 54)
}
const PREVIOUS: Rect = Rect(488, 282, 130, 26);
const NEXT: Rect = Rect(638, 282, 130, 26);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Floor,
    Wall,
    Erase,
    Spawn,
}

pub struct Editor {
    pub level: Level,
    pub path: PathBuf,
    pub tool: Tool,
    pub selected: usize,
    pub status: String,
    saved: Option<Level>,
    undo: Vec<Level>,
    redo: Vec<Level>,
    stroke: Option<Level>,
    erasing: bool,
    pub rectangle: bool,
    rectangle_start: Option<(usize, usize)>,
    visited: [bool; GRID * GRID],
    last_cell: Option<(usize, usize)>,
    pointer: (i32, i32),
    page: usize,
    load_armed: bool,
    exit_armed: bool,
}

impl Editor {
    pub fn new(level: Level, path: PathBuf, existing: bool) -> Self {
        let saved = existing.then(|| level.clone());
        Self {
            level,
            path,
            tool: Tool::Floor,
            selected: 0,
            status: "READY - PAINT A MAP OR PRESS TAB TO EXPLORE".into(),
            saved,
            undo: Vec::new(),
            redo: Vec::new(),
            stroke: None,
            erasing: false,
            rectangle: false,
            rectangle_start: None,
            visited: [false; GRID * GRID],
            last_cell: None,
            pointer: (-1, -1),
            page: 0,
            load_armed: false,
            exit_armed: false,
        }
    }

    pub fn dirty(&self) -> bool {
        self.saved.as_ref() != Some(&self.level)
    }

    pub fn request_exit(&mut self) -> bool {
        self.finish_stroke();
        if !self.dirty() || self.exit_armed {
            return true;
        }
        self.exit_armed = true;
        self.status = "UNSAVED CHANGES - F5 TO SAVE / ESC OR CLOSE AGAIN TO DISCARD".into();
        false
    }

    pub fn footprint(&self) -> Vec<(usize, usize)> {
        let Some((ax, az)) = self.rectangle_start else {
            return Vec::new();
        };
        let Some((bx, bz)) = self.last_cell else {
            return Vec::new();
        };
        let mut cells = Vec::new();
        for z in az.min(bz)..=az.max(bz) {
            for x in ax.min(bx)..=ax.max(bx) {
                if self.tool != Tool::Wall
                    || x == ax.min(bx)
                    || x == ax.max(bx)
                    || z == az.min(bz)
                    || z == az.max(bz)
                {
                    if self.tool != Tool::Wall || (x, z) != self.level.spawn {
                        cells.push((x, z));
                    }
                }
            }
        }
        cells
    }

    pub fn finish_stroke(&mut self) {
        for (x, z) in self.footprint() {
            self.paint(x, z);
        }
        self.rectangle_start = None;
        if let Some(before) = self.stroke.take() {
            if before != self.level {
                self.remember(before);
            }
        }
        self.last_cell = None;
    }

    fn remember(&mut self, before: Level) {
        self.undo.push(before);
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.load_armed = false;
        self.exit_armed = false;
    }

    pub fn key(&mut self, key: Key, ctrl: bool, textures: &[Texture]) -> bool {
        self.finish_stroke();
        match key {
            Key::R => self.rectangle = !self.rectangle,
            Key::Key1 => self.tool = Tool::Floor,
            Key::Key2 => self.tool = Tool::Wall,
            Key::Key3 => self.tool = Tool::Erase,
            Key::Key4 => self.tool = Tool::Spawn,
            Key::LBracket => {
                self.selected = (self.selected + textures.len() - 1) % textures.len();
                self.page = self.selected / PAGE_SIZE;
            }
            Key::RBracket => {
                self.selected = (self.selected + 1) % textures.len();
                self.page = self.selected / PAGE_SIZE;
            }
            Key::Z if ctrl => {
                if let Some(previous) = self.undo.pop() {
                    self.redo.push(std::mem::replace(&mut self.level, previous));
                    self.status = "UNDO".into();
                    self.load_armed = false;
                    self.exit_armed = false;
                    return true;
                }
            }
            Key::Y if ctrl => {
                if let Some(next) = self.redo.pop() {
                    self.undo.push(std::mem::replace(&mut self.level, next));
                    self.status = "REDO".into();
                    self.load_armed = false;
                    self.exit_armed = false;
                    return true;
                }
            }
            Key::F5 => {
                match self.level.save(&self.path, textures) {
                    Ok(()) => {
                        self.saved = Some(self.level.clone());
                        self.status = format!("SAVED {}", self.path.display());
                    }
                    Err(e) => self.status = format!("SAVE FAILED: {e}"),
                }
                self.load_armed = false;
                self.exit_armed = false;
            }
            Key::F9 => {
                if self.dirty() && !self.load_armed {
                    self.status = "UNSAVED CHANGES - PRESS F9 AGAIN TO RELOAD AND DISCARD".into();
                    self.load_armed = true;
                } else {
                    self.load_armed = false;
                    match Level::load(&self.path, textures) {
                        Ok(level) => {
                            self.level = level;
                            self.saved = Some(self.level.clone());
                            self.undo.clear();
                            self.redo.clear();
                            self.status = format!("LOADED {}", self.path.display());
                            return true;
                        }
                        Err(e) => self.status = format!("LOAD FAILED: {e}"),
                    }
                }
            }
            _ => {}
        }
        false
    }

    pub fn cell_at(x: i32, y: i32) -> Option<(usize, usize)> {
        if !GRID_RECT.contains(x, y) {
            return None;
        }
        Some((
            ((x - GRID_RECT.0) / CELL) as usize,
            ((y - GRID_RECT.1) / CELL) as usize,
        ))
    }

    pub fn pointer(&mut self, x: i32, y: i32) -> bool {
        self.pointer = (x, y);
        if self.stroke.is_none() {
            return false;
        }
        let Some(cell) = Self::cell_at(x, y) else {
            if self.rectangle_start.is_none() {
                self.last_cell = None;
            }
            return false;
        };
        if self.rectangle_start.is_some() {
            self.last_cell = Some(cell);
            return false;
        }
        let before = self.level.clone();
        // Interpolate a fast drag on the grid so a stroke has no event-rate gaps.
        let start = self.last_cell.unwrap_or(cell);
        let (mut x, mut z) = (start.0 as i32, start.1 as i32);
        let (end_x, end_z) = (cell.0 as i32, cell.1 as i32);
        let dx = (end_x - x).abs();
        let dz = -(end_z - z).abs();
        let sx = if x < end_x { 1 } else { -1 };
        let sz = if z < end_z { 1 } else { -1 };
        let mut error = dx + dz;
        loop {
            // Avoid applying erase twice to the last cell of a previous segment.
            if self.last_cell != Some((x as usize, z as usize)) {
                self.paint(x as usize, z as usize);
            }
            if x == end_x && z == end_z {
                break;
            }
            let twice = 2 * error;
            if twice >= dz {
                error += dz;
                x += sx;
            }
            if twice <= dx {
                error += dx;
                z += sz;
            }
        }
        self.last_cell = Some(cell);
        before != self.level
    }

    fn paint(&mut self, x: usize, z: usize) {
        let tool = if self.erasing { Tool::Erase } else { self.tool };
        if tool == Tool::Erase && self.visited[z * GRID + x] {
            return;
        }
        self.visited[z * GRID + x] = true;
        let cell = &mut self.level.cells[z * GRID + x];
        match tool {
            Tool::Floor => cell.floor = Some(self.selected),
            Tool::Wall if (x, z) != self.level.spawn => cell.wall = Some(self.selected),
            Tool::Erase if cell.wall.is_some() => cell.wall = None,
            Tool::Erase if (x, z) != self.level.spawn => cell.floor = None,
            Tool::Spawn if cell.floor.is_some() && cell.wall.is_none() => self.level.spawn = (x, z),
            _ => {
                self.status =
                    "SPAWN NEEDS AN OPEN FLOOR - MOVE IT BEFORE REMOVING ITS FLOOR".into();
                return;
            }
        }
        self.status = "EDITING - F5 SAVE / TAB PREVIEW".into();
        self.load_armed = false;
        self.exit_armed = false;
    }

    pub fn mouse(&mut self, button: MouseButton, pressed: bool, texture_count: usize) -> bool {
        if !matches!(button, MouseButton::Left | MouseButton::Right) {
            return false;
        }
        if !pressed {
            self.finish_stroke();
            return false;
        }
        if self.stroke.is_some() {
            return false;
        }
        let (x, y) = self.pointer;
        if Self::cell_at(x, y).is_some() {
            self.stroke = Some(self.level.clone());
            self.visited.fill(false);
            self.erasing = button == MouseButton::Right;
            if self.rectangle
                && matches!(self.tool, Tool::Floor | Tool::Wall)
                && button == MouseButton::Left
            {
                self.rectangle_start = Self::cell_at(x, y);
                self.last_cell = self.rectangle_start;
                return false;
            }
            return self.pointer(x, y);
        }
        if button != MouseButton::Left {
            return false;
        }
        for i in 0..4 {
            if toolbar(i).contains(x, y) {
                self.tool = [Tool::Floor, Tool::Wall, Tool::Erase, Tool::Spawn][i];
            }
        }
        if toolbar(4).contains(x, y) {
            self.rectangle = !self.rectangle;
        }
        for i in 0..PAGE_SIZE {
            let index = self.page * PAGE_SIZE + i;
            if palette(i).contains(x, y) && index < texture_count {
                self.selected = index;
            }
        }
        if PREVIOUS.contains(x, y) {
            self.page = self.page.saturating_sub(1);
        }
        if NEXT.contains(x, y) {
            self.page = (self.page + 1).min((texture_count - 1) / PAGE_SIZE);
        }

        false
    }

    pub fn click_action(&self) -> Option<Key> {
        [Key::F5, Key::F9, Key::Tab]
            .into_iter()
            .enumerate()
            .find(|(i, _)| toolbar(i + 5).contains(self.pointer.0, self.pointer.1))
            .map(|(_, key)| key)
    }

    pub fn render(&self, frame: &mut [u8], size: (u32, u32), textures: &[Texture]) {
        let mut c = Canvas {
            frame,
            width: size.0,
            height: size.1,
        };
        c.rect(0, 0, size.0 as i32, size.1 as i32, BACKGROUND);
        c.text(16, 16, "BELLA / LEVEL BUILDER", 2, INK);
        let name = self.path.file_name().unwrap_or_default().to_string_lossy();
        c.text(
            488,
            20,
            &name.chars().take(48).collect::<String>(),
            1,
            MUTED,
        );
        for (i, label) in [
            "1 FLOOR", "2 WALL", "3 ERASE", "4 SPAWN", "R RECT", "F5 SAVE", "F9 LOAD", "TAB 3D",
        ]
        .iter()
        .enumerate()
        {
            let active = if i < 4 {
                self.tool == [Tool::Floor, Tool::Wall, Tool::Erase, Tool::Spawn][i]
            } else {
                i == 4 && self.rectangle
            };
            let r = toolbar(i);
            r.draw(&mut c, if active { ACCENT } else { PANEL });
            c.text(
                r.0 + 5,
                r.1 + 10,
                label,
                1,
                if active { BACKGROUND } else { INK },
            );
        }
        for (i, cell) in self.level.cells.iter().enumerate() {
            let x = GRID_RECT.0 + (i % GRID) as i32 * CELL;
            let y = GRID_RECT.1 + (i / GRID) as i32 * CELL;
            c.rect(x, y, CELL - 1, CELL - 1, PANEL);
            if let Some(t) = cell.wall.or(cell.floor) {
                c.texture(x + 2, y + 2, CELL - 5, CELL - 5, &textures[t]);
            }
            if cell.wall.is_some() {
                c.border(x + 1, y + 1, CELL - 3, CELL - 3, ACCENT);
                c.text(x + 10, y + 10, "W", 1, ACCENT);
            }
        }
        for (x, z) in self.footprint() {
            c.border(
                GRID_X + x as i32 * CELL + 2,
                GRID_Y + z as i32 * CELL + 2,
                CELL - 5,
                CELL - 5,
                [80, 230, 180, 255],
            );
        }
        let (x, z) = self.level.spawn;
        c.rect(
            GRID_X + x as i32 * CELL + 8,
            GRID_Y + z as i32 * CELL + 7,
            13,
            15,
            BACKGROUND,
        );
        c.text(
            GRID_X + x as i32 * CELL + 12,
            GRID_Y + z as i32 * CELL + 11,
            "S",
            1,
            [80, 230, 180, 255],
        );
        if let Some((x, z)) = Self::cell_at(self.pointer.0, self.pointer.1) {
            c.border(
                GRID_X + x as i32 * CELL,
                GRID_Y + z as i32 * CELL,
                CELL,
                CELL,
                INK,
            );
        }
        c.text(488, 82, "MATERIALS", 1, INK);
        for (slot, t) in textures
            .iter()
            .enumerate()
            .skip(self.page * PAGE_SIZE)
            .take(PAGE_SIZE)
        {
            let r = palette(slot % PAGE_SIZE);
            c.texture(r.0 + 3, r.1 + 3, r.2 - 6, r.3 - 6, t);
            if slot == self.selected {
                c.border(r.0, r.1, r.2, r.3, ACCENT);
            }
        }
        PREVIOUS.draw(&mut c, PANEL);
        NEXT.draw(&mut c, PANEL);
        c.text(496, 292, "PREVIOUS", 1, INK);
        c.text(646, 292, "NEXT PAGE", 1, INK);
        c.wrapped(488, 322, &textures[self.selected].name, 47, MUTED);
        for (i, line) in [
            "LEFT DRAG PAINT / RIGHT ERASE",
            "R: RECTANGLE / PAINT",
            "FLOOR RECT: FILLED / WALL: OUTLINE",
            "W: WALL / S: SPAWN / WHITE: HOVER",
            "GREEN: RECTANGLE FOOTPRINT",
            "CTRL Z / CTRL Y: UNDO / REDO",
            "TAB: WASD + MOUSE WALKTHROUGH",
            "ESC: RETURN / EXIT EDITOR",
        ]
        .iter()
        .enumerate()
        {
            c.text(488, 380 + i as i32 * 18, line, 1, INK);
        }
        c.text(
            16,
            542,
            if self.dirty() {
                "* UNSAVED CHANGES"
            } else {
                "SAVED"
            },
            1,
            ACCENT,
        );
        c.wrapped(16, 560, &self.status, 125, INK);
    }
}
