//! Error types shared by loading, validation and patching.

use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Stable validation codes from `.skai-ai/1-overview/scene_ir_spec.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorCode {
    /// The document version is not supported.
    #[serde(rename = "E001")]
    E001,
    /// Canvas size is zero, negative or too large.
    #[serde(rename = "E002")]
    E002,
    /// A layer id is empty, duplicated, or has two parents.
    #[serde(rename = "E003")]
    E003,
    /// An image layer references an unknown asset.
    #[serde(rename = "E004")]
    E004,
    /// A font family cannot be resolved.
    #[serde(rename = "E005")]
    E005,
    /// A gradient has fewer than two stops or they are out of order.
    #[serde(rename = "E006")]
    E006,
    /// An opacity is outside `0.0..=1.0`.
    #[serde(rename = "E007")]
    E007,
    /// A group references a child that does not exist.
    #[serde(rename = "E008")]
    E008,
    /// Groups reference each other in a cycle.
    #[serde(rename = "E009")]
    E009,
}

impl ErrorCode {
    /// The code as written in the spec.
    pub const fn as_str(self) -> &'static str {
        match self {
            ErrorCode::E001 => "E001",
            ErrorCode::E002 => "E002",
            ErrorCode::E003 => "E003",
            ErrorCode::E004 => "E004",
            ErrorCode::E005 => "E005",
            ErrorCode::E006 => "E006",
            ErrorCode::E007 => "E007",
            ErrorCode::E008 => "E008",
            ErrorCode::E009 => "E009",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One problem found by [`crate::Document::validate`].
///
/// `pointer` is a JSON pointer into the document so the message can be handed
/// straight back to the model that produced it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationError {
    /// Which rule was broken.
    pub code: ErrorCode,
    /// Where, as a JSON pointer such as `/layers/3/content/size`.
    pub pointer: String,
    /// Short human-readable explanation.
    pub message: String,
}

impl ValidationError {
    /// Build an error.
    pub fn new(code: ErrorCode, pointer: impl Into<String>, message: impl Into<String>) -> Self {
        Self { code, pointer: pointer.into(), message: message.into() }
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}: {}", self.code, self.pointer, self.message)
    }
}

/// Failure while reading or writing a document.
#[derive(Debug, thiserror::Error)]
pub enum SceneError {
    /// The file could not be read or written.
    #[error("cannot access {}: {source}", path.display())]
    Io {
        /// File involved.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The file is not a valid document.
    #[error("invalid document at {}: {source}", path.display())]
    Json {
        /// File involved.
        path: PathBuf,
        /// Underlying error.
        source: serde_json::Error,
    },
    /// The text handed to [`crate::Document::from_json`] is not a document.
    #[error("invalid document: {0}")]
    Parse(serde_json::Error),
}

/// Failure while applying a JSON patch.
#[derive(Debug, thiserror::Error)]
pub enum PatchError {
    /// The path would change a field the human protected.
    #[error("{pointer} is locked ({field})")]
    Locked {
        /// Path the patch tried to touch.
        pointer: String,
        /// The locked field that covers it.
        field: String,
    },
    /// The pointer is malformed or does not resolve.
    #[error("cannot resolve patch path {pointer}")]
    BadPointer {
        /// Path as written.
        pointer: String,
    },
    /// A `test` operation did not match the document.
    #[error("test failed at {pointer}")]
    TestFailed {
        /// Path as written.
        pointer: String,
    },
    /// The patch produced a document that does not validate; nothing changed.
    #[error("patch produced an invalid document: {errors:?}")]
    Invalid {
        /// Everything wrong with the result.
        errors: Vec<ValidationError>,
    },
    /// The document could not be converted to or from JSON.
    #[error("document conversion failed: {0}")]
    Serde(String),
}
