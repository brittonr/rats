//! Validated flexible-layout sizing constraints.

use serde::Deserialize;
use serde::Serialize;

#[path = "constraints/value.rs"]
mod value;
pub use value::AspectRatio;
pub use value::ConstraintError;
pub use value::LayoutFraction;
pub use value::PixelExtent;
pub use value::SizeValue;

/// Validated size constraints for a layout node.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawSizeConstraints")]
pub struct SizeConstraints {
    min_width: SizeValue,
    max_width: Option<SizeValue>,
    min_height: SizeValue,
    max_height: Option<SizeValue>,
    preferred_width: Option<SizeValue>,
    preferred_height: Option<SizeValue>,
    aspect_ratio: Option<AspectRatio>,
}

impl SizeConstraints {
    pub fn new() -> Self {
        let tenth = LayoutFraction::try_new(0.1).expect("default fraction is valid");
        Self {
            min_width: SizeValue::Percentage(tenth),
            max_width: None,
            min_height: SizeValue::Percentage(tenth),
            max_height: None,
            preferred_width: None,
            preferred_height: None,
            aspect_ratio: None,
        }
    }

    pub fn with_min_width(mut self, value: SizeValue) -> Result<Self, ConstraintError> {
        validate_order(value, self.max_width)?;
        self.min_width = value;
        Ok(self)
    }

    pub fn with_max_width(mut self, value: SizeValue) -> Result<Self, ConstraintError> {
        validate_order(self.min_width, Some(value))?;
        self.max_width = Some(value);
        Ok(self)
    }

    pub fn with_min_height(mut self, value: SizeValue) -> Result<Self, ConstraintError> {
        validate_order(value, self.max_height)?;
        self.min_height = value;
        Ok(self)
    }

    pub fn with_max_height(mut self, value: SizeValue) -> Result<Self, ConstraintError> {
        validate_order(self.min_height, Some(value))?;
        self.max_height = Some(value);
        Ok(self)
    }

    pub const fn with_preferred_width(mut self, value: SizeValue) -> Self {
        self.preferred_width = Some(value);
        self
    }

    pub const fn with_preferred_height(mut self, value: SizeValue) -> Self {
        self.preferred_height = Some(value);
        self
    }

    pub const fn with_aspect_ratio(mut self, ratio: AspectRatio) -> Self {
        self.aspect_ratio = Some(ratio);
        self
    }

    pub fn constrain(
        &self,
        width: f32,
        height: f32,
        parent_width: f32,
        parent_height: f32,
    ) -> Result<(f32, f32), ConstraintError> {
        let mut final_width = PixelExtent::try_new(width)?.get();
        let mut final_height = PixelExtent::try_new(height)?.get();
        let parent_width = PixelExtent::try_new(parent_width)?;
        let parent_height = PixelExtent::try_new(parent_height)?;

        let min_w = self.min_width.to_pixels(parent_width);
        final_width = final_width.max(min_w);
        if let Some(max_width) = self.max_width {
            final_width = final_width.min(max_width.to_pixels(parent_width));
        }

        let min_h = self.min_height.to_pixels(parent_height);
        final_height = final_height.max(min_h);
        if let Some(max_height) = self.max_height {
            final_height = final_height.min(max_height.to_pixels(parent_height));
        }

        if let Some(ratio) = self.aspect_ratio {
            let ratio = ratio.get();
            let current_ratio = final_width / final_height;
            if (current_ratio - ratio).abs() > 0.01 {
                if current_ratio > ratio {
                    final_width = final_height * ratio;
                } else {
                    final_height = final_width / ratio;
                }
                final_width = final_width.max(min_w);
                if let Some(max_width) = self.max_width {
                    final_width = final_width.min(max_width.to_pixels(parent_width));
                }
                final_height = final_height.max(min_h);
                if let Some(max_height) = self.max_height {
                    final_height = final_height.min(max_height.to_pixels(parent_height));
                }
            }
        }

        Ok((final_width, final_height))
    }
}

impl Default for SizeConstraints {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Deserialize)]
struct RawSizeConstraints {
    min_width: SizeValue,
    max_width: Option<SizeValue>,
    min_height: SizeValue,
    max_height: Option<SizeValue>,
    preferred_width: Option<SizeValue>,
    preferred_height: Option<SizeValue>,
    aspect_ratio: Option<AspectRatio>,
}

impl TryFrom<RawSizeConstraints> for SizeConstraints {
    type Error = ConstraintError;

    fn try_from(raw: RawSizeConstraints) -> Result<Self, Self::Error> {
        validate_order(raw.min_width, raw.max_width)?;
        validate_order(raw.min_height, raw.max_height)?;
        Ok(Self {
            min_width: raw.min_width,
            max_width: raw.max_width,
            min_height: raw.min_height,
            max_height: raw.max_height,
            preferred_width: raw.preferred_width,
            preferred_height: raw.preferred_height,
            aspect_ratio: raw.aspect_ratio,
        })
    }
}

