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

    pub(crate) fn mul(&self, other: &Mat3) -> Mat3 {
        let mut out = [[0.0_f32; 3]; 3];
        for row in 0..3 {
            for column in 0..3 {
                out[row][column] = (0..3)
                    .map(|k| self.0[row][k] * other.0[k][column])
                    .sum();
            }
        }
        Mat3(out)
    }
}

/// Rotation matrix for a normalized `[x, y, z, w]` quaternion.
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
pub(crate) fn gaussian_covariance(scale: Vec3, rotation: [f32; 4]) -> Mat3 {
    let rotation = quaternion_to_mat3(rotation);
    let squared = [
        scale[0] * scale[0],
        scale[1] * scale[1],
        scale[2] * scale[2],
    ];
    let mut scaled = [[0.0_f32; 3]; 3];
    for row in 0..3 {
        for column in 0..3 {
            scaled[row][column] = rotation.0[row][column] * squared[column];
        }
    }
    Mat3(scaled).mul(&rotation.transpose())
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

pub(crate) fn sigmoid(value: f32) -> f32 {
    1.0 / (1.0 + (-value).exp())
}

pub(crate) fn logit(value: f32) -> f32 {
    let clamped = value.clamp(1e-6, 1.0 - 1e-6);
    (clamped / (1.0 - clamped)).ln()
}
