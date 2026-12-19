//! JSON Patch (RFC 6902 subset) with field locking and atomic rollback.
//!
//! The model is only ever allowed to send a patch, never a whole document, so
//! manual edits survive refinement. Fields listed in a layer's `locked_fields`
//! reject any operation that reaches them.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::document::Document;
use crate::error::PatchError;

/// One operation of a patch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum PatchOp {
    /// Insert or overwrite.
    Add {
        /// JSON pointer, for example `/layers/2/content/size`.
        path: String,
        /// Value to insert.
        value: Value,
    },
    /// Delete an existing value.
    Remove {
        /// JSON pointer of the value to delete.
        path: String,
    },
    /// Overwrite an existing value.
    Replace {
        /// JSON pointer of the value to replace.
        path: String,
        /// Replacement value.
        value: Value,
    },
    /// Assert that a value equals `value`; changes nothing.
    Test {
        /// JSON pointer to check.
        path: String,
        /// Expected value.
        value: Value,
    },
}

impl PatchOp {
    /// The pointer this operation addresses.
    pub fn path(&self) -> &str {
        match self {
            PatchOp::Add { path, .. }
            | PatchOp::Remove { path }
            | PatchOp::Replace { path, .. }
            | PatchOp::Test { path, .. } => path,
        }
    }
}

/// Apply `ops` to `doc` atomically.
///
/// The document is replaced only when every operation applies, no locked field
/// is touched, and the result validates. On any failure `doc` is untouched.
pub(crate) fn apply_patch(doc: &mut Document, ops: &[PatchOp]) -> Result<(), PatchError> {
    let original = doc.clone();
    let mut value =
        serde_json::to_value(&original).map_err(|error| PatchError::Serde(error.to_string()))?;

    for op in ops {
        guard_locks(&original, op.path())?;
        apply_one(&mut value, op)?;
    }

    let updated: Document =
        serde_json::from_value(value).map_err(|error| PatchError::Serde(error.to_string()))?;

    let errors = updated.validate();
    if !errors.is_empty() {
        return Err(PatchError::Invalid { errors });
    }

    *doc = updated;
    Ok(())
}

/// Reject any operation that reaches a protected field.
fn guard_locks(doc: &Document, path: &str) -> Result<(), PatchError> {
    let segments = segments(path)?;
    if segments.first().map(String::as_str) != Some("layers") {
        return Ok(());
    }
    let Some(index) = segments.get(1) else {
        return Ok(());
    };
    if index == "-" {
        return Ok(());
    }
    let Ok(slot) = index.parse::<usize>() else {
        return Ok(());
    };
    let Some(layer) = doc.layers.get(slot) else {
        return Ok(());
    };
    if layer.locked_fields.is_empty() {
        return Ok(());
    }

    let rest: Vec<&str> = segments[2..].iter().map(String::as_str).collect();
    for locked in &layer.locked_fields {
        let parts: Vec<&str> = locked.split('.').collect();
        let covers_field = rest.len() >= parts.len() && rest[..parts.len()] == parts[..];
        // Touching the layer itself would discard every protected field.
        if covers_field || rest.is_empty() {
            return Err(PatchError::Locked {
                pointer: path.to_owned(),
                field: locked.clone(),
            });
        }
    }
    Ok(())
}

/// Split a JSON pointer into unescaped segments.
fn segments(path: &str) -> Result<Vec<String>, PatchError> {
    if !path.starts_with('/') {
        return Err(PatchError::BadPointer { pointer: path.to_owned() });
    }
    Ok(path[1..]
        .split('/')
        .map(|part| part.replace("~1", "/").replace("~0", "~"))
        .collect())
}

fn bad(path: &str) -> PatchError {
    PatchError::BadPointer { pointer: path.to_owned() }
}

fn apply_one(root: &mut Value, op: &PatchOp) -> Result<(), PatchError> {
    match op {
        PatchOp::Add { path, value } => add(root, path, value.clone()),
        PatchOp::Remove { path } => remove(root, path),
        PatchOp::Replace { path, value } => {
            let target = resolve_mut(root, path)?;
            *target = value.clone();
            Ok(())
        }
        PatchOp::Test { path, value } => {
            if resolve(root, path)? == value {
                Ok(())
            } else {
                Err(PatchError::TestFailed { pointer: path.clone() })
            }
        }
    }
}

fn resolve<'a>(root: &'a Value, path: &str) -> Result<&'a Value, PatchError> {
    let mut current = root;
    for segment in segments(path)? {
        current = match current {
            Value::Object(map) => map.get(&segment).ok_or_else(|| bad(path))?,
            Value::Array(items) => {
                let index: usize = segment.parse().map_err(|_| bad(path))?;
                items.get(index).ok_or_else(|| bad(path))?
            }
            _ => return Err(bad(path)),
        };
    }
    Ok(current)
}

fn resolve_mut<'a>(root: &'a mut Value, path: &str) -> Result<&'a mut Value, PatchError> {
    let mut current = root;
    for segment in segments(path)? {
        current = match current {
            Value::Object(map) => map.get_mut(&segment).ok_or_else(|| bad(path))?,
            Value::Array(items) => {
                let index: usize = segment.parse().map_err(|_| bad(path))?;
                items.get_mut(index).ok_or_else(|| bad(path))?
            }
            _ => return Err(bad(path)),
        };
    }
    Ok(current)
}

fn add(root: &mut Value, path: &str, value: Value) -> Result<(), PatchError> {
    let all = segments(path)?;
    let Some((last, parents)) = all.split_last() else {
        return Err(bad(path));
    };
    if parents.is_empty() {
        *root = value;
        return Ok(());
    }
    let parent = resolve_mut(root, &format!("/{}", parents.join("/")))?;
    match parent {
        Value::Object(map) => {
            map.insert(last.clone(), value);
            Ok(())
        }
        Value::Array(items) => {
            if last == "-" {
                items.push(value);
                return Ok(());
            }
            let index: usize = last.parse().map_err(|_| bad(path))?;
            if index > items.len() {
                return Err(bad(path));
            }
            items.insert(index, value);
            Ok(())
        }
        _ => Err(bad(path)),
    }
}

fn remove(root: &mut Value, path: &str) -> Result<(), PatchError> {
    let all = segments(path)?;
    let Some((last, parents)) = all.split_last() else {
        return Err(bad(path));
    };
    if parents.is_empty() {
        return Err(bad(path));
    }
    let parent = resolve_mut(root, &format!("/{}", parents.join("/")))?;
    match parent {
        Value::Object(map) => {
            map.remove(last).map(|_| ()).ok_or_else(|| bad(path))
        }
        Value::Array(items) => {
            let index: usize = last.parse().map_err(|_| bad(path))?;
            if index >= items.len() {
                return Err(bad(path));
            }
            items.remove(index);
            Ok(())
        }
        _ => Err(bad(path)),
    }
}
