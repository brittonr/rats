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

    /// Computes the screen-space footprint of a Gaussian for GPU instancing.
    ///
    /// Uses the same EWA covariance projection and low-pass term as the CPU
    /// rasterizer, so a shader fed this footprint draws the same Gaussian.
    /// Returns `None` for non-finite input, primitives at or behind the near
    /// plane, or a degenerate (sub-1e-9 determinant) projection.
    #[must_use]
    pub fn gaussian_footprint(
        &self,
        position: [f32; 3],
        scale: [f32; 3],
        rotation: [f32; 4],
        width: u32,
        height: u32,
    ) -> Option<GaussianFootprint> {
        let view = self.view(width, height)?;
        view.gaussian_footprint(position, scale, rotation)
    }

    /// View-space depth of a world-space point, without clipping.
    #[must_use]
    pub fn view_depth(&self, world: [f32; 3]) -> Option<f32> {
        let view = self.view(1, 1)?;
        Some(view.view_position(world)[2])
    }

    /// The orthonormal view basis and projection scale for `width`x`height`.
    ///
    /// Returns `None` for a degenerate camera, field of view, clip range or
    /// viewport, matching every other projection entry point.
    #[must_use]
    pub fn view_basis(&self, width: u32, height: u32) -> Option<ViewBasis> {
        let view = self.view(width, height)?;
        Some(ViewBasis {
            position: view.position,
            right: view.right,
            up: view.up,
            forward: view.forward,
            focal: view.focal,
            center: [view.center_x, view.center_y],
            near: view.near,
            far: self.far,
        })
    }

    pub(crate) fn view(&self, width: u32, height: u32) -> Option<View> {
        let valid_fov = self.fov_y_degrees > 0.0 && self.fov_y_degrees < 180.0;
        let valid_clip = self.near.is_finite()
            && self.far.is_finite()
            && self.near > 0.0
            && self.far > self.near;
        if !valid_fov || !valid_clip || width == 0 || height == 0 {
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
        debug_assert!(width > 0 && height > 0);
        debug_assert!(self.far > self.near);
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

/// The camera's orthonormal view basis and projection scale.
///
/// Exposed so GPU backends transform vertices and build projection uniforms
/// from the same numbers the CPU rasterizer uses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewBasis {
    /// Camera position in world space.
    pub position: [f32; 3],
    /// Unit screen-right axis.
    pub right: [f32; 3],
    /// Unit screen-up axis.
    pub up: [f32; 3],
    /// Unit view direction.
    pub forward: [f32; 3],
    /// Focal length in pixels.
    pub focal: f32,
    /// Image centre in pixels.
    pub center: [f32; 2],
    /// Near clip distance.
    pub near: f32,
    /// Far clip distance.
    pub far: f32,
}

impl ViewBasis {
    /// Transforms a world point into view space (`x` right, `y` up, `z` depth).
    #[must_use]
    pub fn view_position(&self, world: [f32; 3]) -> [f32; 3] {
        let relative = [
            world[0] - self.position[0],
            world[1] - self.position[1],
            world[2] - self.position[2],
        ];
        [
            crate::math::dot(relative, self.right),
            crate::math::dot(relative, self.up),
            crate::math::dot(relative, self.forward),
        ]
    }
}

/// Screen-space instance data for one Gaussian.
///
/// This is the shared source of truth for the CPU rasterizer and the GPU
/// instanced-quad path: `center`, `conic` and `radius` describe exactly the
/// Gaussian the CPU raster evaluates, so a shader can reproduce it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaussianFootprint {
    /// Pixel-space centre, top-left origin with `y` growing downwards.
    pub center: [f32; 2],
    /// View depth in world units.
    pub depth: f32,
    /// Upper-triangular inverse screen covariance `(a, b, c)`; the fragment
    /// exponent is `-0.5 * (a dx^2 + 2 b dx dy + c dy^2)`.
    pub conic: [f32; 3],
    /// Three-sigma radius of the largest eigenvalue, in pixels, before the
    /// pixel-grid ceiling the CPU loop applies.
    pub radius: f32,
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
    #[inline]
    pub(crate) fn view_position(&self, world: Vec3) -> Vec3 {
        let relative = math::sub(world, self.position);
        [
            math::dot(relative, self.right),
            math::dot(relative, self.up),
            math::dot(relative, self.forward),
        ]
    }

    #[inline]
    pub(crate) fn view_depth(&self, world: Vec3) -> f32 {
        let relative = math::sub(world, self.position);
        math::dot(relative, self.forward)
    }

    pub(crate) fn project(&self, world: Vec3) -> ProjectedPoint {
        let position = self.view_position(world);
        self.project_view_position(position)
    }

    #[inline]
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
    #[inline]
    pub(crate) fn project_covariance(
        &self,
        covariance: Mat3,
        view_position: Vec3,
    ) -> Option<[[f32; 2]; 2]> {
        debug_assert!(self.focal > 0.0);
        let depth = view_position[2];
        if !depth.is_finite() || depth <= self.near {
            return None;
        }
        debug_assert!(depth > 0.0);
        let rotation_rows = Mat3([self.right, self.up, self.forward]);
        let covariance_view = rotation_rows
            .mul(&covariance)
            .mul(&rotation_rows.transpose());
        let inverse_depth = 1.0 / depth;
        let focal_depth = self.focal * inverse_depth;
        let j0 = [
            focal_depth,
            0.0,
            -focal_depth * view_position[0] * inverse_depth,
        ];
        let j1 = [
            0.0,
            focal_depth,
            -focal_depth * view_position[1] * inverse_depth,
        ];
        let left0 = covariance_view.mul_vec(j0);
        let left1 = covariance_view.mul_vec(j1);
        Some([
            [math::dot(left0, j0) + 0.3, math::dot(left0, j1)],
            [math::dot(left1, j0), math::dot(left1, j1) + 0.3],
        ])
    }

    #[inline]
    pub(crate) fn gaussian_footprint(
        &self,
        position: Vec3,
        scale: Vec3,
        rotation: [f32; 4],
    ) -> Option<GaussianFootprint> {
        debug_assert!(self.focal > 0.0);
        if !math::is_finite3(position) || !math::is_finite3(scale) {
            return None;
        }
        let view_position = self.view_position(position);
        if !view_position[2].is_finite() || view_position[2] <= self.near {
            return None;
        }
        let projected = self.project_view_position(view_position);
        if !projected.x.is_finite() || !projected.y.is_finite() {
            return None;
        }
        self.gaussian_footprint_from_projected(view_position, projected, scale, rotation)
    }

    #[inline]
    pub(crate) fn gaussian_footprint_from_projected(
        &self,
        view_position: Vec3,
        projected: ProjectedPoint,
        scale: Vec3,
        rotation: [f32; 4],
    ) -> Option<GaussianFootprint> {
        debug_assert!(view_position[2] > self.near);
        let covariance = math::gaussian_covariance(scale, math::normalize_quaternion(rotation));
        let projected_covariance = self.project_covariance(covariance, view_position)?;
        let a = projected_covariance[0][0];
        let b = projected_covariance[0][1];
        let c = projected_covariance[1][1];
        let determinant = a * c - b * b;
        if !determinant.is_finite() || determinant <= 1.0e-9 {
            return None;
        }
        let trace = a + c;
        let discriminant = ((a - c) * (a - c) + 4.0 * b * b).sqrt();
        let largest_eigenvalue = 0.5 * (trace + discriminant);
        if !largest_eigenvalue.is_finite() || largest_eigenvalue <= 0.0 {
            return None;
        }
        let radius = 3.0 * largest_eigenvalue.sqrt();
        debug_assert!(determinant > 1.0e-9);
        Some(GaussianFootprint {
            center: [projected.x, projected.y],
            depth: view_position[2],
            conic: [c / determinant, -b / determinant, a / determinant],
            radius,
        })
    }
}
