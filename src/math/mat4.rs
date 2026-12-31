use crate::math::vec3::Vec3;

#[derive(Clone)]
pub struct Mat4x4 {
    m: [f32; 16],
}



impl Mat4x4 {
    pub fn new() -> Self {
        Self { m: [0.0; 16] }
    }
    pub fn get(&self, row: usize, col: usize) -> f32 {
        self.m[row * 4 + col]
    }
    pub fn set(&mut self, row: usize, col: usize, value: f32) {
        self.m[row * 4 + col] = value;
    }
}

/// Row vectors multiply on the left. Applying A then B gives p * (A * B).
pub fn multiply_matrix(a: &Mat4x4, b: &Mat4x4) -> Mat4x4 {
    let mut result = Mat4x4::new();

    for row in 0..4 {
        for col in 0..4 {
            let mut sum = 0.0;
            for i in 0..4 {
                sum += a.get(row, i) * b.get(i, col);
            }
            result.set(row, col, sum);
        }
    }

    result
}

pub fn matrix_point_at(pos: Vec3, target: Vec3, up: Vec3) -> Mat4x4 {
   matrix_look_direction(pos, target - pos, up)
}

/// Build the camera basis from its direction without adding it to a world
/// position first: that addition loses small components in overhead views.
pub fn matrix_look_direction(pos: Vec3, direction: Vec3, up: Vec3) -> Mat4x4 {
   let mut new_forward = direction.normalize();
   if new_forward.dot(new_forward) == 0.0 {
       new_forward = Vec3::direction(0.0, 0.0, 1.0);
   }
   let mut new_right = up.cross(new_forward);
   if new_right.dot(new_right) == 0.0 {
       let reference = if new_forward.y.abs() > 0.9 {
           Vec3::direction(0.0, 0.0, 1.0)
       } else {
           Vec3::direction(0.0, 1.0, 0.0)
       };
       new_right = reference.cross(new_forward);
   }
   let new_right = new_right.normalize();
   // Cross products remain stable when forward is nearly parallel to up.
   let new_up = new_forward.cross(new_right).normalize();

   // Construct dimensioning and translation matrix
   let mut matrix = Mat4x4::new();
   matrix.set(0, 0, new_right.x);
   matrix.set(0, 1, new_right.y);
   matrix.set(0, 2, new_right.z);
   matrix.set(0, 3, 0.0);

   matrix.set(1, 0, new_up.x);
   matrix.set(1, 1, new_up.y);
   matrix.set(1, 2, new_up.z);
   matrix.set(1, 3, 0.0);

   matrix.set(2, 0, new_forward.x);
   matrix.set(2, 1, new_forward.y);
   matrix.set(2, 2, new_forward.z);
   matrix.set(2, 3, 0.0);

   matrix.set(3, 0, pos.x);
   matrix.set(3, 1, pos.y);
   matrix.set(3, 2, pos.z);
   matrix.set(3, 3, 1.0);

   matrix
}

pub fn identity() -> Mat4x4 {
    let mut mat = Mat4x4::new();
    mat.set(0, 0, 1.0);
    mat.set(1, 1, 1.0);
    mat.set(2, 2, 1.0);
    mat.set(3, 3, 1.0);
    mat
}
pub fn rotation_x(angle_radian: f32) -> Mat4x4 {
    let mut mat = Mat4x4::new();
    mat.set(0, 0, 1.0);
    mat.set(1, 1, angle_radian.cos());
    mat.set(1, 2, angle_radian.sin());
    mat.set(2, 1, -angle_radian.sin());
    mat.set(2, 2, angle_radian.cos());
    mat.set(3, 3, 1.0);
    mat
}
pub fn rotation_z(angle_radian: f32) -> Mat4x4 {
    let mut mat = Mat4x4::new();
    mat.set(0, 0, angle_radian.cos());
    mat.set(0, 1, angle_radian.sin());
    mat.set(1, 0, -angle_radian.sin());
    mat.set(1, 1, angle_radian.cos());
    mat.set(2, 2, 1.0);
    mat.set(3, 3, 1.0);
    mat
}
pub fn translation(x: f32, y: f32, z: f32) -> Mat4x4 {
    let mut mat = Mat4x4::new();
    mat.set(0, 0, 1.0);
    mat.set(1, 1, 1.0);
    mat.set(2, 2, 1.0);
    mat.set(3, 0, x);
    mat.set(3, 1, y);
    mat.set(3, 2, z);
    mat.set(3, 3, 1.0);
    mat
}

