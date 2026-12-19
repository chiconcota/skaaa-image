//! Layers, transforms and masks.

use serde::{Deserialize, Serialize};

use crate::blend::BlendMode;
use crate::content::Content;

/// The point of a layer that its position refers to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    /// Top-left corner.
    TopLeft,
    /// Top edge centre.
    Top,
    /// Top-right corner.
    TopRight,
    /// Left edge centre.
    Left,
    /// Centre of the layer.
    #[default]
    Center,
    /// Right edge centre.
    Right,
    /// Bottom-left corner.
    BottomLeft,
    /// Bottom edge centre.
    Bottom,
    /// Bottom-right corner.
    BottomRight,
}

impl Anchor {
    /// All anchors, in declaration order. Used by the editor picker.
    pub const ALL: [Anchor; 9] = [
        Anchor::TopLeft,
        Anchor::Top,
        Anchor::TopRight,
        Anchor::Left,
        Anchor::Center,
        Anchor::Right,
        Anchor::BottomLeft,
        Anchor::Bottom,
        Anchor::BottomRight,
    ];

    /// Offset from the layer centre, in units of half the layer size.
    ///
    /// `Center` is `(0.0, 0.0)`; `TopLeft` is `(-1.0, -1.0)`.
    pub const fn factors(self) -> (f64, f64) {
        match self {
            Anchor::TopLeft => (-1.0, -1.0),
            Anchor::Top => (0.0, -1.0),
            Anchor::TopRight => (1.0, -1.0),
            Anchor::Left => (-1.0, 0.0),
            Anchor::Center => (0.0, 0.0),
            Anchor::Right => (1.0, 0.0),
            Anchor::BottomLeft => (-1.0, 1.0),
            Anchor::Bottom => (0.0, 1.0),
            Anchor::BottomRight => (1.0, 1.0),
        }
    }
}

/// Where a layer sits, how big it is and how it is turned.
///
/// Coordinates are relative to the parent layer: the canvas for a top-level
/// layer, the parent group for a nested one.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transform {
    /// Horizontal position in pixels.
    #[serde(default)]
    pub x: f64,
    /// Vertical position in pixels.
    #[serde(default)]
    pub y: f64,
    /// Horizontal scale, `1.0` leaves it unchanged.
    #[serde(default = "one")]
    pub scale_x: f64,
    /// Vertical scale, `1.0` leaves it unchanged.
    #[serde(default = "one")]
    pub scale_y: f64,
    /// Rotation in degrees, clockwise.
    #[serde(default)]
    pub rotation: f64,
    /// Which point `x`/`y` refers to.
    #[serde(default)]
    pub anchor: Anchor,
}

const fn one() -> f64 {
    1.0
}

impl Default for Transform {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, scale_x: 1.0, scale_y: 1.0, rotation: 0.0, anchor: Anchor::Center }
    }
}

/// A shape used to cut a layer.
///
/// The mask lives in the layer's own space, so moving or rotating the layer
/// carries the mask with it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Mask {
    /// An ellipse inscribed in the layer bounds.
    Ellipse,
    /// A rectangle covering the layer bounds.
    Rect {
        /// Corner radius in pixels.
        #[serde(default)]
        radius: f64,
    },
    /// An SVG path in layer coordinates.
    Path {
        /// Path data, `M`/`L`/`Q`/`C`/`Z` commands.
        d: String,
    },
}

/// One element of the document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    /// Unique identifier; referenced by group children and patches.
    pub id: String,
    /// Display name; falls back to [`Layer::id`] when empty.
    #[serde(default, rename = "name")]
    pub label: String,
    /// Whether the layer is drawn at all.
    #[serde(default = "yes")]
    pub visible: bool,
    /// Whether the editor refuses to drag or resize it.
    #[serde(default)]
    pub locked: bool,
    /// Overall transparency, `0.0..=1.0`.
    #[serde(default = "one")]
    pub opacity: f64,
    /// How it combines with what is already drawn.
    #[serde(default)]
    pub blend: BlendMode,
    /// Placement relative to the parent.
    #[serde(default)]
    pub transform: Transform,
    /// What is drawn.
    pub content: Content,
    /// JSON pointers (relative to this layer) the AI must not touch.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locked_fields: Vec<String>,
    /// Optional cut-out shape, in layer space.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<Mask>,
}

const fn yes() -> bool {
    true
}

impl Layer {
    /// Name to show in the layers panel.
    pub fn display_name(&self) -> &str {
        if self.label.is_empty() { &self.id } else { &self.label }
    }

    /// Whether `field` (a dotted path such as `transform.x`) is protected.
    pub fn is_locked_field(&self, field: &str) -> bool {
        self.locked_fields.iter().any(|locked| locked == field)
    }

    /// Mark a field as protected, ignoring duplicates.
    pub fn lock_field(&mut self, field: impl Into<String>) {
        let field = field.into();
        if !self.is_locked_field(&field) {
            self.locked_fields.push(field);
        }
    }

    /// Release a previously protected field.
    pub fn unlock_field(&mut self, field: &str) {
        self.locked_fields.retain(|locked| locked != field);
    }
}
