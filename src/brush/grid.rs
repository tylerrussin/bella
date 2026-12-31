//! Fixed authoring lattice; never round a finished solid to make it valid.
use super::*;
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub origin: V,
    pub spacing: f64,
}
impl Default for Grid {
    fn default() -> Self {
        Self {
            origin: [0.; 3],
            spacing: 0.0625,
        }
    }
}
impl Grid {
    pub fn validate(&self) -> Result<(), String> {
        if !self.spacing.is_finite()
            || self.spacing < 0.0625
            || self.spacing > 64.
            || self
                .origin
                .iter()
                .any(|x| !x.is_finite() || x.abs() > LIMIT)
        {
            return Err("Invalid fixed lattice".into());
        }
        Ok(())
    }
    pub fn increment(&self, requested: f64) -> f64 {
        (requested / self.spacing)
            .round()
            .clamp(1., (64. / self.spacing).floor())
            * self.spacing
    }
    /// Absolute placement uses the document origin; translations use zero-based deltas.
    pub fn snap_coordinate(&self, value: f64, axis: usize, requested: f64) -> f64 {
        self.origin[axis] + self.snap_delta(value - self.origin[axis], requested)
    }
    pub fn snap_delta(&self, value: f64, requested: f64) -> f64 {
        let step = self.increment(requested);
        (value / step).round() * step
    }
    /// Coarser display lines remain whole multiples of the active snap increment.
    pub fn display_increment(&self, requested: f64, minimum: f64) -> f64 {
        let step = self.increment(requested);
        step * 2f64.powf((minimum / step).log2().ceil().max(0.))
    }
    pub fn contains(&self, p: V) -> bool {
        p.iter().enumerate().all(|(i, x)| {
            let q = (x - self.origin[i]) / self.spacing;
            q.is_finite() && (q - q.round()).abs() * self.spacing <= 1e-7
        })
    }
    pub fn brush(&self, b: &Brush) -> Result<(), String> {
        if b.class == Classification::Prop {
            b.polygons()?;
            return Ok(());
        }
        if b.corners()?.iter().all(|c| self.contains(c.point)) {
            Ok(())
        } else {
            Err(format!(
                "Brush {}: No grid-compatible result at this value",
                b.id
            ))
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Classification {
    Architectural,
    Prop,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub id: u64,
    pub name: String,
    pub members: Vec<u64>,
}
impl Document {
    pub fn violations(&self) -> Vec<u64> {
        self.brushes
            .iter()
            .filter(|b| self.grid.brush(b).is_err())
            .map(|b| b.id)
            .collect()
    }
    pub fn validate_authoring(&self) -> Result<(), String> {
        self.validate()?;
        let v = self.violations();
        if v.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "Migration: off-grid architecture {:?}; repair or explicitly classify actual props",
                v
            ))
        }
    }
    pub fn accept_from(&self, before: &Document) -> Result<(), String> {
        self.validate()?;
        if self.grid != before.grid {
            return Err("Changing the fixed lattice requires migration".into());
        }
        for b in &self.brushes {
            if before.brushes.iter().find(|a| a.id == b.id) != Some(b) {
                self.grid.brush(b)?;
            }
        }
        Ok(())
    }
    pub fn clean_groups(&mut self) {
        for g in &mut self.groups {
            g.members
                .retain(|id| self.brushes.iter().any(|b| b.id == *id));
        }
        self.groups.retain(|g| !g.members.is_empty());
    }
    pub fn group(&mut self, name: &str, members: Vec<u64>) -> Result<(), String> {
        if members.is_empty() {
            return Err("Select members first".into());
        }
        if self
            .groups
            .iter()
            .any(|g| g.members.iter().any(|id| members.contains(id)))
        {
            return Err("Ungroup existing members first".into());
        }
        let id = self.next_group;
        self.next_group = id.checked_add(1).ok_or("Group identity exhausted")?;
        self.groups.push(Group {
            id,
            name: name.into(),
            members,
        });
        self.validate()
    }
    pub fn validate_metadata(&self) -> Result<(), String> {
        self.grid.validate()?;
        if self.next_group == 0 || self.groups.len() > MAX_BRUSHES {
            return Err("Invalid group allocator/count".into());
        }
        let mut ids = std::collections::BTreeSet::new();
        let mut members = std::collections::BTreeSet::new();
        for g in &self.groups {
            if g.id == 0
                || g.id >= self.next_group
                || !ids.insert(g.id)
                || g.name.is_empty()
                || g.name.len() > 80
                || !g
                    .name
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
                || g.members.is_empty()
                || g.members.len() > MAX_BRUSHES
            {
                return Err("Invalid group identity/name/count".into());
            }
            for id in &g.members {
                if !members.insert(*id) || !self.brushes.iter().any(|b| b.id == *id) {
                    return Err("Duplicate/dangling group membership".into());
                }
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brush_grid_strict_bounds_slopes_and_props() {
        let g = Grid::default();
        assert!(g.contains([-4096., 0.0625, 4096.]));
        assert!(!g.contains([0.000001, 0., 0.]));
        assert!(g.contains([0.00000001, 0., 0.]));
        let b = Brush::cuboid(1, [0.; 3], [1.; 3], "m");
        g.brush(&b).unwrap();
        let mut p = b.clone();
        p.transform([0.; 3], [1.; 3], 1, 30., [0.; 3]).unwrap();
        assert!(g.brush(&p).is_err());
        p.class = Classification::Prop;
        g.brush(&p).unwrap();
        let slope = b.clip(Face::new(7, [0., 1., -1.], 0., "m")).unwrap();
        g.brush(&slope).unwrap();
    }
    #[test]
    fn brush_grid_legacy_repair_is_local() {
        let mut d = Document::empty();
        d.insert(Brush::cuboid(0, [0.; 3], [1.1; 3], "m"));
        let before = d.clone();
        d.insert(Brush::cuboid(0, [2.; 3], [3.; 3], "m"));
        d.accept_from(&before).unwrap();
        assert!(d.validate_authoring().is_err());
        d.brushes[0].class = Classification::Prop;
        d.validate_authoring().unwrap();
    }
}