/// The depth planes and row-vector matrix are built together and cannot diverge.
pub struct Projection {
    matrix: Mat4x4,
    near: f32,
    far: f32,
}

impl Projection {
    /// Vertical FOV in degrees. Bella uses height / width for the X scale.
    pub fn new(fov_deg: f32, aspect: f32, near: f32, far: f32) -> Option<Self> {
        if ![fov_deg, aspect, near, far].into_iter().all(f32::is_finite)
            || fov_deg <= 0.0 || fov_deg >= 180.0 || aspect <= 0.0
            || near <= 0.0 || near >= far
        {
            return None;
        }

        // Finite inputs can still overflow the legacy f32 formula or collapse
        // the depth interval through cancellation. Check the actual mapping.
        let matrix = make_projection(fov_deg, aspect, near, far);
        if !matrix.m.iter().all(|v| v.is_finite())
            || matrix.get(0, 0) <= 0.0 || matrix.get(1, 1) <= 0.0
            || !near.recip().is_finite()
        {
            return None;
        }
        for (z, expected) in [(near, 0.0), (far, 1.0)] {
            let clip = Vec3::new(0.0, 0.0, z).matrix_multiply_vector(&matrix);
            let depth = clip.z / clip.w;
            if !depth.is_finite() || (depth - expected).abs() > 1e-5 {
                return None;
            }
        }
        Some(Self { matrix, near, far })
    }

    pub fn matrix(&self) -> &Mat4x4 {
        &self.matrix
    }

    pub fn planes(&self) -> (f32, f32) {
        (self.near, self.far)
    }
}

fn make_projection(fov_deg: f32, aspect_ratio: f32, near: f32, far: f32) -> Mat4x4 {
    let fov_rad = 1.0 / (fov_deg * 0.5 / 180.0 * 3.14159).tan();
    let mut mat = Mat4x4::new();
    mat.set(0, 0, aspect_ratio * fov_rad);
    mat.set(1, 1, fov_rad);
    mat.set(2, 2, far / (far - near));
    mat.set(3, 2, (-far * near) / (far - near));
    mat.set(2, 3, 1.0);
    mat.set(3, 3, 0.0);
    mat
}

/// Invert a rigid transform by transposing its orthonormal basis and
/// transforming the negated translation. Scale and shear are unsupported.
pub fn matrix_quick_inverse(m: Mat4x4) -> Mat4x4 {
    let mut mat = Mat4x4::new();
    mat.set(0, 0, m.get(0, 0));
    mat.set(0, 1, m.get(1, 0));
    mat.set(0, 2, m.get(2, 0));
    mat.set(0, 3, 0.0);
    mat.set(1, 0, m.get(0, 1));
    mat.set(1, 1, m.get(1, 1));
    mat.set(1, 2, m.get(2, 1));
    mat.set(1, 3, 0.0);
    mat.set(2, 0, m.get(0, 2));
    mat.set(2, 1, m.get(1, 2));
    mat.set(2, 2, m.get(2, 2));
    mat.set(2, 3, 0.0);
    mat.set(3, 0, -(m.get(3, 0) * mat.get(0, 0) + m.get(3, 1) * mat.get(1, 0) + m.get(3, 2) * mat.get(2, 0)));
    mat.set(3, 1, -(m.get(3, 0) * mat.get(0, 1) + m.get(3, 1) * mat.get(1, 1) + m.get(3, 2) * mat.get(2, 1)));
    mat.set(3, 2, -(m.get(3, 0) * mat.get(0, 2) + m.get(3, 1) * mat.get(1, 2) + m.get(3, 2) * mat.get(2, 2)));
    mat.set(3, 3, 1.0);
    mat
}