fn validate_order(minimum: SizeValue, maximum: Option<SizeValue>) -> Result<(), ConstraintError> {
    let invalid = match (minimum, maximum) {
        (SizeValue::Percentage(min), Some(SizeValue::Percentage(max))) => min > max,
        (SizeValue::Pixels(min), Some(SizeValue::Pixels(max))) => min > max,
        _ => false,
    };
    if invalid {
        Err(ConstraintError::MinimumExceedsMaximum)
    } else {
        Ok(())
    }
}

/// Validated global layout constraints.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawLayoutConstraints")]
pub struct LayoutConstraints {
    min_zone_size: PixelExtent,
    gutter_size: PixelExtent,
    min_split_ratio: LayoutFraction,
    max_split_ratio: LayoutFraction,
    snap_to_edges: bool,
    snap_threshold: PixelExtent,
}

impl LayoutConstraints {
    pub fn new() -> Self {
        Self {
            min_zone_size: PixelExtent::try_new(50.0).expect("default is valid"),
            gutter_size: PixelExtent::try_new(6.0).expect("default is valid"),
            min_split_ratio: LayoutFraction::try_new(0.1).expect("default is valid"),
            max_split_ratio: LayoutFraction::try_new(0.9).expect("default is valid"),
            snap_to_edges: true,
            snap_threshold: PixelExtent::try_new(10.0).expect("default is valid"),
        }
    }

    pub fn constrain_split_ratio(&self, ratio: LayoutFraction) -> Result<LayoutFraction, ConstraintError> {
        LayoutFraction::try_new(ratio.get().clamp(self.min_split_ratio.get(), self.max_split_ratio.get()))
    }

    pub fn should_snap(&self, position: f32, edge: f32) -> Result<Option<f32>, ConstraintError> {
        if !position.is_finite() || !edge.is_finite() {
            return Err(ConstraintError::NonFinite);
        }
        if !self.snap_to_edges {
            return Ok(None);
        }
        if (position - edge).abs() <= self.snap_threshold.get() {
            Ok(Some(edge))
        } else {
            Ok(None)
        }
    }
}

impl Default for LayoutConstraints {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Deserialize)]
struct RawLayoutConstraints {
    min_zone_size: PixelExtent,
    gutter_size: PixelExtent,
    min_split_ratio: LayoutFraction,
    max_split_ratio: LayoutFraction,
    snap_to_edges: bool,
    snap_threshold: PixelExtent,
}

impl TryFrom<RawLayoutConstraints> for LayoutConstraints {
    type Error = ConstraintError;

    fn try_from(raw: RawLayoutConstraints) -> Result<Self, Self::Error> {
        if raw.min_split_ratio > raw.max_split_ratio {
            return Err(ConstraintError::MinimumExceedsMaximum);
        }
        Ok(Self {
            min_zone_size: raw.min_zone_size,
            gutter_size: raw.gutter_size,
            min_split_ratio: raw.min_split_ratio,
            max_split_ratio: raw.max_split_ratio,
            snap_to_edges: raw.snap_to_edges,
            snap_threshold: raw.snap_threshold,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_reject_nan_infinity_negative_and_overfull_inputs() {
        for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(LayoutFraction::try_new(invalid), Err(ConstraintError::NonFinite));
            assert_eq!(PixelExtent::try_new(invalid), Err(ConstraintError::NonFinite));
            assert_eq!(AspectRatio::try_new(invalid), Err(ConstraintError::NonFinite));
        }
        assert_eq!(LayoutFraction::try_new(1.1), Err(ConstraintError::OutOfRange));
        assert_eq!(PixelExtent::try_new(-1.0), Err(ConstraintError::Negative));
        assert_eq!(AspectRatio::try_new(0.0), Err(ConstraintError::NotPositive));
    }

    #[test]
    fn same_unit_minimum_cannot_exceed_maximum() {
        let result = SizeConstraints::new().with_max_width(SizeValue::percentage(0.05).unwrap());
        assert_eq!(result, Err(ConstraintError::MinimumExceedsMaximum));
    }

    #[test]
    fn invalid_geometry_fails_before_constraint_arithmetic() {
        let constraints = SizeConstraints::new();
        assert_eq!(constraints.constrain(f32::NAN, 10.0, 100.0, 100.0), Err(ConstraintError::NonFinite));
    }

    #[test]
    fn serde_rejects_invalid_nested_values_and_relations_atomically() {
        let invalid_value = r#"{"Percentage":2.0}"#;
        assert!(serde_json::from_str::<SizeValue>(invalid_value).is_err());

        let invalid_relation = r#"{
            "min_width":{"Percentage":0.8},
            "max_width":{"Percentage":0.2},
            "min_height":{"Percentage":0.1},
            "max_height":null,
            "preferred_width":null,
            "preferred_height":null,
            "aspect_ratio":null
        }"#;
        assert!(serde_json::from_str::<SizeConstraints>(invalid_relation).is_err());
    }
}
