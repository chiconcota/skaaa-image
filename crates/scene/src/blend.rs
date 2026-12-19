//! How a layer combines with the layers already composited beneath it.

use serde::{Deserialize, Serialize};

/// The 13 blend modes the renderer must implement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlendMode {
    /// Plain source-over.
    #[default]
    Normal,
    /// `a * b`
    Multiply,
    /// `1 - (1 - a) * (1 - b)`
    Screen,
    /// Multiply or screen, chosen by the backdrop.
    Overlay,
    /// `min(a, b)`
    Darken,
    /// `max(a, b)`
    Lighten,
    /// `b / (1 - a)`
    ColorDodge,
    /// `1 - (1 - b) / a`
    ColorBurn,
    /// Like overlay with the operands swapped.
    HardLight,
    /// A gentler hard light.
    SoftLight,
    /// `|a - b|`
    Difference,
    /// `a + b - 2ab`
    Exclusion,
    /// `a + b`, clamped.
    Add,
}

impl BlendMode {
    /// Every mode, in declaration order. Used by the editor combo box.
    pub const ALL: [BlendMode; 13] = [
        BlendMode::Normal,
        BlendMode::Multiply,
        BlendMode::Screen,
        BlendMode::Overlay,
        BlendMode::Darken,
        BlendMode::Lighten,
        BlendMode::ColorDodge,
        BlendMode::ColorBurn,
        BlendMode::HardLight,
        BlendMode::SoftLight,
        BlendMode::Difference,
        BlendMode::Exclusion,
        BlendMode::Add,
    ];

    /// Stable JSON name, for menus and logs.
    pub const fn as_str(self) -> &'static str {
        match self {
            BlendMode::Normal => "normal",
            BlendMode::Multiply => "multiply",
            BlendMode::Screen => "screen",
            BlendMode::Overlay => "overlay",
            BlendMode::Darken => "darken",
            BlendMode::Lighten => "lighten",
            BlendMode::ColorDodge => "color_dodge",
            BlendMode::ColorBurn => "color_burn",
            BlendMode::HardLight => "hard_light",
            BlendMode::SoftLight => "soft_light",
            BlendMode::Difference => "difference",
            BlendMode::Exclusion => "exclusion",
            BlendMode::Add => "add",
        }
    }

    /// True for the default, so optional overrides can be skipped when saving.
    pub const fn is_default(self) -> bool {
        matches!(self, BlendMode::Normal)
    }
}
