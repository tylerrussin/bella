//! A grouped face is the union of its same-facing coplanar member faces.
use super::*;

#[derive(Default)]
pub(super) struct OutlineCache {
    entries: Vec<((u64, u64), bool, Vec<(V, V)>)>,
}
impl OutlineCache {
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}
impl BrushEditor {
    pub(super) fn face_targets(&self, doc: &Document, anchor: (u64, u64)) -> BTreeSet<(u64, u64)> {
        let Some(source) = doc
            .brushes
            .iter()
            .find(|b| b.id == anchor.0)
            .and_then(|b| b.faces.iter().find(|f| f.id == anchor.1))
        else {
            return BTreeSet::new();
        };
        let group = (!self.member_mode)
            .then(|| doc.groups.iter().find(|g| g.members.contains(&anchor.0)))
            .flatten();
        let Some(group) = group else {
            return BTreeSet::from([anchor]);
        };
        let members: BTreeSet<_> = group.members.iter().copied().collect();
        doc.brushes
            .iter()
            .filter(|b| members.contains(&b.id))
            .flat_map(|b| {
                b.faces
                    .iter()
                    .filter(|f| dot(f.n, source.n) > 1. - 1e-10 && (f.d - source.d).abs() < 1e-7)
                    .map(move |f| (b.id, f.id))
            })
            .collect()
    }
    pub(super) fn face_anchors(&self) -> BTreeSet<(u64, u64)> {
        match self.face {
            Some(active) if self.face_selection.contains(&active) => self.face_selection.clone(),
            Some(active) => BTreeSet::from([active]),
            None => BTreeSet::new(),
        }
    }
    pub(super) fn selected_face_targets(&self) -> BTreeSet<(u64, u64)> {
        self.face_anchors()
            .into_iter()
            .flat_map(|a| self.face_targets(&self.doc, a))
            .collect()
    }
    pub(super) fn pick_face(&mut self, anchor: (u64, u64), additive: bool) {
        if self.model.operation.is_none() {
            self.cancel_model();
        }
        let key = self.face_targets(&self.doc, anchor).first().copied();
        let mut faces = if additive {
            self.face_anchors()
        } else {
            BTreeSet::new()
        };
        let existing = faces
            .iter()
            .copied()
            .find(|a| self.face_targets(&self.doc, *a).first().copied() == key);
        if let Some(existing) = existing {
            faces.remove(&existing);
        } else {
            faces.insert(anchor);
        }
        self.face = if faces.contains(&anchor) {
            Some(anchor)
        } else {
            faces.last().copied()
        };
        self.face_selection = faces;
        self.selected.clear();
        for (id, _) in &self.face_selection {
            if let Some(group) = self
                .doc
                .groups
                .iter()
                .find(|g| !self.member_mode && g.members.contains(id))
            {
                self.selected.extend(&group.members);
            } else {
                self.selected.insert(*id);
            }
        }
        self.status = format!(
            "{} faces selected; Shift-click adds/removes. Extrude, Cut or Push/Pull uses each face's normal",
            self.selected_face_targets().len()
        );
    }
    pub(super) fn face_regions(&self, targets: &BTreeSet<(u64, u64)>) -> Vec<Vec<V>> {
        let cached = self.cache_doc.as_ref() == Some(&self.doc);
        let members: BTreeSet<_> = targets.iter().map(|(id, _)| *id).collect();
        self.doc
            .brushes
            .iter()
            .enumerate()
            .filter(|(_, b)| members.contains(&b.id))
            .flat_map(|(i, b)| {
                let polygons = if cached {
                    self.polygons[i].clone()
                } else {
                    b.polygons().unwrap_or_default()
                };
                polygons
                    .into_iter()
                    .filter(|p| targets.contains(&(b.id, b.faces[p.face].id)))
                    .map(|p| p.points)
                    .collect::<Vec<_>>()
            })
            .collect()
    }
    pub(super) fn face_outline(&self, anchor: (u64, u64)) -> Vec<(V, V)> {
        let targets = self.face_targets(&self.doc, anchor);
        let Some(&key) = targets.first() else {
            return vec![];
        };
        if let Some((_, _, edges)) = self
            .face_outlines
            .borrow()
            .entries
            .iter()
            .find(|(a, m, _)| *a == key && *m == self.member_mode)
        {
            return edges.clone();
        }
        let Some(n) = self
            .doc
            .brushes
            .iter()
            .find(|b| b.id == anchor.0)
            .and_then(|b| b.faces.iter().find(|f| f.id == anchor.1))
            .map(|f| f.n)
        else {
            return vec![];
        };
        let edges = union_outline(&self.face_regions(&targets), n);
        let mut cache = self.face_outlines.borrow_mut();
        if cache.entries.len() >= 128 {
            cache.entries.remove(0);
        }
        cache.entries.push((key, self.member_mode, edges.clone()));
        edges
    }
}

