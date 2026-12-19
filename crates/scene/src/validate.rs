//! Structural validation.
//!
//! Every problem is reported with a JSON pointer so the message can be handed
//! straight back to the model that produced the document.

use std::collections::{HashMap, HashSet};

use crate::content::Content;
use crate::document::{CURRENT_VERSION, Document, MAX_DIMENSION};
use crate::error::{ErrorCode, ValidationError};
use crate::paint::Fill;

/// Type alias for the optional font resolver used by the extended check.
type FontResolver<'a> = &'a mut dyn FnMut(&str) -> bool;

/// Structural checks only.
pub fn validate(doc: &Document) -> Vec<ValidationError> {
    check(doc, None)
}

/// Structural checks plus font resolution.
pub fn validate_with_fonts<F>(doc: &Document, resolve_font: F) -> Vec<ValidationError>
where
    F: FnMut(&str) -> bool,
{
    let mut resolve_font = resolve_font;
    check(doc, Some(&mut resolve_font))
}

fn check(doc: &Document, mut fonts: Option<FontResolver<'_>>) -> Vec<ValidationError> {
    let mut out = Vec::new();

    if doc.version != CURRENT_VERSION {
        out.push(ValidationError::new(
            ErrorCode::E001,
            "/version",
            format!("unsupported version {}, expected {CURRENT_VERSION}", doc.version),
        ));
    }

    check_size("w", doc.canvas.w, &mut out);
    check_size("h", doc.canvas.h, &mut out);
    if let Some(background) = &doc.canvas.background {
        check_fill(background, "/canvas/background", &mut out);
    }

    let mut seen: HashSet<&str> = HashSet::new();
    let mut parents: HashMap<&str, usize> = HashMap::new();

    for (index, layer) in doc.layers.iter().enumerate() {
        let base = format!("/layers/{index}");

        if layer.id.is_empty() {
            out.push(ValidationError::new(ErrorCode::E003, format!("{base}/id"), "layer id is empty"));
        } else if !seen.insert(layer.id.as_str()) {
            out.push(ValidationError::new(
                ErrorCode::E003,
                format!("{base}/id"),
                format!("layer id {:?} is used more than once", layer.id),
            ));
        }

        if !(0.0..=1.0).contains(&layer.opacity) {
            out.push(ValidationError::new(
                ErrorCode::E007,
                format!("{base}/opacity"),
                format!("opacity {} is outside 0.0..=1.0", layer.opacity),
            ));
        }

        if let Content::Text(text) = &layer.content {
            if text.font.is_empty() {
                out.push(ValidationError::new(
                    ErrorCode::E005,
                    format!("{base}/content/font"),
                    "font family is empty",
                ));
            } else if let Some(resolve) = fonts.as_deref_mut()
                && !resolve(&text.font)
            {
                out.push(ValidationError::new(
                    ErrorCode::E005,
                    format!("{base}/content/font"),
                    format!("font family {:?} is not available", text.font),
                ));
            }
        }
        check_content(doc, layer, &base, &mut out);

        for (slot, child) in layer.content.children().iter().enumerate() {
            let count = parents.entry(child.as_str()).or_insert(0);
            *count += 1;
            if *count > 1 {
                out.push(ValidationError::new(
                    ErrorCode::E003,
                    format!("{base}/content/children/{slot}"),
                    format!("layer {child:?} has more than one parent group"),
                ));
            }
        }
    }

    detect_cycles(doc, &mut out);
    out
}

fn check_size(field: &str, value: f64, out: &mut Vec<ValidationError>) {
    if !value.is_finite() || value <= 0.0 || value > MAX_DIMENSION {
        out.push(ValidationError::new(
            ErrorCode::E002,
            format!("/canvas/{field}"),
            format!("canvas {field} must be within 0.0..={MAX_DIMENSION}, got {value}"),
        ));
    }
}

fn check_content(
    doc: &Document,
    layer: &crate::layer::Layer,
    base: &str,
    out: &mut Vec<ValidationError>,
) {
    match &layer.content {
        Content::Text(text) => {
            check_fill(&text.fill, &format!("{base}/content/fill"), out);
        }
        Content::Shape(shape) => {
            check_fill(&shape.fill, &format!("{base}/content/fill"), out);
        }
        Content::Path(path) => {
            check_fill(&path.fill, &format!("{base}/content/fill"), out);
        }
        Content::Image(image) => {
            if doc.asset(&image.asset).is_none() {
                out.push(ValidationError::new(
                    ErrorCode::E004,
                    format!("{base}/content/asset"),
                    format!("asset {:?} is not declared in assets", image.asset),
                ));
            }
            if !(0.0..=1.0).contains(&image.opacity) {
                out.push(ValidationError::new(
                    ErrorCode::E007,
                    format!("{base}/content/opacity"),
                    format!("image opacity {} is outside 0.0..=1.0", image.opacity),
                ));
            }
        }
        Content::Group(group) => {
            for (slot, child) in group.children.iter().enumerate() {
                if doc.layer(child).is_none() {
                    out.push(ValidationError::new(
                        ErrorCode::E008,
                        format!("{base}/content/children/{slot}"),
                        format!("group child {child:?} does not exist"),
                    ));
                }
            }
        }
    }
}

fn check_fill(fill: &Fill, pointer: &str, out: &mut Vec<ValidationError>) {
    let Some(stops) = fill.stops() else {
        return;
    };
    if stops.len() < 2 {
        out.push(ValidationError::new(
            ErrorCode::E006,
            format!("{pointer}/stops"),
            format!("a gradient needs at least two stops, found {}", stops.len()),
        ));
        return;
    }
    for (index, pair) in stops.windows(2).enumerate() {
        let (low, high) = (&pair[0], &pair[1]);
        let ascending = matches!(low.at.partial_cmp(&high.at), Some(std::cmp::Ordering::Less));
        if !low.at.is_finite() || !high.at.is_finite() || !ascending {
            out.push(ValidationError::new(
                ErrorCode::E006,
                format!("{pointer}/stops/{}", index + 1),
                format!("stops must be ascending, found {} then {}", low.at, high.at),
            ));
        }
    }
}

/// Walk group edges and report any cycle.
fn detect_cycles(doc: &Document, out: &mut Vec<ValidationError>) {
    let index: HashMap<&str, usize> =
        doc.layers.iter().enumerate().map(|(slot, layer)| (layer.id.as_str(), slot)).collect();
    // 0 = unvisited, 1 = on the current path, 2 = finished.
    let mut state = vec![0u8; doc.layers.len()];

    for start in 0..doc.layers.len() {
        if state[start] != 0 {
            continue;
        }
        state[start] = 1;
        let mut stack: Vec<(usize, usize)> = vec![(start, 0)];

        while let Some((node, cursor)) = stack.pop() {
            let children = doc.layers[node].content.children();
            if cursor >= children.len() {
                state[node] = 2;
                continue;
            }
            stack.push((node, cursor + 1));
            let child = &children[cursor];
            let Some(&next) = index.get(child.as_str()) else {
                continue;
            };
            match state[next] {
                0 => {
                    state[next] = 1;
                    stack.push((next, 0));
                }
                1 => out.push(ValidationError::new(
                    ErrorCode::E009,
                    format!("/layers/{node}/content/children/{cursor}"),
                    format!("group cycle: {child:?} contains itself"),
                )),
                _ => {}
            }
        }
    }
}
