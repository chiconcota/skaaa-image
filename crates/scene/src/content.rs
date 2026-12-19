//! What a layer actually draws: text, shape, image, path or a nested group.

use serde::{Deserialize, Serialize};

use crate::blend::BlendMode;
use crate::paint::{Fill, FillRule, Shadow, Stroke};

/// Horizontal alignment of a text block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    /// Ragged right.
    Left,
    /// Centred.
    #[default]
    Center,
    /// Ragged left.
    Right,
    /// Spread to both edges.
    Justify,
}

/// How an image is fitted into the layer bounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    /// Ignore the aspect ratio and fill the box.
    Stretch,
    /// Fill the box and crop the overflow.
    #[default]
    Cover,
    /// Fit inside the box, leaving empty space.
    Contain,
    /// Repeat at natural size.
    Tile,
}

/// The primitive a shape layer draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShapeKind {
    /// Rectangle, optionally with rounded corners.
    #[default]
    Rect,
    /// Ellipse inscribed in the layer bounds.
    Ellipse,
    /// A straight line from one edge to the other.
    Line,
    /// A regular polygon; see [`ShapeContent::sides`].
    Polygon,
}

/// A run of text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextContent {
    /// The characters to draw.
    pub text: String,
    /// Font family name, resolved through the bundled font catalog.
    pub font: String,
    /// Weight, `100..=900`.
    #[serde(default = "default_weight")]
    pub weight: u16,
    /// Whether to use the italic face.
    #[serde(default)]
    pub italic: bool,
    /// Font size in pixels.
    pub size: f64,
    /// Line spacing as a multiple of the font size.
    #[serde(default = "default_line_height")]
    pub line_height: f64,
    /// Extra space between characters, in pixels.
    #[serde(default)]
    pub letter_spacing: f64,
    /// Horizontal alignment.
    #[serde(default)]
    pub align: Align,
    /// Glyph fill.
    pub fill: Fill,
    /// Optional outline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<Stroke>,
    /// Optional drop shadow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow: Option<Shadow>,
}

const fn default_weight() -> u16 {
    400
}

const fn default_line_height() -> f64 {
    1.2
}

/// A geometric primitive.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShapeContent {
    /// Which primitive to draw.
    #[serde(default)]
    pub shape: ShapeKind,
    /// Corner radius in pixels, used by [`ShapeKind::Rect`].
    #[serde(default)]
    pub radius: f64,
    /// Number of sides, used by [`ShapeKind::Polygon`].
    #[serde(default = "default_sides")]
    pub sides: u32,
    /// Interior paint.
    pub fill: Fill,
    /// Optional outline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<Stroke>,
}

const fn default_sides() -> u32 {
    6
}

/// A bitmap taken from the document's asset list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageContent {
    /// Identifier of an entry in [`crate::Document::assets`].
    pub asset: String,
    /// How the bitmap fills the layer bounds.
    #[serde(default)]
    pub fit: Fit,
    /// Per-layer transparency on top of the layer opacity.
    #[serde(default = "one")]
    pub opacity: f64,
}

const fn one() -> f64 {
    1.0
}

/// An SVG path.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PathContent {
    /// Path data, `M`/`L`/`Q`/`C`/`Z` commands.
    pub d: String,
    /// Interior paint.
    pub fill: Fill,
    /// Optional outline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stroke: Option<Stroke>,
    /// Which points count as inside.
    #[serde(default)]
    pub fill_rule: FillRule,
}

/// A set of child layers drawn as one unit.
///
/// The group's [`crate::Layer::transform`] is pushed onto the transform stack
/// and therefore applies to every descendant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupContent {
    /// Identifiers of the layers drawn inside, in painting order.
    pub children: Vec<String>,
    /// Overrides the layer blend mode for the composited group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blend: Option<BlendMode>,
}

/// What a layer draws.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Content {
    /// A run of text.
    Text(TextContent),
    /// A geometric primitive.
    Shape(ShapeContent),
    /// A bitmap from the asset list.
    Image(ImageContent),
    /// A vector path.
    Path(PathContent),
    /// A nested group of layers.
    Group(GroupContent),
}

impl Content {
    /// Stable JSON name of the variant, for menus and error messages.
    pub const fn kind(&self) -> &'static str {
        match self {
            Content::Text(_) => "text",
            Content::Shape(_) => "shape",
            Content::Image(_) => "image",
            Content::Path(_) => "path",
            Content::Group(_) => "group",
        }
    }

    /// The children of a group, empty for every other variant.
    pub fn children(&self) -> &[String] {
        match self {
            Content::Group(group) => &group.children,
            _ => &[],
        }
    }
}
