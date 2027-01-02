//! Small deterministic vector and matrix helpers for the CPU pipelines.
//!
//! The public data types use plain `[f32; 3]` arrays; this module is internal
//! glue and intentionally keeps the operation set minimal.

pub(crate) type Vec3 = [f32; 3];

pub(crate) fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn scale(v: Vec3, factor: f32) -> Vec3 {
    [v[0] * factor, v[1] * factor, v[2] * factor]
}

pub(crate) fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn length(v: Vec3) -> f32 {
    dot(v, v).sqrt()
}

pub(crate) fn normalize(v: Vec3) -> Option<Vec3> {
    let len = length(v);
    if !len.is_finite() || len <= f32::EPSILON {
        return None;
    }
    Some(scale(v, 1.0 / len))
}

pub(crate) fn is_finite3(v: Vec3) -> bool {
    v.iter().all(|value| value.is_finite())
}

/// Row-major 3x3 matrix.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mat3(pub(crate) [[f32; 3]; 3]);

impl Mat3 {
    pub(crate) fn mul_vec(&self, v: Vec3) -> Vec3 {
        [
            self.0[0][0] * v[0] + self.0[0][1] * v[1] + self.0[0][2] * v[2],
            self.0[1][0] * v[0] + self.0[1][1] * v[1] + self.0[1][2] * v[2],
            self.0[2][0] * v[0] + self.0[2][1] * v[1] + self.0[2][2] * v[2],
        ]
    }

    pub(crate) fn transpose(&self) -> Mat3 {
        Mat3([
            [self.0[0][0], self.0[1][0], self.0[2][0]],
            [self.0[0][1], self.0[1][1], self.0[2][1]],
            [self.0[0][2], self.0[1][2], self.0[2][2]],
        ])
    }

    #[inline]
    pub(crate) fn mul(&self, other: &Mat3) -> Mat3 {
        let a = &self.0;
        let b = &other.0;
        debug_assert_eq!(a.len(), 3);
        debug_assert_eq!(b.len(), 3);
        Mat3([
            [
                a[0][0] * b[0][0] + a[0][1] * b[1][0] + a[0][2] * b[2][0],
                a[0][0] * b[0][1] + a[0][1] * b[1][1] + a[0][2] * b[2][1],
                a[0][0] * b[0][2] + a[0][1] * b[1][2] + a[0][2] * b[2][2],
            ],
            [
                a[1][0] * b[0][0] + a[1][1] * b[1][0] + a[1][2] * b[2][0],
                a[1][0] * b[0][1] + a[1][1] * b[1][1] + a[1][2] * b[2][1],
                a[1][0] * b[0][2] + a[1][1] * b[1][2] + a[1][2] * b[2][2],
            ],
            [
                a[2][0] * b[0][0] + a[2][1] * b[1][0] + a[2][2] * b[2][0],
                a[2][0] * b[0][1] + a[2][1] * b[1][1] + a[2][2] * b[2][1],
                a[2][0] * b[0][2] + a[2][1] * b[1][2] + a[2][2] * b[2][2],
            ],
        ])
    }
}

/// Rotation matrix for a normalized `[x, y, z, w]` quaternion.
#[inline]
pub(crate) fn quaternion_to_mat3(rotation: [f32; 4]) -> Mat3 {
    let [x, y, z, w] = rotation;
    let xx = x * x;
    let yy = y * y;
    let zz = z * z;
    let xy = x * y;
    let xz = x * z;
    let yz = y * z;
    let wx = w * x;
    let wy = w * y;
    let wz = w * z;
    Mat3([
        [1.0 - 2.0 * (yy + zz), 2.0 * (xy - wz), 2.0 * (xz + wy)],
        [2.0 * (xy + wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz - wx)],
        [2.0 * (xz - wy), 2.0 * (yz + wx), 1.0 - 2.0 * (xx + yy)],
    ])
}

