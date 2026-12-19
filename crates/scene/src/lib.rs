//! Scene IR for Skaaa Image (layer L0, pure data).
//!
//! This crate is the single source of truth for a document. It does not draw,
//! does not read image files and does not know about `egui`. The editor and the
//! renderer both read and write [`Document`], which is what makes manual edits
//! lossless.
//!
//! See `.skai-ai/1-overview/scene_ir_spec.md` for the contract this crate
//! implements.

#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable
    )
)]

pub mod blend;
pub mod color;
pub mod content;
pub mod document;
pub mod error;
pub mod layer;
pub mod paint;
pub mod patch;
pub mod validate;

pub use blend::BlendMode;
pub use color::{Color, ColorError};
pub use content::{
    Align, Content, Fit, GroupContent, ImageContent, PathContent, ShapeContent, ShapeKind,
    TextContent,
};
pub use document::{Asset, Canvas, Document};
pub use error::{ErrorCode, PatchError, SceneError, ValidationError};
pub use layer::{Anchor, Layer, Mask, Transform};
pub use paint::{Cap, Fill, FillRule, GradientStop, Join, Shadow, Stroke};
pub use patch::PatchOp;
