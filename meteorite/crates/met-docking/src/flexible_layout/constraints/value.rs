//! Finite numeric values used by flexible-layout constraints.

use serde::Deserialize;
use serde::Serialize;

/// Stable layout-value validation failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintError {
    NonFinite,
    Negative,
    NotPositive,
    OutOfRange,
    MinimumExceedsMaximum,
}

impl std::fmt::Display for ConstraintError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::NonFinite => "layout value must be finite",
            Self::Negative => "layout value must be nonnegative",
            Self::NotPositive => "layout value must be positive",
            Self::OutOfRange => "layout fraction must be in 0.0..=1.0",
            Self::MinimumExceedsMaximum => "layout minimum must not exceed maximum",
        })
    }
}

impl std::error::Error for ConstraintError {}

/// Finite fraction in inclusive `0.0..=1.0`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "f32", into = "f32")]
pub struct LayoutFraction(f32);

impl LayoutFraction {
    pub fn try_new(value: f32) -> Result<Self, ConstraintError> {
        if !value.is_finite() {
            return Err(ConstraintError::NonFinite);
        }
        if !(0.0..=1.0).contains(&value) {
            return Err(ConstraintError::OutOfRange);
        }
        Ok(Self(value))
    }

    pub const fn get(self) -> f32 {
        self.0
    }
}

impl TryFrom<f32> for LayoutFraction {
    type Error = ConstraintError;

    fn try_from(value: f32) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}

impl From<LayoutFraction> for f32 {
    fn from(value: LayoutFraction) -> Self {
        value.get()
    }
}

/// Finite nonnegative pixel extent.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "f32", into = "f32")]
pub struct PixelExtent(f32);

impl PixelExtent {
    pub fn try_new(value: f32) -> Result<Self, ConstraintError> {
        if !value.is_finite() {
            return Err(ConstraintError::NonFinite);
        }
        if value < 0.0 {
            return Err(ConstraintError::Negative);
        }
        Ok(Self(value))
    }

    pub const fn get(self) -> f32 {
        self.0
    }
}

impl TryFrom<f32> for PixelExtent {
    type Error = ConstraintError;

    fn try_from(value: f32) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}

impl From<PixelExtent> for f32 {
    fn from(value: PixelExtent) -> Self {
        value.get()
    }
}

/// Finite positive width-to-height ratio.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "f32", into = "f32")]
pub struct AspectRatio(f32);

impl AspectRatio {
    pub fn try_new(value: f32) -> Result<Self, ConstraintError> {
        if !value.is_finite() {
            return Err(ConstraintError::NonFinite);
        }
        if value <= 0.0 {
            return Err(ConstraintError::NotPositive);
        }
        Ok(Self(value))
    }

    pub const fn get(self) -> f32 {
        self.0
    }
}

impl TryFrom<f32> for AspectRatio {
    type Error = ConstraintError;

    fn try_from(value: f32) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}

impl From<AspectRatio> for f32 {
    fn from(value: AspectRatio) -> Self {
        value.get()
    }
}

/// Size value that is either a validated parent fraction or pixel extent.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SizeValue {
    Percentage(LayoutFraction),
    Pixels(PixelExtent),
}

impl SizeValue {
    pub fn percentage(value: f32) -> Result<Self, ConstraintError> {
        LayoutFraction::try_new(value).map(Self::Percentage)
    }

    pub fn pixels(value: f32) -> Result<Self, ConstraintError> {
        PixelExtent::try_new(value).map(Self::Pixels)
    }

    pub fn to_pixels(self, parent_size: PixelExtent) -> f32 {
        match self {
            Self::Percentage(value) => parent_size.get() * value.get(),
            Self::Pixels(value) => value.get(),
        }
    }

    pub fn to_percentage(self, parent_size: PixelExtent) -> Option<LayoutFraction> {
        match self {
            Self::Percentage(value) => Some(value),
            Self::Pixels(_) if parent_size.get() == 0.0 => None,
            Self::Pixels(value) => LayoutFraction::try_new(value.get() / parent_size.get()).ok(),
        }
    }
}
