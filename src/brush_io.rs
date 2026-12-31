//! V1/V2/V3/V4 grammar: see docs/editor-implementation.md. Bounded versioned brush text; exclusive sibling staging and atomic replacement.
use crate::{brush::*, scene::Texture};
use std::{
    io::{Read, Write},
    path::Path,
};
pub const MAX_BYTES: u64 = 16 * 1024 * 1024;
impl Document {
    pub fn encode(&self) -> Result<String, String> {
        self.validate_authoring()?;
        let mut out = format!(
            "BELLA_BRUSH {}\nnext {}\nspawn {} {} {}\n",
            if self.brushes.iter().any(|b| !b.topology.is_empty()) {
                4
            } else if self.brushes.iter().any(|b| !b.edge_points.is_empty()) {
                3
            } else {
                2
            },
            self.next_id,
            self.spawn[0],
            self.spawn[1],
            self.spawn[2]
        );
        out += &format!(
            "grid {} {} {} {}\nnextgroup {}\n",
            self.grid.origin[0],
            self.grid.origin[1],
            self.grid.origin[2],
            self.grid.spacing,
            self.next_group
        );
        for g in &self.groups {
            out += &format!(
                "group {} {} {}\n",
                g.id,
                g.name,
                g.members
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
        for b in &self.brushes {
            out += &format!(
                "brush {} {}\n",
                b.id,
                if b.class == Classification::Prop {
                    "prop"
                } else {
                    "architecture"
                }
            );
            for f in &b.faces {
                out += &format!(
                    "face {} {} {} {} {} {} {} {} {} {} {}\n",
                    f.id,
                    f.n[0],
                    f.n[1],
                    f.n[2],
                    f.d,
                    f.material,
                    f.mapping.offset[0],
                    f.mapping.offset[1],
                    f.mapping.scale[0],
                    f.mapping.scale[1],
                    f.mapping.rotation
                )
            }
            for t in &b.topology {
                out += &format!(
                    "triangle {}\n",
                    t.iter()
                        .flatten()
                        .map(f64::to_string)
                        .collect::<Vec<_>>()
                        .join(" ")
                );
            }
            for p in &b.edge_points {
                out += &format!("vertex {} {} {}\n", p[0], p[1], p[2]);
            }
            out += "end\n";
        }
        if out.len() as u64 > MAX_BYTES {
            return Err("Encoded map exceeds 16 MiB".into());
        }
        Ok(out)
    }
    pub fn decode(source: &str, textures: &[Texture]) -> Result<(Self, bool), String> {
        if source.len() as u64 > MAX_BYTES {
            return Err("Map exceeds 16 MiB".into());
        }
        if source.lines().next() == Some("BELLA_LEVEL 1") {
            return crate::level::Level::decode(source, textures)
                .map(|l| (Self::from_legacy(&l, textures), true));
        }
        let mut lines = source.lines();
        let header = lines.next();
        let v4 = header == Some("BELLA_BRUSH 4");
        let v3 = v4 || header == Some("BELLA_BRUSH 3");
        let v2 = match header {
            Some("BELLA_BRUSH 1") => false,
            Some("BELLA_BRUSH 2" | "BELLA_BRUSH 3" | "BELLA_BRUSH 4") => true,
            _ => return Err("Expected BELLA_BRUSH 1/2/3/4 or BELLA_LEVEL 1".into()),
        };
        let (mut grid, mut nextgroup) = (false, false);
        let mut doc = Self::empty();
        let (mut next, mut spawn) = (false, false);
        let mut current: Option<Brush> = None;
        for (line_no, line) in lines.enumerate() {
            let words: Vec<_> = line.split_whitespace().collect();
            if words.is_empty() || words[0].starts_with('#') {
                continue;
            }
            let err = || format!("Malformed record at line {}", line_no + 2);
            let number = |i: usize| -> Result<f64, String> {
                words.get(i).ok_or_else(err)?.parse().map_err(|_| err())
            };
            let id = |i: usize| -> Result<u64, String> {
                words.get(i).ok_or_else(err)?.parse().map_err(|_| err())
            };
            match words[0] {
                "grid" if v2 && words.len() == 5 && !grid && current.is_none() => {
                    doc.grid = Grid {
                        origin: [number(1)?, number(2)?, number(3)?],
                        spacing: number(4)?,
                    };
                    grid = true;
                }
                "nextgroup" if v2 && words.len() == 2 && !nextgroup && current.is_none() => {
                    doc.next_group = id(1)?;
                    nextgroup = true;
                }
                "group"
                    if v2
                        && words.len() >= 4
                        && words.len() <= MAX_BRUSHES + 3
                        && doc.groups.len() < MAX_BRUSHES
                        && current.is_none() =>
                {
                    doc.groups.push(Group {
                        id: id(1)?,
                        name: words[2].into(),
                        members: (3..words.len()).map(id).collect::<Result<_, _>>()?,
                    });
                }
                "next" if words.len() == 2 && !next && current.is_none() => {
                    doc.next_id = id(1)?;
                    next = true
                }
                "spawn" if words.len() == 4 && !spawn && current.is_none() => {
                    doc.spawn = [number(1)?, number(2)?, number(3)?];
                    spawn = true
                }
                "brush"
                    if words.len() == (if v2 { 3 } else { 2 })
                        && current.is_none()
                        && doc.brushes.len() < MAX_BRUSHES =>
                {
                    current = Some(Brush {
                        id: id(1)?,
                        class: if !v2 || words[2] == "architecture" {
                            Classification::Architectural
                        } else if words[2] == "prop" {
                            Classification::Prop
                        } else {
                            return Err(err());
                        },
                        faces: vec![],
                        edge_points: vec![],
                        topology: vec![],
                    })
                }
                "face" if words.len() == 12 => {
                    let b = current.as_mut().ok_or_else(err)?;
                    if b.faces.len() >= if v4 { 512 } else { 32 } {
                        return Err(if v4 {
                            "More than 512 faces"
                        } else {
                            "More than 32 planes"
                        }
                        .into());
                    }
                    if !textures.iter().any(|t| t.name == words[6]) {
                        return Err(format!("Unknown material: {}", words[6]));
                    }
                    b.faces.push(Face {
                        id: id(1)?,
                        n: [number(2)?, number(3)?, number(4)?],
                        d: number(5)?,
                        material: words[6].into(),
                        mapping: Mapping {
                            offset: [number(7)?, number(8)?],
                            scale: [number(9)?, number(10)?],
                            rotation: number(11)?,
                        },
                    })
                }
                "triangle" if v4 && words.len() == 10 => {
                    let b = current.as_mut().ok_or_else(err)?;
                    if b.topology.len() >= 512 {
                        return Err("Connected triangle limit exceeded".into());
                    }
                    b.topology.push([
                        [number(1)?, number(2)?, number(3)?],
                        [number(4)?, number(5)?, number(6)?],
                        [number(7)?, number(8)?, number(9)?],
                    ]);
                }
                "vertex" if v3 && words.len() == 4 => {
                    let b = current.as_mut().ok_or_else(err)?;
                    if b.edge_points.len() >= 196 {
                        return Err("Edge vertex limit exceeded".into());
                    }
                    b.edge_points.push([number(1)?, number(2)?, number(3)?]);
                }
                "end" if words.len() == 1 => doc.brushes.push(current.take().ok_or_else(err)?),
                _ => return Err(err()),
            }
        }
        if current.is_some() || !next || !spawn || (v2 && (!grid || !nextgroup)) {
            return Err("Incomplete document".into());
        }
        doc.validate()?;
        if v2 {
            doc.validate_authoring()?;
        }
        Ok((doc, false))
    }
    pub fn load(path: &Path, textures: &[Texture]) -> Result<(Self, bool), String> {
        let file =
            std::fs::File::open(path).map_err(|e| format!("Open {}: {e}", path.display()))?;
        let mut bytes = vec![];
        file.take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err("Map exceeds 16 MiB".into());
        }
        let source = std::str::from_utf8(&bytes).map_err(|_| "Map is not UTF-8")?;
        Self::decode(source, textures)
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let data = self.encode()?;
        if data.len() as u64 > MAX_BYTES {
            return Err("Encoded map exceeds 16 MiB".into());
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let temp = path.with_extension("brush-saving");
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|e| {
                format!(
                    "Cannot stage {}: {e}; inspect any existing staging file",
                    temp.display()
                )
            })?;
        let result = (|| {
            file.write_all(data.as_bytes())?;
            file.sync_all()?;
            std::fs::rename(&temp, path)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        result.map_err(|e: std::io::Error| format!("Save {}: {e}", path.display()))
    }
}
/// Choose a fresh destination for conversion/New; never silently claim an existing file.
pub fn fresh_path(preferred: &Path) -> Result<std::path::PathBuf, String> {
    if !preferred.try_exists().map_err(|e| e.to_string())? {
        return Ok(preferred.to_owned());
    }
    let parent = preferred.parent().unwrap_or(Path::new("."));
    let stem = preferred.file_stem().unwrap_or_default().to_string_lossy();
    let ext = preferred.extension().unwrap_or_default().to_string_lossy();
    for i in 1..10000 {
        let path = parent.join(format!("{stem}-{i}.{ext}"));
        if !path.try_exists().map_err(|e| e.to_string())? {
            return Ok(path);
        }
    }
    Err("No free destination name; use Save As".into())
}
/// Bundled architectural example. Every feature uses ordinary editable brushes.
pub fn demonstration(materials: &[Texture]) -> Document {
    let mut d = Document::empty();
    d.spawn = [0., 1.7, -5.];
    let m = |i: usize| {
        let names = [
            "normal/dark/dark_texture1_text.png",
            "normal/orange/orange_texture1_text.png",
            "normal/green/green_texture1_text.png",
            "normal/blue/blue_texture1_text.png",
        ];
        materials
            .iter()
            .find(|t| t.name == names[i % 4])
            .unwrap_or(&materials[i % materials.len()])
            .name
            .clone()
    };
    let mut box_ = |lo, hi, i| {
        d.insert(Brush::cuboid(0, lo, hi, &m(i)));
    };
    box_([-8., -0.5, -8.], [8., 0., 8.], 0);
    box_([-8., -0.5, 12.], [8., 0., 28.], 0);
    box_([-2., -0.5, 8.], [2., 0., 12.], 2);
    for (z0, z1) in [(-8., 8.), (12., 28.)] {
        box_([-8.5, 0., z0], [-8., 6., z1], 1);
        box_([8., 0., z0], [8.5, 6., z1], 1);
    }
    box_([-8., 0., -8.5], [8., 6., -8.], 1);
    box_([-8., 0., 28.], [8., 6., 28.5], 1);
    for z in [8., 11.5] {
        box_([-8., 0., z], [-2., 6., z + 0.5], 1);
        box_([2., 0., z], [8., 6., z + 0.5], 1);
        box_([-2., 3.5, z], [2., 6., z + 0.5], 2);
    }
    box_([-2.5, 0., 8.], [-2., 4., 12.], 1);
    box_([2., 0., 8.], [2.5, 4., 12.], 1);
    box_([-8., 6., -8.], [8., 6.5, 8.], 3);
    box_([-8., 6., 12.], [8., 6.5, 28.], 3);
    box_([-5., 0., 0.], [-4., 5., 1.], 2);
    box_([-6., 3., 17.], [6., 3.5, 19.], 2);
    box_([-6., 0., 17.], [-5.5, 3., 19.], 1);
    box_([5.5, 0., 17.], [6., 3., 19.], 1);
    for i in 0..8 {
        let h = (i + 1) as f64 * 0.375;
        box_(
            [-6., 0., 12. + i as f64 * 0.625],
            [-4., h, 12. + (i + 1) as f64 * 0.625],
            2,
        );
    }
    drop(box_);
    let ramp = Brush::cuboid(0, [3., 0., 0.], [6., 3., 6.], &m(2));
    let ramp = ramp.clip(Face::new(7, [0., 1., -0.5], 0., &m(2))).unwrap();
    d.insert(ramp);
    let mut angled = Brush::cuboid(0, [-1., 0., 22.], [3., 4., 22.5], &m(1));
    angled
        .transform([0.; 3], [1.; 3], 1, 30., [1., 0., 22.])
        .unwrap();
    d.insert(angled);
    d.brushes[0].faces[3].material = m(3);
    d.brushes[0].faces[3].mapping = Mapping {
        offset: [0.25, 0.5],
        scale: [0.5, 0.5],
        rotation: 30.,
    };
    d
}

/// Header-only detection for visible, unsaved V1 migration state.
pub fn needs_conversion(path: &Path) -> bool {
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut header = [0; 16];
    let Ok(n) = file.read(&mut header) else {
        return false;
    };
    header[..n].starts_with(b"BELLA_BRUSH 1") || header[..n].starts_with(b"BELLA_LEVEL 1")
}
#[cfg(test)]
mod metadata_tests {
    use super::*;
    fn texture() -> Vec<Texture> {
        vec![Texture {
            name: "m".into(),
            image: crate::loader::texture::Texture::from_rgba8("v2-test", 1, 1, vec![0, 0, 0, 255])
                .unwrap(),
        }]
    }
    #[test]
    fn brush_v2_metadata_malformed_roundtrip_and_legacy() {
        let t = texture();
        let mut d = Document::empty();
        let a = d.insert(Brush::cuboid(0, [-1.; 3], [1.; 3], "m"));
        let mut prop = Brush::cuboid(0, [2.; 3], [3.; 3], "m");
        prop.class = Classification::Prop;
        prop.transform([0.; 3], [1.; 3], 1, 30., [2.; 3]).unwrap();
        let b = d.insert(prop);
        d.group("Assembly", vec![a, b]).unwrap();
        let text = d.encode().unwrap();
        assert_eq!(Document::decode(&text, &t).unwrap().0, d);
        assert_eq!(
            Document::decode(&text, &t).unwrap().0.encode().unwrap(),
            text
        );
        for invalid in [
            text.replace("BELLA_BRUSH 2", "BELLA_BRUSH 5"),
            text.replace("grid 0 0 0 0.0625", "grid 0 0 0 NaN"),
            text.replace("grid 0 0 0 0.0625", "grid 0 0 0 0"),
            text.replace("group 1 Assembly 1 2", "group 1 Assembly 1 1"),
            text.replace("group 1 Assembly 1 2", "group 1 Assembly 999"),
            text.replace("group 1 Assembly 1 2", "group 1 Bad/Name 1 2"),
            text.replace("brush 2 prop", "brush 2 architecture"),
            text.replace("nextgroup 2", "nextgroup 1"),
            text.replace("brush 2 prop", "brush 2 unknown"),
            text.replace("nextgroup 2", "nextgroup 2\nnextgroup 2"),
        ] {
            assert!(Document::decode(&invalid, &t).is_err(), "{invalid}");
        }
        // Historical V1 coordinates are never rounded or silently exempted.
        let legacy = text
            .replace("BELLA_BRUSH 2", "BELLA_BRUSH 1")
            .lines()
            .filter(|l| {
                !l.starts_with("grid ") && !l.starts_with("nextgroup ") && !l.starts_with("group ")
            })
            .map(|l| {
                if l.starts_with("brush ") {
                    l.split_whitespace().take(2).collect::<Vec<_>>().join(" ")
                } else {
                    l.into()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let (mut loaded, converted) = Document::decode(&legacy, &t).unwrap();
        assert!(!converted);
        assert_eq!(loaded.brushes[1].faces, d.brushes[1].faces);
        assert_eq!(loaded.violations(), vec![b]);
        assert!(loaded.encode().is_err());
        loaded.brushes[1].class = Classification::Prop;
        loaded.encode().unwrap();
    }
}
