//! Colour values.
//!
//! Channels are stored as `u8` so a document round-trips through JSON byte for
//! byte: `f32` would quantise differently on save and break the determinism
//! promise. Conversion to linear light happens in the renderer, not here.

use std::fmt;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// An sRGB colour with straight (non-premultiplied) alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Color {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

/// Why a colour string was rejected.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ColorError {
    /// The string is not `#RRGGBB` or `#RRGGBBAA`.
    #[error("expected #RRGGBB or #RRGGBBAA, got {0:?}")]
    InvalidHex(String),
}

impl Color {
    /// Fully transparent black.
    pub const TRANSPARENT: Self = Self { r: 0, g: 0, b: 0, a: 0 };
    /// Opaque black.
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0, a: 255 };
    /// Opaque white.
    pub const WHITE: Self = Self { r: 255, g: 255, b: 255, a: 255 };

    /// Build a colour from straight channels.
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Build an opaque colour from straight channels.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Parse `#RRGGBB` or `#RRGGBBAA`; the leading `#` is optional.
    pub fn from_hex(raw: &str) -> Result<Self, ColorError> {
        let digits = raw.strip_prefix('#').unwrap_or(raw);
        if digits.len() != 6 && digits.len() != 8 {
            return Err(ColorError::InvalidHex(raw.to_owned()));
        }
        let mut channels = [0u8; 4];
        channels[3] = 255;
        for (slot, pair) in channels.iter_mut().zip(digits.as_bytes().chunks(2)) {
            let text = std::str::from_utf8(pair).map_err(|_| ColorError::InvalidHex(raw.to_owned()))?;
            *slot = u8::from_str_radix(text, 16).map_err(|_| ColorError::InvalidHex(raw.to_owned()))?;
        }
        let [r, g, b, a] = channels;
        Ok(Self { r, g, b, a })
    }

    /// Render back to `#RRGGBB`, adding `AA` only when the colour is not opaque.
    ///
    /// Uppercase and fixed width keep the saved document stable.
    pub fn to_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
        } else {
            format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
        }
    }

    /// Straight channels as `[r, g, b, a]`.
    pub fn channels(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }

    /// Straight channels normalised to `0.0..=1.0`, still sRGB encoded.
    pub fn to_srgb_f32(self) -> [f32; 4] {
        [
            f32::from(self.r) / 255.0,
            f32::from(self.g) / 255.0,
            f32::from(self.b) / 255.0,
            f32::from(self.a) / 255.0,
        ]
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

impl Serialize for Color {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct HexVisitor;

        impl Visitor<'_> for HexVisitor {
            type Value = Color;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a #RRGGBB or #RRGGBBAA colour string")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Color, E> {
                Color::from_hex(value).map_err(E::custom)
            }
        }

        deserializer.deserialize_str(HexVisitor)
    }
}
