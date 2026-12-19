//! Contract tests for the Scene IR: the approved fixture, the nine validation
//! codes, and the patch rules that protect manual edits.

use serde_json::{json, Value};
use skai_scene::{Content, Document, ErrorCode, PatchError, PatchOp};

fn fixture_path() -> String {
    format!("{}/../../tests/fixtures/poster_basic.json", env!("CARGO_MANIFEST_DIR"))
}

fn fixture() -> Document {
    Document::load(fixture_path()).expect("fixture should load")
}

fn build(value: Value) -> Document {
    Document::from_json(&value.to_string()).expect("document should parse")
}

fn codes(doc: &Document) -> Vec<ErrorCode> {
    doc.validate().into_iter().map(|error| error.code).collect()
}

fn one_layer(content: Value) -> Value {
    json!({
        "version": 1,
        "canvas": { "w": 100.0, "h": 100.0 },
        "layers": [{ "id": "a", "content": content }]
    })
}

#[test]
fn approved_fixture_is_valid() {
    let doc = fixture();
    assert!(doc.validate().is_empty(), "{:?}", doc.validate());
    assert_eq!(doc.layers.len(), 2);
    assert_eq!(doc.layers[1].display_name(), "Title");
}

#[test]
fn saving_twice_produces_identical_bytes() {
    let doc = fixture();
    let first = doc.to_json().expect("serialise");
    let second = doc.to_json().expect("serialise");
    assert_eq!(first, second);

    let reloaded = Document::from_json(&first).expect("reload");
    assert_eq!(doc, reloaded, "a document must survive a round trip unchanged");
}

#[test]
fn canvas_must_be_within_bounds() {
    let doc = build(json!({
        "version": 1,
        "canvas": { "w": 0.0, "h": 40000.0 },
        "layers": []
    }));
    let found = codes(&doc);
    assert_eq!(found.iter().filter(|code| **code == ErrorCode::E002).count(), 2);
}

#[test]
fn version_must_be_supported() {
    let doc = build(json!({ "version": 7, "canvas": { "w": 10.0, "h": 10.0 }, "layers": [] }));
    assert!(codes(&doc).contains(&ErrorCode::E001));
}

#[test]
fn layer_ids_must_be_unique() {
    let doc = build(json!({
        "version": 1,
        "canvas": { "w": 10.0, "h": 10.0 },
        "layers": [
            { "id": "same", "content": { "type": "shape", "fill": { "type": "none" } } },
            { "id": "same", "content": { "type": "shape", "fill": { "type": "none" } } }
        ]
    }));
    assert!(codes(&doc).contains(&ErrorCode::E003));
}

#[test]
fn a_child_cannot_have_two_parents() {
    let doc = build(json!({
        "version": 1,
        "canvas": { "w": 10.0, "h": 10.0 },
        "layers": [
            { "id": "child", "content": { "type": "shape", "fill": { "type": "none" } } },
            { "id": "g1", "content": { "type": "group", "children": ["child"] } },
            { "id": "g2", "content": { "type": "group", "children": ["child"] } }
        ]
    }));
    assert!(codes(&doc).contains(&ErrorCode::E003));
}

#[test]
fn image_layers_must_reference_a_declared_asset() {
    let doc = build(one_layer(json!({ "type": "image", "asset": "missing" })));
    assert!(codes(&doc).contains(&ErrorCode::E004));
}

#[test]
fn gradients_need_two_ascending_stops() {
    let one_stop = build(one_layer(json!({
        "type": "shape",
        "fill": { "type": "linear", "angle": 0.0, "stops": [{ "at": 0.0, "color": "#FF0000" }] }
    })));
    assert!(codes(&one_stop).contains(&ErrorCode::E006));

    let descending = build(one_layer(json!({
        "type": "shape",
        "fill": {
            "type": "linear",
            "angle": 0.0,
            "stops": [
                { "at": 0.9, "color": "#FF0000" },
                { "at": 0.1, "color": "#00FF00" }
            ]
        }
    })));
    assert!(codes(&descending).contains(&ErrorCode::E006));
}

#[test]
fn opacity_stays_in_range() {
    let doc = build(json!({
        "version": 1,
        "canvas": { "w": 10.0, "h": 10.0 },
        "layers": [{
            "id": "a",
            "opacity": 1.5,
            "content": { "type": "shape", "fill": { "type": "none" } }
        }]
    }));
    assert!(codes(&doc).contains(&ErrorCode::E007));
}

#[test]
fn group_children_must_exist() {
    let doc = build(one_layer(json!({ "type": "group", "children": ["ghost"] })));
    assert!(codes(&doc).contains(&ErrorCode::E008));
}

#[test]
fn group_cycles_are_reported() {
    let doc = build(json!({
        "version": 1,
        "canvas": { "w": 10.0, "h": 10.0 },
        "layers": [
            { "id": "a", "content": { "type": "group", "children": ["b"] } },
            { "id": "b", "content": { "type": "group", "children": ["a"] } }
        ]
    }));
    assert!(codes(&doc).contains(&ErrorCode::E009));
}

#[test]
fn font_resolution_is_optional_and_reported() {
    let doc = build(one_layer(json!({
        "type": "text",
        "text": "hi",
        "font": "Comic Sans",
        "size": 12.0,
        "fill": { "type": "none" }
    })));

    assert!(doc.validate().is_empty(), "structural check cannot resolve fonts");

    let found = doc.validate_with_fonts(|family| family == "Inter");
    assert!(found.iter().any(|error| error.code == ErrorCode::E005));
}

#[test]
fn patch_replaces_a_field() {
    let mut doc = fixture();
    doc.apply_patch(&[PatchOp::Replace {
        path: "/layers/1/content/size".to_owned(),
        value: json!(240.0),
    }])
    .expect("patch should apply");

    let Content::Text(text) = &doc.layers[1].content else {
        panic!("fixture layer 1 should be text");
    };
    assert_eq!(text.size, 240.0);
}

#[test]
fn patch_refuses_a_locked_field() {
    let mut doc = fixture();
    doc.layers[1].lock_field("content.size");

    let outcome = doc.apply_patch(&[PatchOp::Replace {
        path: "/layers/1/content/size".to_owned(),
        value: json!(999.0),
    }]);

    assert!(matches!(outcome, Err(PatchError::Locked { .. })));
    let Content::Text(text) = &doc.layers[1].content else {
        panic!("fixture layer 1 should be text");
    };
    assert_eq!(text.size, 220.0, "a refused patch must not change anything");
}

#[test]
fn a_locked_layer_cannot_be_deleted() {
    let mut doc = fixture();
    doc.layers[1].lock_field("content.text");

    let outcome = doc.apply_patch(&[PatchOp::Remove { path: "/layers/1".to_owned() }]);
    assert!(matches!(outcome, Err(PatchError::Locked { .. })));
    assert_eq!(doc.layers.len(), 2);
}

#[test]
fn patch_rolls_back_when_the_result_is_invalid() {
    let mut doc = fixture();
    let before = doc.to_json().expect("serialise");

    let outcome = doc.apply_patch(&[PatchOp::Replace {
        path: "/canvas/w".to_owned(),
        value: json!(0.0),
    }]);

    assert!(matches!(outcome, Err(PatchError::Invalid { .. })));
    assert_eq!(doc.to_json().expect("serialise"), before, "rollback must restore every byte");
}
