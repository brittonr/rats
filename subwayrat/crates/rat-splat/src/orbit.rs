//! Typed orbit camera input for the Ratatui splat view.

use splat_core::Camera;

/// Orbit parameters around a target point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrbitCamera {
    pub target: [f32; 3],
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub fov_y_degrees: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            target: [0.0, 0.0, 0.0],
            distance: 4.0,
            yaw: 0.0,
            pitch: 0.0,
            fov_y_degrees: 55.0,
        }
    }
}

/// Backend-neutral camera intents; host adapters map keys or pointer drags.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SplatCameraInput {
    /// Add yaw and pitch deltas in radians.
    Orbit { yaw_delta: f32, pitch_delta: f32 },
    /// Multiply distance by `factor`; values above one move away.
    Zoom { factor: f32 },
    /// Restore [`OrbitCamera::default`].
    Reset,
}

const PITCH_LIMIT: f32 = 1.45;
const MIN_DISTANCE: f32 = 0.5;
const MAX_DISTANCE: f32 = 40.0;

impl OrbitCamera {
    /// Builds the projection for the current orbit.
    #[must_use]
    pub fn camera(&self) -> Camera {
        let cos_pitch = self.pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT).cos();
        let distance = self.distance.clamp(MIN_DISTANCE, MAX_DISTANCE);
        let position = [
            self.target[0] + distance * cos_pitch * self.yaw.sin(),
            self.target[1] + distance * self.pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT).sin(),
            self.target[2] + distance * cos_pitch * self.yaw.cos(),
        ];
        Camera::look_at(position, self.target)
            .with_fov_y_degrees(self.fov_y_degrees.clamp(10.0, 120.0))
            .with_clip(0.05, 200.0)
    }

    /// Applies one typed input, returning whether anything changed.
    pub fn apply(&mut self, input: SplatCameraInput) -> bool {
        match input {
            SplatCameraInput::Orbit {
                yaw_delta,
                pitch_delta,
            } => {
                if !yaw_delta.is_finite() || !pitch_delta.is_finite() {
                    return false;
                }
                self.yaw = (self.yaw + yaw_delta).rem_euclid(core::f32::consts::TAU);
                self.pitch = (self.pitch + pitch_delta).clamp(-PITCH_LIMIT, PITCH_LIMIT);
                yaw_delta != 0.0 || pitch_delta != 0.0
            }
            SplatCameraInput::Zoom { factor } => {
                if !factor.is_finite() || factor <= 0.0 {
                    return false;
                }
                let next = (self.distance * factor).clamp(MIN_DISTANCE, MAX_DISTANCE);
                let changed = next != self.distance;
                self.distance = next;
                changed
            }
            SplatCameraInput::Reset => {
                let default = Self::default();
                let changed = *self != default;
                *self = default;
                changed
            }
        }
    }
}
