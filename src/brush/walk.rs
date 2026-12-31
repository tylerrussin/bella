//! Walking expands convex solids or connected-surface cells by the Preview body.
//! Sweeps validate every part of a grounded up/forward/down stair or ramp move.
use super::*;

const HALF_WIDTH: f64 = 0.22;
const BELOW_EYE: f64 = 1.65;
const ABOVE_EYE: f64 = 0.05;
const STEP_HEIGHT: f64 = 0.5;
const GROUND_PROBE: f64 = 0.08;
const WALKABLE_Y: f64 = std::f64::consts::FRAC_1_SQRT_2; // At most 45 degrees.
const SKIN: f64 = 0.001; // Survives the host camera's f64 -> f32 conversion.

fn body_plane(n: V, d: f64) -> f64 {
    d + HALF_WIDTH * (n[0].abs() + n[2].abs())
        + if n[1] > 0. {
            BELOW_EYE * n[1]
        } else {
            -ABOVE_EYE * n[1]
        }
        - EPS
}
#[derive(Clone, Copy)]
struct Hit {
    fraction: f64,
    normal: V,
}
impl Document {
    /// Conservative axis-aligned body: .22 half-width, 1.65 below/.05 above eye.
    pub fn clear_at(&self, eye: V) -> bool {
        eye.iter().all(|x| x.is_finite())
            && self.brushes.iter().all(|b| {
                b.collision_cells()
                    .iter()
                    .all(|cell| cell.iter().any(|&(n, d)| dot(n, eye) > body_plane(n, d)))
            })
    }
    /// Earliest entrance into any expanded solid along the entire segment.
    /// Parallel motion outside a plane is allowed, so a floor does not block
    /// horizontal motion. Starting inside a solid is rejected by `walk` itself.
    fn body_trace(&self, from: V, delta: V) -> Option<Hit> {
        let mut first: Option<Hit> = None;
        for cell in self
            .brushes
            .iter()
            .flat_map(|brush| brush.collision_cells())
        {
            let (mut near, mut far) = (f64::NEG_INFINITY, f64::INFINITY);
            let mut normal = [0.; 3];
            let mut separated = false;
            for (n, d) in cell {
                let distance = dot(n, from) - body_plane(n, d);
                let speed = dot(n, delta);
                if speed.abs() < 1e-12 {
                    if distance > 0. {
                        separated = true;
                        break;
                    }
                    continue;
                }
                let t = -distance / speed;
                if speed < 0. {
                    if t > near {
                        near = t;
                        normal = n;
                    }
                } else {
                    far = far.min(t);
                }
                if near > far {
                    separated = true;
                    break;
                }
            }
            if !separated && near >= 0. && near <= 1. && far >= near {
                let hit = Hit {
                    fraction: near,
                    normal,
                };
                if first.is_none_or(|old| hit.fraction < old.fraction) {
                    first = Some(hit);
                }
            }
        }
        first
    }
    fn body_move(&self, from: V, delta: V) -> (V, Option<Hit>) {
        let hit = self.body_trace(from, delta);
        let fraction = hit.map_or(1., |h| {
            (h.fraction - SKIN / (-dot(h.normal, delta)).max(1e-12)).max(0.)
        });
        let next = add(from, mul(delta, fraction));
        // Preserve the public clear-body invariant even at exact tangent contacts
        // or when a last-bit arithmetic error falls on the strict plane boundary.
        (if self.clear_at(next) { next } else { from }, hit)
    }
    fn ground_below(&self, from: V, distance: f64) -> Option<V> {
        let (ground, hit) = self.body_move(from, [0., -distance, 0.]);
        hit.filter(|h| h.normal[1] >= WALKABLE_Y - EPS)
            .map(|_| ground)
    }
    pub fn walk_grounded(&self, eye: V) -> bool {
        self.clear_at(eye) && self.ground_below(eye, 0.02).is_some()
    }
    fn step_move(&self, from: V, delta: V, support: V) -> Option<V> {
        // Up may be limited by a ceiling; the remaining clearance can still be
        // enough for a shallow ramp. Never move through the ceiling to try it.
        // Measure the limit from the probed support, not from an eye that may
        // still be a few centimeters above it during its last gravity step.
        let rise = (support[1] + STEP_HEIGHT - from[1]).max(0.);
        let (up, _) = self.body_move(from, [0., rise, 0.]);
        if up[1] - from[1] <= EPS {
            return None;
        }
        let (across, obstruction) = self.body_move(up, delta);
        if obstruction.is_some() {
            return None;
        }
        let ground = self.ground_below(across, up[1] - support[1] + STEP_HEIGHT)?;
        if (ground[1] - support[1]).abs() > STEP_HEIGHT + EPS || !self.clear_at(ground) {
            return None;
        }
        Some(ground)
    }
    fn slope_move(&self, from: V, horizontal: V, normal: V) -> Option<V> {
        if normal[1] < WALKABLE_Y - EPS || dot(normal, horizontal) >= -1e-12 {
            return None;
        }
        let mut along = horizontal;
        along[1] = -dot(normal, horizontal) / normal[1];
        // A <=45-degree slope and <=.08-unit horizontal substep bound this rise.
        // Sweep the diagonal path, rather than lifting through ceilings first.
        Some(self.body_move(from, along).0)
    }
    /// Grounded walking: <=.5-unit steps, <=45-degree slopes, nearby ground
    /// following. Unsupported edges fall using the supplied vertical delta.
    /// Airborne motion uses the supplied vertical delta; no airborne auto-step or wall climbing.
    pub fn walk(&self, from: V, delta: V) -> V {
        if !delta.iter().all(|x| x.is_finite() && x.abs() < 100.) || !self.clear_at(from) {
            return from;
        }
        let steps = (delta.iter().fold(0f64, |m, x| m.max(x.abs())) / 0.08)
            .ceil()
            .max(1.) as usize;
        let part = mul(delta, 1. / steps as f64);
        let mut p = from;
        for _ in 0..steps {
            for axis in [0, 2] {
                if part[axis] == 0. {
                    continue;
                }
                let support = if part[1] <= 0. {
                    self.ground_below(p, GROUND_PROBE)
                } else {
                    None
                };
                let grounded = support.is_some();
                let mut horizontal = [0.; 3];
                horizontal[axis] = part[axis];
                let (direct, hit) = self.body_move(p, horizontal);
                let progress =
                    |q: &V| (q[axis] - p[axis]).abs() > (direct[axis] - p[axis]).abs() + EPS;
                let followed = if grounded {
                    hit.and_then(|h| self.slope_move(p, horizontal, h.normal))
                        .filter(progress)
                } else {
                    None
                };
                let stepped = followed.or_else(|| {
                    if grounded && hit.is_some() {
                        self.step_move(p, horizontal, support.unwrap())
                            .filter(progress)
                    } else {
                        None
                    }
                });
                p = stepped.unwrap_or(direct);
                if grounded && (stepped.is_some() || hit.is_none()) {
                    if let Some(ground) = self.ground_below(p, STEP_HEIGHT) {
                        p = ground;
                    }
                }
            }
            p = self.body_move(p, [0., part[1], 0.]).0;
        }
        p
    }
}

#[cfg(test)]
#[path = "walk_tests.rs"]
mod tests;
