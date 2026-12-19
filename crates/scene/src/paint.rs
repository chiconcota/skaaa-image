//! Paint description: fills, gradients, strokes and shadows.
//!
//! These types carry no rendering logic; they only describe what should be
//! painted so the renderer can stay free of schema knowledge.

use serde::{Deserialize, Serialize};

use crate::color::Color;

/// One colour stop of a gradient.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GradientStop {
    /// Position along the gradient, `0.0..=1.0`.
    pub at: f64,
    /// Colour at that position.
    pub color: Color,
}

/// How the inside of a shape, text run or path is filled.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Fill {
    /// A single flat colour.
    Solid {
        /// Fill colour.
        color: Color,
    },
    /// A straight-line gradient.
    Linear {
        /// Direction in degrees, clockwise from the positive x axis.
        angle: f64,
        /// At least two stops, ascending by `at`.
        stops: Vec<GradientStop>,
    },
    /// A circular gradient.
    Radial {
        /// Centre in normalised layer coordinates, `0.0..=1.0`.
        center: [f64; 2],
        /// Radius in normalised units.
        radius: f64,
        /// At least two stops, ascending by `at`.
        stops: Vec<GradientStop>,
    },
    /// Paint nothing.
    #[default]
    None,
}

impl Fill {
    /// The gradient stops, if this fill is a gradient.
    pub fn stops(&self) -> Option<&[GradientStop]> {
        match self {
            Fill::Linear { stops, .. } | Fill::Radial { stops, .. } => Some(stops),
            Fill::Solid { .. } | Fill::None => None,
        }
    }

    /// True when nothing would be painted.
    pub fn is_none(&self) -> bool {
        matches!(self, Fill::None)
    }
}

/// Line ending style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cap {
    /// Flat end exactly at the endpoint.
    #[default]
    Butt,
    /// Semicircle beyond the endpoint.
    Round,
    /// Square extending half the width beyond the endpoint.
    Square,
}

/// Line join style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Join {
    /// Extend the outer edges until they meet.
    #[default]
    Miter,
    /// Round off the corner.
    Round,
    /// Cut the corner flat.
    Bevel,
}

/// An outline drawn along the edge of a shape, text run or path.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stroke {
    /// Line width in pixels.
    pub width: f64,
    /// Line colour.
    pub color: Color,
    /// Line ending style.
    #[serde(default)]
    pub cap: Cap,
    /// Corner style.
    #[serde(default)]
    pub join: Join,
}

/// A drop shadow rendered behind the content.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shadow {
    /// Horizontal offset in pixels.
    pub dx: f64,
    /// Vertical offset in pixels.
    pub dy: f64,
    /// Blur radius in pixels; `0.0` gives a hard edge.
    pub blur: f64,
    /// Shadow colour, usually with alpha.
    pub color: Color,
}

/// Which points count as inside a path.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FillRule {
    /// A point is inside when a ray crosses an odd number of edges.
    #[default]
    Nonzero,
    /// A point is inside when the winding number is non-zero.
    Evenodd,
}
