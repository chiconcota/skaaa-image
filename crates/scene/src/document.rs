//! The document itself: canvas, assets and the flat list of layers.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{PatchError, SceneError, ValidationError};
use crate::layer::Layer;
use crate::paint::Fill;
use crate::patch::PatchOp;

/// The only document version this build understands.
pub const CURRENT_VERSION: u32 = 1;

/// Largest accepted canvas edge, in pixels.
pub const MAX_DIMENSION: f64 = 16_384.0;

/// The page being designed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Canvas {
    /// Width in pixels.
    pub w: f64,
    /// Height in pixels.
    pub h: f64,
    /// Resolution used when exporting for print.
    #[serde(default = "default_dpi")]
    pub dpi: f64,
    /// Paint behind every layer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<Fill>,
}

const fn default_dpi() -> f64 {
    96.0
}

impl Canvas {
    /// Build a canvas of the given size in pixels.
    pub fn new(w: f64, h: f64) -> Self {
        Self { w, h, dpi: default_dpi(), background: None }
    }
}

/// A file on disk an image layer can reference.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    /// Identifier used by [`crate::ImageContent::asset`].
    pub id: String,
    /// Path relative to the project directory.
    pub path: String,
    /// Content hash, used to notice a swapped file.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sha256: String,
    /// Natural width in pixels.
    pub w: u32,
    /// Natural height in pixels.
    pub h: u32,
}

/// A complete design.
///
/// The editor and the renderer both work on this type, which is what keeps
/// manual edits lossless: there is no intermediate representation to drift.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Document {
    /// Schema version, see [`CURRENT_VERSION`].
    pub version: u32,
    /// Page size and background.
    pub canvas: Canvas,
    /// Bitmaps referenced by image layers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assets: Vec<Asset>,
    /// Layers, in painting order: the first one is drawn first.
    pub layers: Vec<Layer>,
}

impl Document {
    /// An empty document of the given size.
    pub fn new(w: f64, h: f64) -> Self {
        Self { version: CURRENT_VERSION, canvas: Canvas::new(w, h), assets: Vec::new(), layers: Vec::new() }
    }

    /// Read a document from disk.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, SceneError> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path)
            .map_err(|source| SceneError::Io { path: path.to_path_buf(), source })?;
        serde_json::from_str(&text)
            .map_err(|source| SceneError::Json { path: path.to_path_buf(), source })
    }

    /// Write the document as pretty JSON with a trailing newline.
    ///
    /// Field order is fixed by the structs, so saving the same document twice
    /// produces the same bytes and diffs stay readable.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), SceneError> {
        let path = path.as_ref();
        let mut text = serde_json::to_string_pretty(self)
            .map_err(|source| SceneError::Json { path: PathBuf::from(path), source })?;
        text.push('\n');
        std::fs::write(path, text)
            .map_err(|source| SceneError::Io { path: PathBuf::from(path), source })
    }

    /// Parse a document from a string.
    pub fn from_json(text: &str) -> Result<Self, SceneError> {
        serde_json::from_str(text).map_err(SceneError::Parse)
    }

    /// Serialise to pretty JSON, without a trailing newline.
    pub fn to_json(&self) -> Result<String, SceneError> {
        serde_json::to_string_pretty(self)
            .map_err(|source| SceneError::Json { path: PathBuf::new(), source })
    }

    /// Structural checks. An empty result means the document can be rendered.
    ///
    /// Font families cannot be resolved here without pulling the text engine
    /// into this crate; see [`Document::validate_with_fonts`].
    pub fn validate(&self) -> Vec<ValidationError> {
        crate::validate::validate(self)
    }

    /// Structural checks plus font resolution.
    ///
    /// `resolve_font` returns whether a family name is available.
    pub fn validate_with_fonts<F>(&self, resolve_font: F) -> Vec<ValidationError>
    where
        F: FnMut(&str) -> bool,
    {
        crate::validate::validate_with_fonts(self, resolve_font)
    }

    /// Apply a JSON patch atomically.
    ///
    /// The document is only replaced when every operation applies, the result
    /// validates, and no operation touches a locked field.
    pub fn apply_patch(&mut self, ops: &[PatchOp]) -> Result<(), PatchError> {
        crate::patch::apply_patch(self, ops)
    }

    /// Look a layer up by id.
    pub fn layer(&self, id: &str) -> Option<&Layer> {
        self.layers.iter().find(|layer| layer.id == id)
    }

    /// Look a layer up by id, mutably.
    pub fn layer_mut(&mut self, id: &str) -> Option<&mut Layer> {
        self.layers.iter_mut().find(|layer| layer.id == id)
    }

    /// Position of a layer in painting order.
    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.layers.iter().position(|layer| layer.id == id)
    }

    /// Look an asset up by id.
    pub fn asset(&self, id: &str) -> Option<&Asset> {
        self.assets.iter().find(|asset| asset.id == id)
    }
}
