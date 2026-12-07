//! Pinhole camera and Gaussian covariance projection.

use crate::error::SplatError;
use crate::math::{self, Mat3, Vec3};

/// A right-handed pinhole camera looking from `position` towards `target`.
///
/// View depth increases along the view direction. Screen coordinates use a
/// top-left origin with `y` growing downwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub position: [f32; 3],
    pub target: [f32; 3],
    pub up: [f32; 3],
    pub fov_y_degrees: f32,
    pub near: f32,
    pub far: f32,
}

impl Camera {
    /// Builds a camera with a 60 degree vertical field of view.
    #[must_use]
    pub fn look_at(position: [f32; 3], target: [f32; 3]) -> Self {
        Self {
            position,
            target,
            up: [0.0, 1.0, 0.0],
            fov_y_degrees: 60.0,
            near: 0.01,
            far: 100.0,
        }
    }

    /// Overrides the vertical field of view in degrees.
    #[must_use]
    pub fn with_fov_y_degrees(mut self, degrees: f32) -> Self {
        self.fov_y_degrees = degrees;
        self
    }

    /// Overrides the near and far clip distances.
    #[must_use]
    pub fn with_clip(mut self, near: f32, far: f32) -> Self {
        self.near = near;
        self.far = far;
        self
    }

    /// Projects a world-space point to screen coordinates and view depth.
    #[must_use]
    pub fn project(&self, world: [f32; 3], width: u32, height: u32) -> Option<ProjectedPoint> {
        let view = self.view(width, height)?;
        Some(view.project(world))
    }

    /// View-space depth of a world-space point, without clipping.
    #[must_use]
    pub fn view_depth(&self, world: [f32; 3]) -> Option<f32> {
        let view = self.view(1, 1)?;
        Some(view.view_position(world)[2])
    }

    pub(crate) fn view(&self, width: u32, height: u32) -> Option<View> {
        if !(self.fov_y_degrees > 0.0 && self.fov_y_degrees < 180.0)
            || !self.near.is_finite()
            || !self.far.is_finite()
            || !self.far.is_finite()
            || !(self.near > 0.0)
            || !(self.far > self.near)
            || width == 0
            || height == 0
        {
            return None;
        }
        let position: Vec3 = self.position;
        if !math::is_finite3(position)
            || !math::is_finite3(self.target)
            || !math::is_finite3(self.up)
        {
            return None;
        }
        let forward = math::normalize(math::sub(self.target, position))?;
        let right = math::normalize(math::cross(forward, self.up))?;
        let up = math::cross(right, forward);
        let half_fov = self.fov_y_degrees.to_radians() * 0.5;
        let focal = (f32::from(u16::try_from(height).ok()?) * 0.5) / half_fov.tan();
        if !focal.is_finite() || focal <= 0.0 {
            return None;
        }
        Some(View {
            position,
            right,
            up,
            forward,
            focal,
            center_x: f32::from(u16::try_from(width).ok()?) * 0.5,
            center_y: f32::from(u16::try_from(height).ok()?) * 0.5,
            near: self.near,
        })
    }

    pub(crate) fn require_view(&self, width: u32, height: u32) -> Result<View, SplatError> {
        self.view(width, height).ok_or(SplatError::InvalidCamera {
            detail: "camera basis, field of view, or clip range is degenerate",
        })
    }
}

/// A projected point on the image plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectedPoint {
    pub x: f32,
    pub y: f32,
    pub depth: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct View {
    pub(crate) position: Vec3,
    pub(crate) right: Vec3,
    pub(crate) up: Vec3,
    pub(crate) forward: Vec3,
    pub(crate) focal: f32,
    pub(crate) center_x: f32,
    pub(crate) center_y: f32,
    pub(crate) near: f32,
}

impl View {
    pub(crate) fn view_position(&self, world: Vec3) -> Vec3 {
        let relative = math::sub(world, self.position);
        [
            math::dot(relative, self.right),
            math::dot(relative, self.up),
            math::dot(relative, self.forward),
        ]
    }

    pub(crate) fn project(&self, world: Vec3) -> ProjectedPoint {
        let position = self.view_position(world);
        self.project_view_position(position)
    }

    pub(crate) fn project_view_position(&self, position: Vec3) -> ProjectedPoint {
        let depth = position[2];
        if depth > self.near {
            let inverse = 1.0 / depth;
            ProjectedPoint {
                x: self.center_x + position[0] * self.focal * inverse,
                y: self.center_y - position[1] * self.focal * inverse,
                depth,
            }
        } else {
            ProjectedPoint {
                x: self.center_x,
                y: self.center_y,
                depth,
            }
        }
    }

    /// Projects a Gaussian's world covariance to a 2x2 screen covariance.
    ///
    /// This is the standard EWA Jacobian: rotate the covariance into view
    /// space, apply the perspective Jacobian at the projected centre, and add
    /// the low-pass filter term.
    pub(crate) fn project_covariance(
        &self,
        covariance: Mat3,
        view_position: Vec3,
    ) -> Option<[[f32; 2]; 2]> {
        let depth = view_position[2];
        if !(depth > self.near) {
            return None;
        }
        let rotation_rows = Mat3([self.right, self.up, self.forward]);
        let covariance_view = rotation_rows
            .mul(&covariance)
            .mul(&rotation_rows.transpose());
        let inverse_depth = 1.0 / depth;
        let focal_depth = self.focal * inverse_depth;
        let jacobian = [
            [
                focal_depth,
                0.0,
                -focal_depth * view_position[0] * inverse_depth,
            ],
            [
                0.0,
                focal_depth,
                -focal_depth * view_position[1] * inverse_depth,
            ],
        ];
        let mut projected = [[0.0_f32; 2]; 2];
        for row in 0..2 {
            let left = covariance_view.mul_vec(jacobian[row]);
            for column in 0..2 {
                projected[row][column] = math::dot(left, jacobian[column]);
            }
        }
        projected[0][0] += 0.3;
        projected[1][1] += 0.3;
        Some(projected)
    }
}
