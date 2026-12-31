//! Equal-size references and standalone square inference for drawing previews.
use super::*;
use drawing_snap::Inference;
use workplane::Workplane;

#[derive(Clone, Copy)]
pub(super) struct SizeSegment {
    pub a: V,
    pub b: V,
}
#[derive(Clone)]
pub(super) struct SizeRectangle {
    pub points: [V; 4],
    pub dimensions: [f64; 2],
}
#[derive(Default)]
pub(super) struct SizeReferences {
    pub segments: Vec<SizeSegment>,
    pub rectangles: Vec<SizeRectangle>,
}
pub(super) struct SizeMatch {
    pub axis: Option<usize>,
    pub source: SizeSegment,
    pub drawn: SizeSegment,
}
#[derive(Default)]
pub(super) struct SizeInference {
    pub matches: Vec<SizeMatch>,
    pub rectangle: Option<SizeRectangle>,
    pub square: bool,
}
#[derive(Clone, Copy)]
struct Candidate {
    point: V,
    source: SizeSegment,
    proximity: f64,
    correction: f64,
}
fn same(a: V, b: V) -> bool {
    dot(sub(a, b), sub(a, b)) < 1e-14
}
fn on_plane(plane: &Workplane, p: V) -> bool {
    dot(plane.n, sub(p, plane.origin)).abs() < 1e-7
}
fn source_distance(source: SizeSegment, drawn: SizeSegment) -> f64 {
    let center = mul(add(drawn.a, drawn.b), 0.5);
    let delta = sub(source.b, source.a);
    let t = (dot(sub(center, source.a), delta) / dot(delta, delta).max(1e-20)).clamp(0., 1.);
    let distance = sub(center, add(source.a, mul(delta, t)));
    dot(distance, distance)
}
fn compare(a: &Candidate, b: &Candidate) -> std::cmp::Ordering {
    a.proximity
        .total_cmp(&b.proximity)
        .then(a.correction.total_cmp(&b.correction))
}
fn rectangle(plane: &Workplane, edges: &[SizeSegment]) -> Option<SizeRectangle> {
    if edges.len() < 4 {
        return None;
    }
    let local: Vec<_> = edges
        .iter()
        .map(|s| (plane.local(s.a), plane.local(s.b)))
        .collect();
    let mut lo = [f64::INFINITY; 2];
    let mut hi = [f64::NEG_INFINITY; 2];
    for (a, b) in &local {
        for p in [a, b] {
            for i in 0..2 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
    }
    let dimensions = [hi[0] - lo[0], hi[1] - lo[1]];
    if dimensions.iter().any(|d| *d <= EPS) {
        return None;
    }
    for (a, b) in &local {
        if !(0..2).any(|axis| {
            [lo[axis], hi[axis]]
                .iter()
                .any(|edge| (a[axis] - edge).abs() < 1e-7 && (b[axis] - edge).abs() < 1e-7)
        }) {
            return None;
        }
    }
    let perimeter: f64 = edges
        .iter()
        .map(|s| dot(sub(s.b, s.a), sub(s.b, s.a)).sqrt())
        .sum();
    if (perimeter - 2. * (dimensions[0] + dimensions[1])).abs() > 1e-7 * perimeter.max(1.) {
        return None;
    }
    Some(SizeRectangle {
        dimensions,
        points: [
            plane.point(lo[0], lo[1]),
            plane.point(hi[0], lo[1]),
            plane.point(hi[0], hi[1]),
            plane.point(lo[0], hi[1]),
        ],
    })
}
fn edges(points: &[V], closed: bool) -> Vec<SizeSegment> {
    let count = if closed {
        points.len()
    } else {
        points.len().saturating_sub(1)
    };
    (0..count)
        .map(|i| SizeSegment {
            a: points[i],
            b: points[(i + 1) % points.len()],
        })
        .filter(|s| !same(s.a, s.b))
        .collect()
}
impl SizeReferences {
    fn add_outline(&mut self, plane: &Workplane, points: &[V], closed: bool) {
        if !points.iter().all(|p| on_plane(plane, *p)) {
            return;
        }
        let segments = edges(points, closed);
        if closed {
            if let Some(r) = rectangle(plane, &segments) {
                self.rectangles.push(r);
            }
        }
        self.segments.extend(segments);
    }
    fn dimension_segments(&self) -> Vec<SizeSegment> {
        self.segments
            .iter()
            .copied()
            .chain(self.rectangles.iter().flat_map(|r| edges(&r.points, true)))
            .collect()
    }
}
impl BrushEditor {
    fn mesh_size_references(&self, plane: &Workplane) -> SizeReferences {
        let mut result = SizeReferences::default();
        let cached = self.cache_doc.as_ref() == Some(&self.doc);
        let mut groups: std::collections::BTreeMap<u64, Vec<Vec<V>>> = Default::default();
        for (index, brush) in self.doc.brushes.iter().enumerate() {
            let owned;
            let polygons = if cached {
                &self.polygons[index]
            } else {
                owned = brush.polygons().unwrap_or_default();
                &owned
            };
            let vertices: Vec<_> = polygons
                .iter()
                .flat_map(|p| p.points.iter().copied())
                .chain(brush.edge_points.iter().copied())
                .filter(|p| on_plane(plane, *p))
                .collect();
            let mut regions = vec![];
            for polygon in polygons {
                if polygon.points.iter().all(|p| on_plane(plane, *p)) {
                    let mut points = polygon.points.clone();
                    let area: f64 = (0..points.len())
                        .map(|i| dot(cross(points[i], points[(i + 1) % points.len()]), plane.n))
                        .sum();
                    if area < 0. {
                        points.reverse();
                    }
                    regions.push(points);
                }
                for edge in edges(&polygon.points, true) {
                    if !on_plane(plane, edge.a) || !on_plane(plane, edge.b) {
                        continue;
                    }
                    let delta = sub(edge.b, edge.a);
                    let length = dot(delta, delta);
                    let mut splits: Vec<_> = vertices
                        .iter()
                        .filter_map(|p| {
                            let t = dot(sub(*p, edge.a), delta) / length;
                            (t >= -1e-9 && t <= 1. + 1e-9 && same(*p, add(edge.a, mul(delta, t))))
                                .then_some((t, *p))
                        })
                        .collect();
                    splits.sort_by(|a, b| a.0.total_cmp(&b.0));
                    splits.dedup_by(|a, b| same(a.1, b.1));
                    result
                        .segments
                        .extend(splits.windows(2).map(|pair| SizeSegment {
                            a: pair[0].1,
                            b: pair[1].1,
                        }));
                }
            }
            if !regions.is_empty() {
                let boundary: Vec<_> = face::union_outline(&regions, plane.n)
                    .into_iter()
                    .map(|(a, b)| SizeSegment { a, b })
                    .collect();
                if let Some(r) = rectangle(plane, &boundary) {
                    result.rectangles.push(r);
                }
                if let Some(group) = self
                    .doc
                    .groups
                    .iter()
                    .find(|g| g.members.contains(&brush.id))
                {
                    groups.entry(group.id).or_default().extend(regions);
                }
            }
        }
        for regions in groups.values() {
            let boundary: Vec<_> = face::union_outline(regions, plane.n)
                .into_iter()
                .map(|(a, b)| SizeSegment { a, b })
                .collect();
            if let Some(r) = rectangle(plane, &boundary) {
                result.rectangles.push(r);
            }
        }
        // The same mesh edge can be reported by both adjoining faces.
        for s in &mut result.segments {
            if s.a[0]
                .total_cmp(&s.b[0])
                .then(s.a[1].total_cmp(&s.b[1]))
                .then(s.a[2].total_cmp(&s.b[2]))
                .is_gt()
            {
                std::mem::swap(&mut s.a, &mut s.b);
            }
        }
        result.segments.sort_by(|a, b| {
            a.a[0]
                .total_cmp(&b.a[0])
                .then(a.a[1].total_cmp(&b.a[1]))
                .then(a.a[2].total_cmp(&b.a[2]))
                .then(a.b[0].total_cmp(&b.b[0]))
                .then(a.b[1].total_cmp(&b.b[1]))
                .then(a.b[2].total_cmp(&b.b[2]))
        });
        result
            .segments
            .dedup_by(|a, b| same(a.a, b.a) && same(a.b, b.b));
        result
    }
    pub(super) fn infer_size_match(
        &mut self,
        plane: &Workplane,
        raw: V,
        v: usize,
        r: Rect,
        inference: &mut Inference,
    ) {
        if self.alt {
            return;
        }
        let Some(s) = self
            .model
            .sketch
            .as_ref()
            .filter(|s| !s.closed && !s.points.is_empty())
        else {
            return;
        };
        let kind = s.kind;
        let start = if kind == modeling::SketchKind::Rectangle {
            s.points[0]
        } else {
            *s.points.last().unwrap()
        };
        if self.model.snap_sizes.is_none() {
            self.model.snap_sizes = Some(self.mesh_size_references(plane));
        }
        let mut references = SizeReferences::default();
        let mesh = self.model.snap_sizes.as_ref().unwrap();
        references.segments.extend(&mesh.segments);
        references
            .rectangles
            .extend(mesh.rectangles.iter().cloned());
        for (i, sketch) in self.model.profiles.iter().enumerate() {
            if self.model.sketch.is_some() && self.model.profile_index == Some(i) {
                continue;
            }
            references.add_outline(plane, &sketch.points, sketch.closed);
        }
        if let Some(sketch) = &self.model.sketch {
            references.add_outline(plane, &sketch.points, false);
        }
        let base = inference.point.unwrap_or(raw);
        let locked = |point: V| {
            if inference.marker.is_some_and(|(_, valid)| valid) && !same(point, base) {
                return false;
            }
            let uv = plane.local(point);
            inference
                .guides
                .iter()
                .all(|g| (uv[g.axis] - plane.local(g.source.point)[g.axis]).abs() < 1e-7)
        };
        let accepts = |point: V| {
            self.drawing_compatible(plane, point)
                && locked(point)
                && (same(point, base) || self.draw_distance(point, v, r).is_some_and(|d| d <= 25.))
        };
        let mut size = SizeInference::default();
        if kind == modeling::SketchKind::Polygon {
            let raw_delta = sub(raw, start);
            let base_delta = sub(base, start);
            let mut candidates = vec![];
            for source in &references.segments {
                let delta = sub(source.b, source.a);
                let length = dot(delta, delta).sqrt();
                if length <= EPS {
                    continue;
                }
                let parallel = |direction: V| {
                    let magnitude = dot(direction, direction).sqrt();
                    magnitude > EPS
                        && dot(cross(direction, delta), cross(direction, delta)).sqrt()
                            / (magnitude * length)
                            <= 0.035
                };
                if !parallel(raw_delta) && !parallel(base_delta) {
                    continue;
                }
                let sign = if dot(raw_delta, delta) >= 0. { 1. } else { -1. };
                let point = add(start, mul(delta, sign));
                if !accepts(point) {
                    continue;
                }
                candidates.push(Candidate {
                    point,
                    source: *source,
                    proximity: source_distance(*source, SizeSegment { a: start, b: point }),
                    correction: self.draw_distance(point, v, r).unwrap_or(f64::INFINITY),
                });
            }
            candidates.sort_by(compare);
            if let Some(candidate) = candidates.first() {
                size.matches.push(SizeMatch {
                    axis: None,
                    source: candidate.source,
                    drawn: SizeSegment {
                        a: start,
                        b: candidate.point,
                    },
                });
                inference.point = Some(candidate.point);
            }
        } else {
            let origin = plane.local(start);
            let raw_uv = plane.local(raw);
            let base_uv = plane.local(base);
            let mut candidates: [Vec<Candidate>; 2] = [vec![], vec![]];
            for source in references.dimension_segments() {
                let a = plane.local(source.a);
                let b = plane.local(source.b);
                for axis in 0..2 {
                    let length = (b[axis] - a[axis]).abs();
                    if length <= EPS || (b[1 - axis] - a[1 - axis]).abs() > 1e-7 {
                        continue;
                    }
                    let sign = if raw_uv[axis] >= origin[axis] {
                        1.
                    } else {
                        -1.
                    };
                    let coordinate = origin[axis] + sign * length;
                    let mut probe = raw_uv;
                    probe[axis] = coordinate;
                    let already = (base_uv[axis] - coordinate).abs() < 1e-7;
                    let correction = self
                        .draw_distance(plane.point(probe[0], probe[1]), v, r)
                        .unwrap_or(f64::INFINITY);
                    if !already && correction > 25. {
                        continue;
                    }
                    let mut endpoint = base_uv;
                    endpoint[axis] = coordinate;
                    let point = plane.point(endpoint[0], endpoint[1]);
                    if !locked(point) {
                        continue;
                    }
                    let drawn = if axis == 0 {
                        SizeSegment {
                            a: start,
                            b: plane.point(coordinate, origin[1]),
                        }
                    } else {
                        SizeSegment {
                            a: start,
                            b: plane.point(origin[0], coordinate),
                        }
                    };
                    candidates[axis].push(Candidate {
                        point,
                        source,
                        proximity: source_distance(source, drawn),
                        correction,
                    });
                }
            }
            for list in &mut candidates {
                list.sort_by(compare);
                let mut distinct: Vec<Candidate> = vec![];
                for candidate in list.drain(..) {
                    if !distinct.iter().any(|c| same(c.point, candidate.point)) {
                        distinct.push(candidate);
                    }
                    if distinct.len() == 8 {
                        break;
                    }
                }
                *list = distinct;
            }
            let mut best_pair: Option<(Candidate, Candidate, V)> = None;
            for u in &candidates[0] {
                for v_ref in &candidates[1] {
                    let point = plane.point(plane.local(u.point)[0], plane.local(v_ref.point)[1]);
                    if !self.drawing_compatible(plane, point) || !locked(point) {
                        continue;
                    }
                    let proximity = u.proximity + v_ref.proximity;
                    if best_pair
                        .as_ref()
                        .is_none_or(|(a, b, _)| proximity < a.proximity + b.proximity)
                    {
                        best_pair = Some((*u, *v_ref, point));
                    }
                }
            }
            let mut chosen = vec![];
            let endpoint = if let Some((u, v_ref, point)) = best_pair {
                chosen = vec![(0, u), (1, v_ref)];
                Some(point)
            } else {
                let best = (0..2)
                    .flat_map(|axis| candidates[axis].iter().map(move |c| (axis, *c)))
                    .filter(|(_, c)| self.drawing_compatible(plane, c.point))
                    .min_by(|a, b| compare(&a.1, &b.1));
                best.map(|c| {
                    chosen.push(c);
                    c.1.point
                })
            };
            if let Some(endpoint) = endpoint {
                let target = plane.local(endpoint);
                for (axis, candidate) in chosen {
                    let drawn = if axis == 0 {
                        SizeSegment {
                            a: start,
                            b: plane.point(target[0], origin[1]),
                        }
                    } else {
                        SizeSegment {
                            a: plane.point(target[0], origin[1]),
                            b: endpoint,
                        }
                    };
                    size.matches.push(SizeMatch {
                        axis: Some(axis),
                        source: candidate.source,
                        drawn,
                    });
                }
                let dimensions = [(target[0] - origin[0]).abs(), (target[1] - origin[1]).abs()];
                size.rectangle = references
                    .rectangles
                    .iter()
                    .filter(|r| (0..2).all(|i| (r.dimensions[i] - dimensions[i]).abs() < 1e-7))
                    .min_by(|a, b| {
                        let center = mul(add(start, endpoint), 0.5);
                        let distance = |r: &SizeRectangle| {
                            let d = sub(mul(add(r.points[0], r.points[2]), 0.5), center);
                            dot(d, d)
                        };
                        distance(a).total_cmp(&distance(b))
                    })
                    .cloned();
                inference.point = Some(endpoint);
            }
        }
        if !size.matches.is_empty() {
            inference.size = Some(size);
        }
    }
}

impl BrushEditor {
    pub(super) fn infer_square(
        &self,
        plane: &Workplane,
        raw: V,
        v: usize,
        r: Rect,
        inference: &mut Inference,
    ) {
        if self.alt {
            return;
        }
        let Some(sketch) = self.model.sketch.as_ref().filter(|s| {
            !s.closed && !s.points.is_empty() && s.kind == modeling::SketchKind::Rectangle
        }) else {
            return;
        };
        let start = sketch.points[0];
        let origin = plane.local(start);
        let base = inference.point.unwrap_or(raw);
        let local = plane.local(base);
        let lengths = [(local[0] - origin[0]).abs(), (local[1] - origin[1]).abs()];
        let square = |point: V| {
            let p = plane.local(point);
            let (w, h) = ((p[0] - origin[0]).abs(), (p[1] - origin[1]).abs());
            w > EPS && h > EPS && (w - h).abs() < 1e-7
        };
        let locked = |point: V| {
            if inference.marker.is_some_and(|(_, valid)| valid) && !same(point, base) {
                return false;
            }
            let p = plane.local(point);
            if !inference
                .guides
                .iter()
                .all(|g| (p[g.axis] - plane.local(g.source.point)[g.axis]).abs() < 1e-7)
            {
                return false;
            }
            inference.size.as_ref().is_none_or(|size| {
                size.matches.iter().all(|matched| {
                    matched
                        .axis
                        .is_none_or(|axis| (p[axis] - local[axis]).abs() < 1e-7)
                })
            })
        };
        let endpoint = if square(base) && self.drawing_compatible(plane, base) {
            Some(base)
        } else {
            let raw_local = plane.local(raw);
            let sign = [
                if raw_local[0] >= origin[0] { 1. } else { -1. },
                if raw_local[1] >= origin[1] { 1. } else { -1. },
            ];
            let average =
                ((raw_local[0] - origin[0]).abs() + (raw_local[1] - origin[1]).abs()) * 0.5;
            let fixed = self.doc.grid.spacing;
            let sizes = [
                lengths[0],
                lengths[1],
                average,
                self.doc.grid.snap_delta(average, fixed),
                self.doc.grid.snap_delta(average, fixed) - fixed,
                self.doc.grid.snap_delta(average, fixed) + fixed,
            ];
            let mut points: Vec<_> = sizes
                .into_iter()
                .filter(|size| *size > EPS)
                .map(|size| plane.point(origin[0] + sign[0] * size, origin[1] + sign[1] * size))
                .collect();
            if !self.model.prop {
                let ideal =
                    plane.point(origin[0] + sign[0] * average, origin[1] + sign[1] * average);
                points.extend(plane.candidates(&self.doc.grid, ideal, fixed, fixed * 4., false));
            }
            points
                .into_iter()
                .filter(|p| square(*p) && locked(*p) && self.drawing_compatible(plane, *p))
                .filter(|p| self.draw_distance(*p, v, r).is_some_and(|d| d <= 25.))
                .min_by(|a, b| {
                    self.draw_distance(*a, v, r)
                        .unwrap_or(f64::INFINITY)
                        .total_cmp(&self.draw_distance(*b, v, r).unwrap_or(f64::INFINITY))
                })
        };
        if let Some(endpoint) = endpoint {
            inference.point = Some(endpoint);
            let size = inference.size.get_or_insert_with(Default::default);
            size.square = true;
            let target = plane.local(endpoint);
            for matched in &mut size.matches {
                if let Some(axis) = matched.axis {
                    matched.drawn = if axis == 0 {
                        SizeSegment {
                            a: start,
                            b: plane.point(target[0], origin[1]),
                        }
                    } else {
                        SizeSegment {
                            a: plane.point(target[0], origin[1]),
                            b: endpoint,
                        }
                    };
                }
            }
        }
    }
    pub(super) fn draw_size_inference(
        &self,
        c: &mut Canvas<'_>,
        v: usize,
        r: Rect,
        point: V,
        size: &SizeInference,
    ) {
        let color = [145, 240, 175, 255];
        let draw = |c: &mut Canvas<'_>, segment: SizeSegment, ticks: bool| {
            let Some((a, b)) = self
                .draw_project(segment.a, v, r)
                .zip(self.draw_project(segment.b, v, r))
            else {
                return;
            };
            workspace::line(c, a, b, r, color);
            if ticks {
                let Some(mid) = self.draw_project(mul(add(segment.a, segment.b), 0.5), v, r) else {
                    return;
                };
                let dx = (b.0 - a.0) as f64;
                let dy = (b.1 - a.1) as f64;
                let length = (dx * dx + dy * dy).sqrt();
                if length > 1. {
                    for offset in [-2., 2.] {
                        let x = mid.0 as f64 + dx / length * offset;
                        let y = mid.1 as f64 + dy / length * offset;
                        workspace::line(
                            c,
                            (
                                (x - dy / length * 4.).round() as i32,
                                (y + dx / length * 4.).round() as i32,
                            ),
                            (
                                (x + dy / length * 4.).round() as i32,
                                (y - dx / length * 4.).round() as i32,
                            ),
                            r,
                            color,
                        );
                    }
                }
            }
        };
        for matched in &size.matches {
            draw(c, matched.source, true);
            draw(c, matched.drawn, true);
            if let (Some(axis), Some(sketch)) = (matched.axis, &self.model.sketch) {
                let origin = sketch.plane.local(sketch.points[0]);
                let endpoint = sketch.plane.local(point);
                let opposite = if axis == 0 {
                    SizeSegment {
                        a: sketch.plane.point(origin[0], endpoint[1]),
                        b: point,
                    }
                } else {
                    SizeSegment {
                        a: sketch.points[0],
                        b: sketch.plane.point(origin[0], endpoint[1]),
                    }
                };
                draw(c, opposite, true);
            }
        }
        if size.square {
            if let Some(sketch) = &self.model.sketch {
                let origin = sketch.plane.local(sketch.points[0]);
                let end = sketch.plane.local(point);
                let points = [
                    sketch.points[0],
                    sketch.plane.point(end[0], origin[1]),
                    point,
                    sketch.plane.point(origin[0], end[1]),
                ];
                for edge in edges(&points, true) {
                    draw(c, edge, true);
                }
            }
        }
        if let Some(rectangle) = &size.rectangle {
            for edge in edges(&rectangle.points, true) {
                draw(c, edge, false);
            }
        }
        if let Some(pixel) = self
            .draw_project(point, v, r)
            .filter(|p| r.contains(p.0, p.1))
        {
            let label = if size.square && size.rectangle.is_some() {
                "SQUARE / SAME SIZE"
            } else if size.square {
                "SQUARE"
            } else if size.rectangle.is_some() {
                "SAME SIZE"
            } else if size.matches.len() > 1 {
                "WIDTH + HEIGHT MATCH"
            } else {
                match size.matches[0].axis {
                    Some(0) => "WIDTH MATCH",
                    Some(_) => "HEIGHT MATCH",
                    None => "SAME LENGTH",
                }
            };
            c.text(pixel.0 + 10, pixel.1 + 12, label, 1, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use modeling::{PanelAction as A, Sketch, SketchKind};
    fn textures() -> Vec<Texture> {
        vec![Texture {
            name: "m".into(),
            image: crate::loader::texture::Texture::from_rgba8(
                "size-test",
                1,
                1,
                vec![140, 155, 170, 255],
            )
            .unwrap(),
        }]
    }
    fn editor(view: usize) -> BrushEditor {
        let mut e = BrushEditor::new(
            Document::empty(),
            "/tmp/bella-size-snap-unused.bbrush".into(),
            true,
        );
        e.set_model_panel(false);
        e.maximized = Some(view);
        e.center = [0.; 3];
        e.zoom = [100.; 3];
        e.camera = Camera::new(vec([0., 4., -6.]));
        e.camera.pitch = -(4f32 / 6.).atan();
        e.panel_action(if view == 3 { A::XZ } else { A::XY }, &textures())
            .unwrap();
        e
    }
    fn near(a: V, b: V) {
        assert!(same(a, b), "{a:?} != {b:?}");
    }
    fn hover(e: &mut BrushEditor, p: V, offset: (i32, i32)) {
        let (v, r) = e.views()[0];
        let p = e.draw_project(p, v, r).unwrap();
        assert!(r.contains(p.0 + offset.0, p.1 + offset.1));
        e.pointer((p.0 + offset.0, p.1 + offset.1));
    }
    fn click(e: &mut BrushEditor, p: V) {
        hover(e, p, (0, 0));
        e.mouse(winit::event::MouseButton::Left, true, false, &textures());
        e.mouse(winit::event::MouseButton::Left, false, false, &textures());
    }
    fn rectangle(e: &mut BrushEditor, u: f64, v: f64, w: f64, h: f64) {
        e.panel_action(A::Rectangle, &textures()).unwrap();
        e.model.fields = [u, v, w, h].into_iter().map(|x| x.to_string()).collect();
        e.complete_sketch().unwrap();
        e.panel_action(A::Apply, &textures()).unwrap();
    }
    fn triangle(e: &mut BrushEditor) {
        let plane = e.model.plane.clone().unwrap();
        e.model.profiles.push(Sketch {
            plane,
            kind: SketchKind::Polygon,
            closed: true,
            points: vec![[-3., -2., 0.], [-1.9375, -2., 0.], [-1.9375, 0., 0.]],
            hover: None,
            selected: None,
        });
    }
    fn snapshot(e: &mut BrushEditor, name: &str) {
        if let Ok(dir) = std::env::var("BELLA_SIZE_SNAP_FRAMES") {
            let mut frame = vec![0; 800 * 600 * 4];
            e.render(&mut frame, (800, 600), &textures());
            image::save_buffer(
                format!("{dir}/{name}.png"),
                &frame,
                800,
                600,
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
    }
    #[test]
    fn rectangle_width_height_and_whole_size_match_independently_with_alt_bypass() {
        let mut e = editor(1);
        rectangle(&mut e, -3., -1., 1.0625, 0.5625);
        e.panel_action(A::Rectangle, &textures()).unwrap();
        click(&mut e, [0.5, 0.5, 0.]);
        let before = e.doc.clone();
        hover(&mut e, [1.59, 1.75, 0.], (0, 0));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [1.5625, 1.75, 0.],
        );
        let size = e.model.inference.as_ref().unwrap().size.as_ref().unwrap();
        assert_eq!(size.matches.len(), 1);
        assert_eq!(size.matches[0].axis, Some(0));
        assert!(size.rectangle.is_none());
        hover(&mut e, [2., 1.09, 0.], (0, 0));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [2., 1.0625, 0.],
        );
        let size = e.model.inference.as_ref().unwrap().size.as_ref().unwrap();
        assert_eq!(size.matches.len(), 1);
        assert_eq!(size.matches[0].axis, Some(1));
        hover(&mut e, [1.59, 1.09, 0.], (0, 0));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [1.5625, 1.0625, 0.],
        );
        let size = e.model.inference.as_ref().unwrap().size.as_ref().unwrap();
        assert_eq!(size.matches.len(), 2);
        assert!(size.rectangle.is_some());
        snapshot(&mut e, "same-rectangle");
        e.modifiers(false, true);
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [1.5, 1., 0.],
        );
        assert!(e.model.inference.as_ref().unwrap().size.is_none());
        e.modifiers(false, false);
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [1.5625, 1.0625, 0.],
        );
        assert_eq!(e.doc, before);
        assert!(e.undo.is_empty());
        click(&mut e, [1.59, 1.09, 0.]);
        assert!(e.model.sketch.as_ref().unwrap().closed);
        near(e.model.profiles[1].points[2], [1.5625, 1.0625, 0.]);
        // Width and height may match different references without claiming a full rectangle match.
        let mut e = editor(1);
        rectangle(&mut e, -3., -1., 1.0625, 0.75);
        rectangle(&mut e, -3., -3., 0.875, 0.5625);
        e.panel_action(A::Rectangle, &textures()).unwrap();
        click(&mut e, [0.5, 0.5, 0.]);
        hover(&mut e, [1.59, 1.09, 0.], (0, 0));
        let size = e.model.inference.as_ref().unwrap().size.as_ref().unwrap();
        assert_eq!(size.matches.len(), 2);
        assert!(size.rectangle.is_none());
        // A reference's height is not a width reference, even when the numbers match.
        let mut e = editor(1);
        rectangle(&mut e, -3., -1., 0.5625, 1.0625);
        e.panel_action(A::Rectangle, &textures()).unwrap();
        click(&mut e, [0.5, 0.5, 0.]);
        hover(&mut e, [1.59, 1.09, 0.], (0, 0));
        assert!(e.model.inference.as_ref().unwrap().size.is_none());
    }
    #[test]
    fn line_lengths_only_match_parallel_axes_and_accept_reverse_direction() {
        let mut e = editor(1);
        triangle(&mut e);
        e.panel_action(A::Polygon, &textures()).unwrap();
        click(&mut e, [0.5, 0.5, 0.]);
        hover(&mut e, [1.59, 0.52, 0.], (0, 0));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [1.5625, 0.5, 0.],
        );
        let size = e.model.inference.as_ref().unwrap().size.as_ref().unwrap();
        assert_eq!(size.matches.len(), 1);
        assert_eq!(size.matches[0].axis, None);
        snapshot(&mut e, "same-length");
        hover(&mut e, [1.65, 0.52, 0.], (0, 0));
        assert!(e.model.inference.as_ref().unwrap().size.is_none());
        e.panel_action(A::Polygon, &textures()).unwrap();
        click(&mut e, [2.5, 0.5, 0.]);
        hover(&mut e, [1.41, 0.52, 0.], (0, 0));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [1.4375, 0.5, 0.],
        );
        assert!(e.model.inference.as_ref().unwrap().size.is_some());
        e.panel_action(A::Polygon, &textures()).unwrap();
        click(&mut e, [0.5, 0.5, 0.]);
        hover(&mut e, [0.52, 1.59, 0.], (0, 0));
        assert!(
            e.model.inference.as_ref().unwrap().size.is_none(),
            "horizontal lengths must not capture vertical segments"
        );
    }
    #[test]
    fn nearby_references_win_over_remote_sizes_and_positional_snaps_remain_stronger() {
        let mut e = editor(1);
        rectangle(&mut e, -3., -1., 1., 0.75);
        rectangle(&mut e, 100., 100., 1.0625, 0.875);
        e.panel_action(A::Rectangle, &textures()).unwrap();
        click(&mut e, [1., 0.5, 0.]);
        hover(&mut e, [2.04, 1.75, 0.], (0, 0));
        let size = e.model.inference.as_ref().unwrap().size.as_ref().unwrap();
        let segment = size
            .matches
            .iter()
            .find(|m| m.axis == Some(0))
            .unwrap()
            .source;
        assert!(
            (dot(sub(segment.b, segment.a), sub(segment.b, segment.a)).sqrt() - 1.).abs() < 1e-7
        );
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [2., 1.75, 0.],
        );
        let mut e = editor(1);
        rectangle(&mut e, -3., -1., 1.0625, 0.5625);
        let plane = e.model.plane.clone().unwrap();
        e.model.profiles.push(Sketch {
            plane,
            kind: SketchKind::Polygon,
            closed: true,
            points: vec![[1.5625, 1., 0.], [2.5625, 1., 0.], [2.5625, 2., 0.]],
            hover: None,
            selected: None,
        });
        e.panel_action(A::Rectangle, &textures()).unwrap();
        click(&mut e, [0.5, 0.5, 0.]);
        hover(&mut e, [1.5625, 1., 0.], (0, 0));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [1.5625, 1., 0.],
        );
        assert!(
            e.model
                .inference
                .as_ref()
                .unwrap()
                .marker
                .is_some_and(|(_, valid)| valid)
        );
        assert!(
            e.model
                .inference
                .as_ref()
                .unwrap()
                .size
                .as_ref()
                .is_none_or(|s| s.rectangle.is_none())
        );
    }
    #[test]
    fn mesh_faces_and_spliced_edges_supply_sizes_but_other_planes_do_not() {
        let mut e = editor(1);
        e.doc.insert(
            Brush::cuboid(0, [0.; 3], [2.0625, 1.0625, 1.], "m")
                .splice_edge([0.5, 0., 0.])
                .unwrap(),
        );
        e.doc
            .insert(Brush::cuboid(0, [4., 0., 0.25], [5., 1., 1.25], "m"));
        let plane = e.model.plane.clone().unwrap();
        let sources = e.mesh_size_references(&plane);
        assert!(
            sources
                .rectangles
                .iter()
                .any(|r| r.dimensions == [2.0625, 1.0625])
        );
        assert!(!sources.segments.iter().any(|s| s.a[0] >= 4.));
        assert!(
            sources
                .segments
                .iter()
                .any(|s| same(s.a, [0.5, 0., 0.]) && same(s.b, [2.0625, 0., 0.]))
        );
        e.panel_action(A::Rectangle, &textures()).unwrap();
        click(&mut e, [-3., -2., 0.]);
        hover(&mut e, [-0.91, -0.91, 0.], (0, 0));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [-0.9375, -0.9375, 0.],
        );
        assert!(
            e.model
                .inference
                .as_ref()
                .unwrap()
                .size
                .as_ref()
                .unwrap()
                .rectangle
                .is_some()
        );
    }
    #[test]
    fn size_matches_follow_rotated_plane_axes_and_work_in_perspective() {
        let mut e = editor(1);
        e.model.prop = true;
        let mut plane = Workplane::world(2, 0.);
        plane.u = [0.6, 0.8, 0.];
        plane.v = cross(plane.n, plane.u);
        e.model.plane = Some(plane.clone());
        rectangle(&mut e, -3., -1., 1.25, 0.75);
        e.panel_action(A::Rectangle, &textures()).unwrap();
        e.model.sketch.as_mut().unwrap().points = vec![plane.point(0.5, 0.5)];
        hover(&mut e, plane.point(1.78, 1.28), (0, 0));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            plane.point(1.75, 1.25),
        );
        assert!(
            e.model
                .inference
                .as_ref()
                .unwrap()
                .size
                .as_ref()
                .unwrap()
                .rectangle
                .is_some()
        );
        let mut e = editor(3);
        rectangle(&mut e, -2., -1., 1.0625, 0.5625);
        let plane = e.model.plane.clone().unwrap();
        e.panel_action(A::Rectangle, &textures()).unwrap();
        click(&mut e, plane.point(1., 0.));
        hover(&mut e, plane.point(2.0625, 0.5625), (1, 1));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            plane.point(2.0625, 0.5625),
        );
        assert!(
            e.model
                .inference
                .as_ref()
                .unwrap()
                .size
                .as_ref()
                .unwrap()
                .rectangle
                .is_some()
        );
    }
    #[test]
    fn standalone_rectangles_snap_square_in_all_drag_directions_and_alt_bypasses() {
        for signs in [[1., 1.], [1., -1.], [-1., 1.], [-1., -1.]] {
            let mut e = editor(1);
            e.panel_action(A::Rectangle, &textures()).unwrap();
            click(&mut e, [0.; 3]);
            let raw = [1.14 * signs[0], 1.11 * signs[1], 0.];
            let expected = [1.125 * signs[0], 1.125 * signs[1], 0.];
            hover(&mut e, raw, (0, 0));
            near(e.model.sketch.as_ref().unwrap().hover.unwrap(), expected);
            let size = e.model.inference.as_ref().unwrap().size.as_ref().unwrap();
            assert!(size.square && size.matches.is_empty() && size.rectangle.is_none());
            if signs == [1., 1.] {
                snapshot(&mut e, "square");
            }
            e.modifiers(false, true);
            near(
                e.model.sketch.as_ref().unwrap().hover.unwrap(),
                [1.25 * signs[0], signs[1], 0.],
            );
            assert!(e.model.inference.as_ref().unwrap().size.is_none());
            e.modifiers(false, false);
            near(e.model.sketch.as_ref().unwrap().hover.unwrap(), expected);
            assert!(e.doc.brushes.is_empty() && e.undo.is_empty());
            click(&mut e, raw);
            assert!(e.model.sketch.as_ref().unwrap().closed);
            near(e.model.profiles[0].points[2], expected);
        }
    }
    #[test]
    fn square_snap_stays_light_and_does_not_override_existing_point_snaps() {
        let mut e = editor(1);
        e.snap = 0.0625;
        e.panel_action(A::Rectangle, &textures()).unwrap();
        click(&mut e, [0.; 3]);
        hover(&mut e, [1.14, 1.29, 0.], (0, 0));
        assert!(e.model.inference.as_ref().unwrap().size.is_none());
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [1.125, 1.3125, 0.],
        );
        let mut e = editor(1);
        e.zoom[1] = 64.;
        let plane = e.model.plane.clone().unwrap();
        e.model.profiles.push(Sketch {
            plane,
            kind: SketchKind::Polygon,
            closed: true,
            points: vec![
                [1.125, 1.0625, 0.],
                [2.125, 1.0625, 0.],
                [2.125, 2.0625, 0.],
            ],
            hover: None,
            selected: None,
        });
        e.panel_action(A::Rectangle, &textures()).unwrap();
        click(&mut e, [0.; 3]);
        hover(&mut e, [1.125, 1.0625, 0.], (0, 0));
        near(
            e.model.sketch.as_ref().unwrap().hover.unwrap(),
            [1.125, 1.0625, 0.],
        );
        assert!(
            e.model
                .inference
                .as_ref()
                .unwrap()
                .marker
                .is_some_and(|(_, valid)| valid)
        );
        assert!(
            e.model
                .inference
                .as_ref()
                .unwrap()
                .size
                .as_ref()
                .is_none_or(|s| !s.square)
        );
    }
    #[test]
    fn squares_follow_plane_axes_in_rotated_and_perspective_views() {
        let mut e = editor(1);
        e.model.prop = true;
        let mut plane = Workplane::world(2, 0.);
        plane.u = [0.6, 0.8, 0.];
        plane.v = cross(plane.n, plane.u);
        e.model.plane = Some(plane.clone());
        e.panel_action(A::Rectangle, &textures()).unwrap();
        click(&mut e, [0.; 3]);
        hover(&mut e, plane.point(1.14, 1.11), (0, 0));
        let point = e.model.sketch.as_ref().unwrap().hover.unwrap();
        let uv = plane.local(point);
        assert!((uv[0] - uv[1]).abs() < 1e-7);
        assert!(
            e.model
                .inference
                .as_ref()
                .unwrap()
                .size
                .as_ref()
                .unwrap()
                .square
        );
        let mut e = editor(3);
        let plane = e.model.plane.clone().unwrap();
        e.panel_action(A::Rectangle, &textures()).unwrap();
        click(&mut e, plane.point(0.5, 0.5));
        hover(&mut e, plane.point(1.625, 1.625), (1, 1));
        let origin = plane.local(e.model.sketch.as_ref().unwrap().points[0]);
        let point = plane.local(e.model.sketch.as_ref().unwrap().hover.unwrap());
        assert!(((point[0] - origin[0]).abs() - (point[1] - origin[1]).abs()).abs() < 1e-7);
        assert!(
            e.model
                .inference
                .as_ref()
                .unwrap()
                .size
                .as_ref()
                .unwrap()
                .square
        );
    }
}
