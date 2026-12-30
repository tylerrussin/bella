//! Grid editing is independent of scene geometry, camera movement, and rasterization.
pub mod ui;

use std::path::PathBuf;
use winit::event::{MouseButton, VirtualKeyCode as Key};

use crate::level::{GRID, Level};
use crate::scene::Texture;
use ui::{ACCENT, BACKGROUND, Canvas, INK, MUTED, PANEL};

const GRID_X: i32 = 24;
const GRID_Y: i32 = 120;
const CELL: i32 = 32;
const PAGE_SIZE: usize = 18;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool { Floor, Wall, Erase, Spawn }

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
            level, path, tool: Tool::Floor, selected: 0,
            status: "READY - PAINT A MAP OR PRESS TAB TO EXPLORE".into(),
            saved, undo: Vec::new(), redo: Vec::new(), stroke: None,
            erasing: false, last_cell: None, pointer: (-1,-1), page: 0,
            load_armed: false, exit_armed: false,
        }
    }

    pub fn dirty(&self) -> bool { self.saved.as_ref() != Some(&self.level) }

    pub fn request_exit(&mut self) -> bool {
        self.finish_stroke();
        if !self.dirty() || self.exit_armed { return true; }
        self.exit_armed = true;
        self.status = "UNSAVED CHANGES - F5 TO SAVE / ESC OR CLOSE AGAIN TO DISCARD".into();
        false
    }

    pub fn finish_stroke(&mut self) {
        if let Some(before) = self.stroke.take() {
            if before != self.level {
                self.remember(before);
            }
        }
        self.last_cell = None;
    }

    fn remember(&mut self, before: Level) {
        self.undo.push(before);
        if self.undo.len() > 100 { self.undo.remove(0); }
        self.redo.clear();
        self.load_armed = false;
        self.exit_armed = false;
    }

    pub fn key(&mut self, key: Key, ctrl: bool, textures: &[Texture]) -> bool {
        self.finish_stroke();
        match key {
            Key::Key1 => self.tool = Tool::Floor,
            Key::Key2 => self.tool = Tool::Wall,
            Key::Key3 => self.tool = Tool::Erase,
            Key::Key4 => self.tool = Tool::Spawn,
            Key::LBracket => { self.selected = (self.selected + textures.len()-1) % textures.len(); self.page = self.selected / PAGE_SIZE; }
            Key::RBracket => { self.selected = (self.selected + 1) % textures.len(); self.page = self.selected / PAGE_SIZE; }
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
                    Ok(()) => { self.saved = Some(self.level.clone()); self.status = format!("SAVED {}", self.path.display()); }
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
                            self.undo.clear(); self.redo.clear();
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
        let x = x - GRID_X;
        let y = y - GRID_Y;
        if x < 0 || y < 0 || x >= GRID as i32 * CELL || y >= GRID as i32 * CELL { return None; }
        Some(((x / CELL) as usize, (y / CELL) as usize))
    }

    pub fn pointer(&mut self, x: i32, y: i32) -> bool {
        self.pointer = (x,y);
        if self.stroke.is_none() { return false; }
        let Some(cell) = Self::cell_at(x,y) else { self.last_cell = None; return false; };
        let before = self.level.clone();
        // Interpolate a fast drag on the grid so a stroke has no event-rate gaps.
        let start = self.last_cell.unwrap_or(cell);
        let (mut x, mut z) = (start.0 as i32, start.1 as i32);
        let (end_x, end_z) = (cell.0 as i32, cell.1 as i32);
        let dx = (end_x-x).abs(); let dz = -(end_z-z).abs();
        let sx = if x < end_x { 1 } else { -1 };
        let sz = if z < end_z { 1 } else { -1 };
        let mut error = dx+dz;
        loop {
            // Avoid applying erase twice to the last cell of a previous segment.
            if self.last_cell != Some((x as usize,z as usize)) { self.paint(x as usize,z as usize); }
            if x == end_x && z == end_z { break; }
            let twice = 2*error;
            if twice >= dz { error += dz; x += sx; }
            if twice <= dx { error += dx; z += sz; }
        }
        self.last_cell = Some(cell);
        before != self.level
    }

    fn paint(&mut self, x: usize, z: usize) {
        let tool = if self.erasing { Tool::Erase } else { self.tool };
        let cell = &mut self.level.cells[z*GRID+x];
        match tool {
            Tool::Floor => cell.floor = Some(self.selected),
            Tool::Wall if (x,z) != self.level.spawn => cell.wall = Some(self.selected),
            Tool::Erase if cell.wall.is_some() => cell.wall = None,
            Tool::Erase if (x,z) != self.level.spawn => cell.floor = None,
            Tool::Spawn if cell.floor.is_some() && cell.wall.is_none() => self.level.spawn = (x,z),
            _ => { self.status = "SPAWN NEEDS AN OPEN FLOOR - MOVE IT BEFORE REMOVING ITS FLOOR".into(); return; }
        }
        self.status = "EDITING - F5 SAVE / TAB PREVIEW".into();
        self.load_armed = false;
        self.exit_armed = false;
    }

    pub fn mouse(&mut self, button: MouseButton, pressed: bool, texture_count: usize) -> bool {
        if !matches!(button, MouseButton::Left | MouseButton::Right) { return false; }
        if !pressed { self.finish_stroke(); return false; }
        if self.stroke.is_some() { return false; }
        let (x,y) = self.pointer;
        if Self::cell_at(x,y).is_some() {
            self.stroke = Some(self.level.clone());
            self.erasing = button == MouseButton::Right;
            return self.pointer(x,y);
        }
        if button != MouseButton::Left { return false; }
        if (64..100).contains(&y) && (24..528).contains(&x) {
            let index = (x-24)/128;
            self.tool = [Tool::Floor,Tool::Wall,Tool::Erase,Tool::Spawn][index as usize];
        }
        if (152..344).contains(&y) && (568..952).contains(&x) {
            let index = self.page*PAGE_SIZE + ((y-152)/64) as usize*6 + ((x-568)/64) as usize;
            if index < texture_count { self.selected = index; }
        }
        if (360..394).contains(&y) {
            if (568..736).contains(&x) { self.page = self.page.saturating_sub(1); }
            if (784..952).contains(&x) { self.page = (self.page+1).min((texture_count-1)/PAGE_SIZE); }
        }
        false
    }

    pub fn render(&self, frame: &mut [u8], size: (u32,u32), textures: &[Texture]) {
        let mut c = Canvas { frame, width:size.0, height:size.1 };
        c.rect(0,0,size.0 as i32,size.1 as i32,BACKGROUND);
        c.text(24,24,"BELLA / LEVEL EDITOR",2,INK);
        c.text(568,28,"16 X 16 GRID / 2 UNITS PER TILE",1,MUTED);
        for (i,(tool,label)) in [(Tool::Floor,"1 FLOOR"),(Tool::Wall,"2 WALL"),(Tool::Erase,"3 ERASE"),(Tool::Spawn,"4 SPAWN")].iter().enumerate() {
            let x = 24+i as i32*128;
            c.rect(x,64,120,36,if self.tool == *tool {ACCENT} else {PANEL});
            c.text(x+10,78,label,1,if self.tool == *tool {BACKGROUND} else {INK});
        }
        for (i,cell) in self.level.cells.iter().enumerate() {
            let x = GRID_X+(i%GRID) as i32*CELL;
            let y = GRID_Y+(i/GRID) as i32*CELL;
            c.rect(x,y,CELL-1,CELL-1,PANEL);
            if let Some(texture) = cell.floor { c.texture(x+1,y+1,CELL-3,CELL-3,&textures[texture]); }
            if let Some(texture) = cell.wall {
                c.texture(x+1,y+1,CELL-3,CELL-3,&textures[texture]);
                c.border(x+1,y+1,CELL-3,CELL-3,ACCENT);
            }
        }
        let (sx,sz) = self.level.spawn;
        c.rect(GRID_X+sx as i32*CELL+9,GRID_Y+sz as i32*CELL+9,14,14,BACKGROUND);
        c.text(GRID_X+sx as i32*CELL+13,GRID_Y+sz as i32*CELL+12,"S",1,ACCENT);
        if let Some((x,z)) = Self::cell_at(self.pointer.0,self.pointer.1) {
            c.border(GRID_X+x as i32*CELL,GRID_Y+z as i32*CELL,CELL,CELL,INK);
        }
        c.text(568,120,"TEXTURES - CLICK TO SELECT",1,INK);
        for (slot,texture) in textures.iter().enumerate().skip(self.page*PAGE_SIZE).take(PAGE_SIZE) {
            let local = slot%PAGE_SIZE;
            let x = 568+(local%6) as i32*64;
            let y = 152+(local/6) as i32*64;
            c.texture(x+3,y+3,54,54,texture);
            if slot == self.selected { c.border(x,y,60,60,ACCENT); }
        }
        c.rect(568,360,168,34,PANEL); c.rect(784,360,168,34,PANEL);
        c.text(580,373,"[ PREVIOUS PAGE",1,INK); c.text(796,373,"NEXT PAGE ]",1,INK);
        c.text(746,373,&format!("{}",self.page+1),1,ACCENT);
        c.wrapped(568,408,&textures[self.selected].name,64,MUTED);
        for (i,line) in ["LEFT DRAG: PAINT / RIGHT DRAG: ERASE",
            "WALLS: ORANGE OUTLINE / SPAWN: S",
            "ERASE WALL FIRST, THEN FLOOR",
            "[ / ]: PREVIOUS / NEXT TEXTURE",
            "CTRL Z / CTRL Y: UNDO / REDO",
            "F5: SAVE MAP / F9: RELOAD MAP",
            "TAB: WALK THROUGH WITH WASD + MOUSE",
            "ESC: EXIT / PREVIEW RETURNS TO EDITOR"].iter().enumerate() {
            c.text(568,464+i as i32*20,line,1,INK);
        }
        c.text(24,648,if self.dirty() {"* UNSAVED CHANGES"} else {"SAVED"},1,ACCENT);
        c.wrapped(24,672,&self.status,154,INK);
    }
}