/// Split boundary candidates at crossings and T junctions, then keep only edges
/// with covered area on one side. This retains holes and disconnected islands.
pub(super) fn union_outline(regions: &[Vec<V>], n: V) -> Vec<(V, V)> {
    if regions.len() == 1 {
        let p = &regions[0];
        return (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).collect();
    }
    let edges: Vec<_> = regions
        .iter()
        .flat_map(|p| (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])))
        .collect();
    let inside = |point: V| {
        regions.iter().any(|p| {
            (0..p.len())
                .all(|i| dot(cross(sub(p[(i + 1) % p.len()], p[i]), sub(point, p[i])), n) >= -1e-10)
        })
    };
    let mut result: Vec<(V, V)> = vec![];
    for &(a, b) in &edges {
        let r = sub(b, a);
        let len2 = dot(r, r);
        if len2 < 1e-14 {
            continue;
        }
        let mut splits = vec![0., 1.];
        for &(c, d) in &edges {
            let s = sub(d, c);
            let denom = dot(cross(r, s), n);
            if denom.abs() > 1e-12 {
                let t = dot(cross(sub(c, a), s), n) / denom;
                let u = dot(cross(sub(c, a), r), n) / denom;
                if (-1e-9..=1. + 1e-9).contains(&t) && (-1e-9..=1. + 1e-9).contains(&u) {
                    splits.push(t.clamp(0., 1.));
                }
            } else if dot(cross(r, sub(c, a)), n).abs() < 1e-9 {
                for point in [c, d] {
                    let t = dot(sub(point, a), r) / len2;
                    if t > 0. && t < 1. {
                        splits.push(t);
                    }
                }
            }
        }
        splits.sort_by(f64::total_cmp);
        splits.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        let side = mul(unit(cross(n, r)), 1e-6);
        for pair in splits.windows(2) {
            let p = add(a, mul(r, pair[0]));
            let q = add(a, mul(r, pair[1]));
            let center = mul(add(p, q), 0.5);
            if inside(add(center, side)) == inside(sub(center, side)) {
                continue;
            }
            let same = |a: V, b: V| dot(sub(a, b), sub(a, b)) < 1e-14;
            if !result
                .iter()
                .any(|(x, y)| (same(p, *x) && same(q, *y)) || (same(p, *y) && same(q, *x)))
            {
                result.push((p, q));
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use modeling::PanelAction as A;
    fn textures() -> Vec<Texture> {
        (0..2)
            .map(|i| Texture {
                name: format!("m{i}"),
                image: crate::loader::texture::Texture::from_rgba8(
                    "face-test",
                    1,
                    1,
                    vec![120, 150, 180, 255],
                )
                .unwrap(),
            })
            .collect()
    }
    fn grouped() -> BrushEditor {
        let mut doc = Document::empty();
        for (lo, hi) in [
            ([0., 0., 0.], [1., 1., 1.]),
            ([1., 0., 0.], [2., 1., 1.]),
            ([3., 0., 0.], [4., 1., 1.]),
            ([0., 0., 2.], [1., 1., 3.]),
            ([5., 0., 0.], [6., 1., 1.]),
        ] {
            doc.insert(Brush::cuboid(0, lo, hi, "m0"));
        }
        doc.group("Combined", vec![1, 2, 3, 4]).unwrap();
        let mut e = BrushEditor::new(doc, "/tmp/bella-group-face-unused.bbrush".into(), true);
        e.selected = BTreeSet::from([1, 2, 3, 4]);
        e.face = Some((1, 5));
        e
    }
    fn perimeter(edges: &[(V, V)]) -> f64 {
        edges
            .iter()
            .map(|(a, b)| dot(sub(*a, *b), sub(*a, *b)).sqrt())
            .sum()
    }
    fn rect(x: f64, y: f64, w: f64, h: f64) -> Vec<V> {
        vec![
            [x, y, 0.],
            [x + w, y, 0.],
            [x + w, y + h, 0.],
            [x, y + h, 0.],
        ]
    }
    #[test]
    fn grouped_face_union_removes_seams_retains_holes_gaps_and_overlaps() {
        let n = [0., 0., 1.];
        let adjacent = union_outline(&[rect(0., 0., 1., 1.), rect(1., 0., 1., 1.)], n);
        assert!((perimeter(&adjacent) - 6.).abs() < 1e-7);
        assert!(!adjacent.iter().any(|(a, b)| a[0] == 1. && b[0] == 1.));
        let ring = union_outline(
            &[
                rect(0., 0., 3., 1.),
                rect(0., 2., 3., 1.),
                rect(0., 1., 1., 1.),
                rect(2., 1., 1., 1.),
            ],
            n,
        );
        assert!((perimeter(&ring) - 16.).abs() < 1e-7);
        let overlap = union_outline(&[rect(0., 0., 2., 2.), rect(1., 1., 2., 2.)], n);
        assert!((perimeter(&overlap) - 12.).abs() < 1e-7);
        let islands = union_outline(&[rect(0., 0., 1., 1.), rect(2., 0., 1., 1.)], n);
        assert!((perimeter(&islands) - 8.).abs() < 1e-7);
        let t_junction = union_outline(&[rect(0., 0., 2., 1.), rect(0.5, 1., 1., 1.)], n);
        assert!((perimeter(&t_junction) - 8.).abs() < 1e-7);
    }
    #[test]
    fn grouped_face_selection_and_plane_cover_same_facing_coplanar_members_only() {
        let t = textures();
        let mut e = grouped();
        assert_eq!(
            e.selected_face_targets(),
            BTreeSet::from([(1, 5), (2, 5), (3, 5)])
        );
        assert!((perimeter(&e.face_outline((1, 5))) - 10.).abs() < 1e-7);
        e.panel_action(A::FacePlane, &t).unwrap();
        let plane = e.model.plane.as_ref().unwrap();
        assert_eq!(plane.regions.len(), 3);
        assert!(
            plane
                .candidates(&e.doc.grid, [3.5, 0.5, 0.], 0.25, 0.01, true)
                .len()
                == 1
        );
        assert!(
            plane
                .candidates(&e.doc.grid, [2.5, 0.5, 0.], 0.25, 0.01, true)
                .is_empty()
        );
        let origin = plane.origin;
        e.face = Some((3, 5));
        e.panel_action(A::FacePlane, &t).unwrap();
        assert_eq!(e.model.plane.as_ref().unwrap().source, Some((1, 5)));
        assert_eq!(e.model.plane.as_ref().unwrap().origin, origin);
        e.member_mode = true;
        assert_eq!(e.selected_face_targets(), BTreeSet::from([(3, 5)]));
        assert!((perimeter(&e.face_outline((3, 5))) - 4.).abs() < 1e-7);
        // Face mode picks the group as well; Member remains the individual opt-out.
        e.member_mode = false;
        e.face_mode = true;
        e.maximized = Some(3);
        e.camera = Camera::new(vec([0.5, 0.5, -5.]));
        let r = e.views()[0].1;
        e.pointer(e.project([0.5, 0.5, 0.], r).unwrap());
        e.pick(false);
        assert_eq!(e.selected, BTreeSet::from([1, 2, 3, 4]));
    }
    #[test]
    fn grouped_push_pull_is_frozen_atomic_and_member_mode_stays_individual() {
        let t = textures();
        let mut e = grouped();
        let before = e.doc.clone();
        e.panel_action(A::PushPull, &t).unwrap();
        assert_eq!(e.model.operation.as_ref().unwrap().faces.len(), 3);
        for id in [1, 2, 3] {
            assert_eq!(e.doc.brushes[(id - 1) as usize].bounds().unwrap().0[2], -1.);
        }
        assert_eq!(e.doc.brushes[3], before.brushes[3]);
        assert_eq!(e.doc.brushes[4], before.brushes[4]);
        let preview = e.doc.clone();
        // Changing selection mode during a preview must not change its frozen targets.
        e.member_mode = true;
        e.preview_model(&t);
        assert_eq!(e.doc, preview);
        e.model.fields[0] = "-1".into();
        assert!(e.apply_model(&t).is_err());
        assert_eq!(e.doc, before);
        e.model.fields[0] = "0.5".into();
        e.apply_model(&t).unwrap();
        assert_eq!(e.undo.len(), 1);
        let after = e.doc.clone();
        e.undo();
        assert_eq!(e.doc, before);
        e.redo();
        assert_eq!(e.doc, after);
        e.face = Some((1, 5));
        e.panel_action(A::PushPull, &t).unwrap();
        assert_eq!(
            e.model.operation.as_ref().unwrap().faces,
            BTreeSet::from([(1, 5)])
        );
        assert_eq!(e.doc.brushes[1], after.brushes[1]);
        e.cancel_model();
        assert_eq!(e.doc, after);
    }
    #[test]
    fn grouped_face_material_and_uv_updates_do_not_touch_other_planes() {
        let mut e = grouped();
        e.face_mode = true;
        e.apply_faces(|f| f.material = "m1".into()).unwrap();
        e.execute("uv 1 2 1 1 45", &textures()).unwrap();
        for brush in &e.doc.brushes {
            for f in &brush.faces {
                let target = [1, 2, 3].contains(&brush.id) && f.id == 5;
                assert_eq!(f.material, if target { "m1" } else { "m0" });
                assert_eq!(f.mapping.rotation, if target { 45. } else { 0. });
            }
        }
        e.member_mode = true;
        e.apply_faces(|f| f.mapping.rotation = 90.).unwrap();
        assert_eq!(e.doc.brushes[0].faces[4].mapping.rotation, 90.);
        assert_eq!(e.doc.brushes[1].faces[4].mapping.rotation, 45.);
    }
    #[test]
    fn grouped_connected_coplanar_triangles_move_together_without_losing_vertices() {
        let t = textures();
        let b = Brush::cuboid(0, [0.; 3], [2.; 3], "m0")
            .splice_edge([1., 2., 0.])
            .unwrap();
        let index = b
            .corners()
            .unwrap()
            .iter()
            .position(|c| c.point == [2., 2., 0.])
            .unwrap();
        let b = b.move_corners(&[index], [0., 0.5, 0.]).unwrap();
        assert!(!b.topology.is_empty());
        let anchor = b
            .faces
            .iter()
            .find(|f| dot(f.n, [0., 0., -1.]) > 1. - 1e-10 && f.d.abs() < 1e-7)
            .unwrap()
            .id;
        let original = b.corners().unwrap();
        let mut doc = Document::empty();
        doc.insert(b);
        doc.insert(Brush::cuboid(0, [3., 0., 0.], [4., 2., 2.], "m0"));
        doc.group("Connected", vec![1, 2]).unwrap();
        let mut e = BrushEditor::new(doc, "unused".into(), true);
        e.face = Some((1, anchor));
        e.selected = BTreeSet::from([1, 2]);
        e.panel_action(A::PushPull, &t).unwrap();
        e.model.fields[0] = "0.25".into();
        e.apply_model(&t).unwrap();
        let corners = e.doc.brushes[0].corners().unwrap();
        for c in original {
            let expected = if c.point[2].abs() < 1e-7 {
                add(c.point, [0., 0., -0.25])
            } else {
                c.point
            };
            assert!(
                corners
                    .iter()
                    .any(|p| dot(sub(p.point, expected), sub(p.point, expected)) < 1e-12)
            );
        }
        assert_eq!(e.doc.brushes[1].bounds().unwrap().0[2], -0.25);
    }
    fn multi_face_editor() -> BrushEditor {
        let mut doc = Document::empty();
        doc.insert(Brush::cuboid(0, [-3., 0., 0.], [-1., 2., 2.], "m0"));
        doc.insert(Brush::cuboid(0, [1., 0., 1.], [3., 2., 3.], "m0"));
        let mut e = BrushEditor::new(doc, "/tmp/bella-multi-face-unused.bbrush".into(), true);
        e.camera = Camera::new(vec([0., 5., -8.]));
        e.camera.pitch = -0.35;
        e
    }
    fn click_face(e: &mut BrushEditor, point: V, shift: bool) {
        let r = e.views()[0].1;
        let pixel = e.project(point, r).unwrap();
        assert!(r.contains(pixel.0, pixel.1));
        e.modifiers(shift, false);
        e.pointer(pixel);
        e.mouse(winit::event::MouseButton::Left, true, false, &textures());
        e.mouse(winit::event::MouseButton::Left, false, false, &textures());
        e.modifiers(false, false);
    }
    fn select_separate_planes(e: &mut BrushEditor) {
        click_face(e, [-2., 1., 0.], false);
        click_face(e, [2., 2., 2.], true);
        assert_eq!(e.selected_face_targets(), BTreeSet::from([(1, 5), (2, 4)]));
    }
    #[test]
    fn shift_click_selects_faces_across_planes_and_toggles_without_deselecting_the_object() {
        let mut e = multi_face_editor();
        select_separate_planes(&mut e);
        assert!(e.face_mode);
        click_face(&mut e, [2., 2., 2.], true);
        assert_eq!(e.selected_face_targets(), BTreeSet::from([(1, 5)]));
        click_face(&mut e, [-2., 2., 1.], true);
        assert_eq!(e.selected_face_targets(), BTreeSet::from([(1, 4), (1, 5)]));
        assert_eq!(e.selected, BTreeSet::from([1]));
        click_face(&mut e, [-2., 1., 0.], true);
        assert_eq!(e.selected_face_targets(), BTreeSet::from([(1, 4)]));
        assert_eq!(e.selected, BTreeSet::from([1]));
        click_face(&mut e, [-2., 2., 1.], true);
        assert!(e.selected_face_targets().is_empty() && e.selected.is_empty());
    }
    #[test]
    fn faces_extrude_on_their_own_normals_with_atomic_preview_and_single_undo() {
        let t = textures();
        let mut e = multi_face_editor();
        select_separate_planes(&mut e);
        let before = e.doc.clone();
        assert!(
            e.panel_buttons()
                .iter()
                .any(|(_, a, _, on)| *a == A::Extrude && *on)
        );
        e.panel_action(A::Extrude, &t).unwrap();
        assert!(e.model.profiles.is_empty());
        assert_eq!(e.doc.brushes.len(), 4);
        let first = e.doc.brushes[2].bounds().unwrap();
        let second = e.doc.brushes[3].bounds().unwrap();
        assert_eq!(first, ([-3., 0., -1.], [-1., 2., 0.]));
        assert_eq!(second, ([1., 2., 1.], [3., 3., 3.]));
        let preview = e.doc.clone();
        e.preview_model(&t);
        assert_eq!(e.doc, preview);
        e.model.fields[0] = "0".into();
        assert!(e.apply_model(&t).is_err());
        assert_eq!(e.doc, before);
        assert_eq!(e.selected_face_targets().len(), 2);
        e.model.fields[0] = "1".into();
        e.model.field = None;
        e.key(Key::Return, false, &t);
        assert!(e.model.operation.is_none());
        assert_eq!(e.doc, preview);
        assert_eq!(e.undo.len(), 1);
        assert!(e.model.profiles.is_empty());
        assert!(e.face.is_none() && e.face_selection.is_empty());
        e.undo();
        assert_eq!(e.doc, before);
    }
    #[test]
    fn selected_non_coplanar_faces_cut_only_their_own_source_brushes() {
        let t = textures();
        let mut doc = Document::empty();
        doc.insert(Brush::cuboid(0, [0.; 3], [2.; 3], "m0"));
        doc.insert(Brush::cuboid(0, [0., 0., -1.], [2., 2., 1.], "m0"));
        let mut e = BrushEditor::new(doc, "unused".into(), true);
        e.pick_face((1, 5), false);
        e.pick_face((2, 4), true);
        let before = e.doc.clone();
        e.panel_action(A::Cut, &t).unwrap();
        assert_eq!(e.model.fields[0], "-1");
        e.panel_action(A::Apply, &t).unwrap();
        assert_eq!(
            e.doc
                .brushes
                .iter()
                .find(|b| b.id == 1)
                .unwrap()
                .bounds()
                .unwrap(),
            ([0., 0., 1.], [2., 2., 2.])
        );
        assert_eq!(
            e.doc
                .brushes
                .iter()
                .find(|b| b.id == 2)
                .unwrap()
                .bounds()
                .unwrap(),
            ([0., 0., -1.], [2., 1., 1.])
        );
        assert_eq!(e.undo.len(), 1);
        e.undo();
        assert_eq!(e.doc, before);
        // Multiple selected sides on the same brush cut the successive fragments.
        e.pick_face((1, 5), false);
        e.pick_face((1, 4), true);
        e.panel_action(A::Cut, &t).unwrap();
        e.apply_model(&t).unwrap();
        assert_eq!(
            e.doc
                .brushes
                .iter()
                .find(|b| b.id == 1)
                .unwrap()
                .bounds()
                .unwrap(),
            ([0., 0., 1.], [2., 1., 2.])
        );
        assert_eq!(
            e.doc.brushes.iter().find(|b| b.id == 2),
            before.brushes.iter().find(|b| b.id == 2)
        );
    }
    #[test]
    fn non_coplanar_push_pull_offsets_selected_planes_together() {
        let t = textures();
        let mut e = multi_face_editor();
        select_separate_planes(&mut e);
        e.panel_action(A::PushPull, &t).unwrap();
        assert_eq!(
            e.doc.brushes[0].bounds().unwrap(),
            ([-3., 0., -1.], [-1., 2., 2.])
        );
        assert_eq!(
            e.doc.brushes[1].bounds().unwrap(),
            ([1., 0., 1.], [3., 3., 3.])
        );
        e.cancel_model();
        e.pick_face((1, 5), false);
        e.pick_face((1, 4), true);
        let before = e.doc.clone();
        e.panel_action(A::PushPull, &t).unwrap();
        assert_eq!(
            e.doc.brushes[0].bounds().unwrap(),
            ([-3., 0., -1.], [-1., 3., 2.])
        );
        assert_eq!(e.doc.brushes[1], before.brushes[1]);
        e.apply_model(&t).unwrap();
        assert_eq!(e.undo.len(), 1);
        e.undo();
        assert_eq!(e.doc, before);
    }
    #[test]
    fn connected_non_coplanar_face_offsets_preserve_shared_corners() {
        let b = Brush::cuboid(1, [0.; 3], [2.; 3], "m0")
            .splice_edge([1., 2., 0.])
            .unwrap();
        let index = b
            .corners()
            .unwrap()
            .iter()
            .position(|c| c.point == [2., 2., 0.])
            .unwrap();
        let b = b.move_corners(&[index], [0., 0.5, 0.]).unwrap();
        let selected: Vec<_> = b
            .faces
            .iter()
            .filter(|f| {
                (dot(f.n, [0., 0., -1.]) > 1. - 1e-10 && f.d.abs() < 1e-7)
                    || (dot(f.n, [1., 0., 0.]) > 1. - 1e-10 && (f.d - 2.).abs() < 1e-7)
            })
            .map(|f| f.id)
            .collect();
        let moved = b.push_pull_faces(&selected, 0.25).unwrap();
        let corners = moved.corners().unwrap();
        for c in b.corners().unwrap() {
            let expected = add(
                c.point,
                [
                    if (c.point[0] - 2.).abs() < 1e-7 {
                        0.25
                    } else {
                        0.
                    },
                    0.,
                    if c.point[2].abs() < 1e-7 { -0.25 } else { 0. },
                ],
            );
            assert!(
                corners
                    .iter()
                    .any(|p| dot(sub(p.point, expected), sub(p.point, expected)) < 1e-12)
            );
        }
        Grid::default().brush(&moved).unwrap();
    }
}