/// World-space covariance `R * diag(scale^2) * R^T` of a Gaussian.
#[inline]
pub(crate) fn gaussian_covariance(scale: Vec3, rotation: [f32; 4]) -> Mat3 {
    let rotation = quaternion_to_mat3(rotation);
    let r = &rotation.0;
    let s0 = scale[0] * scale[0];
    let s1 = scale[1] * scale[1];
    let s2 = scale[2] * scale[2];
    let scaled = Mat3([
        [r[0][0] * s0, r[0][1] * s1, r[0][2] * s2],
        [r[1][0] * s0, r[1][1] * s1, r[1][2] * s2],
        [r[2][0] * s0, r[2][1] * s1, r[2][2] * s2],
    ]);
    scaled.mul(&rotation.transpose())
}

/// Normalizes `[x, y, z, w]`, returning the identity quaternion for bad input.
pub(crate) fn normalize_quaternion(rotation: [f32; 4]) -> [f32; 4] {
    let length_squared = rotation.iter().map(|value| value * value).sum::<f32>();
    if !length_squared.is_finite() || length_squared <= f32::EPSILON {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let inverse = 1.0 / length_squared.sqrt();
    [
        rotation[0] * inverse,
        rotation[1] * inverse,
        rotation[2] * inverse,
        rotation[3] * inverse,
    ]
}

/// Standard spherical-harmonics degree-0 constant.
pub(crate) const SH_C0: f32 = 0.282_094_79;

const SH_C1: f32 = 0.488_602_5;
const SH_C2: [f32; 5] = [
    1.092_548_4,
    -1.092_548_4,
    0.315_391_57,
    -1.092_548_4,
    0.546_274_2,
];
const SH_C3: [f32; 7] = [
    -0.590_043_6,
    2.890_611_4,
    -0.457_045_8,
    0.373_176_33,
    -0.457_045_8,
    1.445_305_7,
    -0.590_043_6,
];

/// Rest real-SH basis for degrees 1 to 3, in 3DGS coefficient order.
///
/// `direction` points from the camera toward the primitive. Entries above the
/// requested degree stay zero, matching the stored coefficient layout.
pub(crate) fn sh_rest_basis(direction: Vec3, degree: u8) -> [f32; 15] {
    debug_assert!(degree <= crate::primitive::SH_MAX_DEGREE);
    let mut basis = [0.0_f32; 15];
    let Some(direction) = normalize(direction) else {
        return basis;
    };
    let [x, y, z] = direction;
    basis[0] = -SH_C1 * y;
    basis[1] = SH_C1 * z;
    basis[2] = -SH_C1 * x;
    let xx = x * x;
    let yy = y * y;
    let zz = z * z;
    let xy = x * y;
    let yz = y * z;
    let xz = x * z;
    if degree >= 2 {
        basis[3] = SH_C2[0] * xy;
        basis[4] = SH_C2[1] * yz;
        basis[5] = SH_C2[2] * (2.0 * zz - xx - yy);
        basis[6] = SH_C2[3] * xz;
        basis[7] = SH_C2[4] * (xx - yy);
    }
    if degree >= 3 {
        basis[8] = SH_C3[0] * y * (3.0 * xx - yy);
        basis[9] = SH_C3[1] * xy * z;
        basis[10] = SH_C3[2] * y * (4.0 * zz - xx - yy);
        basis[11] = SH_C3[3] * z * (2.0 * zz - 3.0 * xx - 3.0 * yy);
        basis[12] = SH_C3[4] * x * (4.0 * zz - xx - yy);
        basis[13] = SH_C3[5] * z * (xx - yy);
        basis[14] = SH_C3[6] * x * (xx - 3.0 * yy);
    }
    debug_assert!(basis[0].is_finite());
    basis
}

pub(crate) fn sigmoid(value: f32) -> f32 {
    1.0 / (1.0 + (-value).exp())
}

pub(crate) fn logit(value: f32) -> f32 {
    let clamped = value.clamp(1e-6, 1.0 - 1e-6);
    (clamped / (1.0 - clamped)).ln()
}
