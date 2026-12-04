//! A8: invalid scene input is an error value, never a panic or a huge
//! allocation. Owner: W3 scene.

use omni_core::CoreError;
use omni_scene::{build_world, load, SceneError, MAX_SCENE_BYTES};
use serde_json::{json, Value};

type Edit = dyn FnOnce(&mut Value);

fn base() -> Value {
    json!({
        "schema": "omni-scene",
        "version": 1,
        "name": "invalid-test",
        "world": { "min": [0, 0, 0], "max": [10, 10, 5] },
        "palette": ["#000000", "#ffffff"],
        "materials": [
            { "id": "m", "top": { "glyph": "#", "fg": 1, "bg": 0 },
              "side_x": { "glyph": "|", "fg": 1, "bg": 0 },
              "side_y": { "glyph": "-", "fg": 1, "bg": 0 } }
        ],
        "entities": [
            { "id": "a", "material": "m", "min": [1, 1, 0], "max": [2, 2, 1] },
            { "id": "b", "material": "m", "min": [3, 3, 0], "max": [4, 4, 1],
              "motion": { "type": "waypoints", "points": [[5, 5, 0]], "speed": 1 } }
        ]
    })
}

/// Loads and builds; returns the first error.
fn error_of(text: &str) -> SceneError {
    match load(text).and_then(|s| build_world(&s).map(|_| ())) {
        Ok(()) => panic!("expected an error for {:.200}", text),
        Err(e) => e,
    }
}

fn error_with(edit: impl FnOnce(&mut Value)) -> SceneError {
    let mut v = base();
    edit(&mut v);
    error_of(&v.to_string())
}

fn core_source(e: &SceneError) -> (&str, &CoreError) {
    match e {
        SceneError::Core { context, source } => (context, source),
        other => panic!("expected SceneError::Core, got {other:?}"),
    }
}

#[test]
fn base_scene_is_valid() {
    build_world(&load(&base().to_string()).unwrap()).unwrap();
}

#[test]
fn oversize_text_is_rejected_before_parsing() {
    // Not JSON at all: the size check must come first.
    let text = "x".repeat(MAX_SCENE_BYTES + 1);
    assert_eq!(
        error_of(&text),
        SceneError::TooLarge {
            len: MAX_SCENE_BYTES + 1,
            limit: MAX_SCENE_BYTES
        }
    );
}

#[test]
fn bad_json_is_rejected() {
    let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    for text in [
        "",
        "{",
        "[]",
        "null",
        "{\"schema\":",
        "{} trailing",
        deep.as_str(),
    ] {
        assert!(matches!(error_of(text), SceneError::Json(_)), "{text:.40}");
    }
    let valid = base().to_string();
    assert!(matches!(
        error_of(&format!("{valid} {{}}")),
        SceneError::Json(_)
    ));
}

#[test]
fn wrong_schema_or_version_is_rejected() {
    assert_eq!(
        error_with(|v| v["schema"] = json!("other")),
        SceneError::Schema("other".into())
    );
    assert_eq!(
        // v3 (ADR 0007) is the newest version; 4 is unknown.
        error_with(|v| v["version"] = json!(4)),
        SceneError::Version(4)
    );
    assert_eq!(
        error_with(|v| v["version"] = json!(0)),
        SceneError::Version(0)
    );
    // v2-only fields are refused in a v1 file, so v1 output cannot drift.
    assert_eq!(
        error_with(|v| {
            v["lights"] =
                json!([{ "pos": [0, 0, 1], "color": "#ffb060", "intensity": 1, "radius": 4 }])
        }),
        SceneError::NeedsV2("lights")
    );
    for bad in [json!(-1), json!("1"), json!(1.5), json!(5_000_000_000u64)] {
        assert!(matches!(
            error_with(|v| v["version"] = bad),
            SceneError::Json(_)
        ));
    }
}

#[test]
fn unknown_and_missing_fields_are_rejected() {
    let edits: Vec<Box<Edit>> = vec![
        Box::new(|v| v["extra"] = json!(1)),
        Box::new(|v| v["world"]["centre"] = json!([0, 0, 0])),
        Box::new(|v| v["materials"][0]["shine"] = json!(1)),
        Box::new(|v| v["materials"][0]["top"]["alpha"] = json!(1)),
        Box::new(|v| v["entities"][0]["colour"] = json!("red")),
        Box::new(|v| v["entities"][1]["motion"]["loop"] = json!(true)),
        Box::new(|v| v["entities"][1]["motion"]["type"] = json!("teleport")),
        Box::new(|v| v["entities"][0]["kind"] = json!("ghost")),
        Box::new(|v| v["camera"] = json!({ "fov": 60 })),
        Box::new(|v| v["frame"] = json!({ "depth": 3 })),
        Box::new(|v| {
            v.as_object_mut().unwrap().remove("entities");
        }),
        Box::new(|v| {
            v["materials"][0].as_object_mut().unwrap().remove("side_y");
        }),
        Box::new(|v| {
            v["entities"][0].as_object_mut().unwrap().remove("max");
        }),
        Box::new(|v| v["entities"][0]["min"] = json!([1, 1])),
        Box::new(|v| v["entities"][0]["min"] = json!([1, 1, 0, 0])),
        Box::new(|v| v["seed"] = json!(-1)),
    ];
    for (i, edit) in edits.into_iter().enumerate() {
        assert!(matches!(error_with(edit), SceneError::Json(_)), "edit #{i}");
    }
}

#[test]
fn duplicate_json_keys_are_rejected() {
    let text = base()
        .to_string()
        .replacen("\"version\":1", "\"version\":1,\"version\":1", 1);
    assert!(matches!(error_of(&text), SceneError::Json(_)));
}

#[test]
fn duplicate_ids_are_rejected() {
    assert_eq!(
        error_with(|v| {
            let m = v["materials"][0].clone();
            v["materials"].as_array_mut().unwrap().push(m);
        }),
        SceneError::DuplicateId("m".into())
    );
    assert_eq!(
        error_with(|v| v["entities"][1]["id"] = json!("a")),
        SceneError::DuplicateId("a".into())
    );
}

#[test]
fn unknown_material_reference_is_rejected() {
    assert_eq!(
        error_with(|v| v["entities"][1]["material"] = json!("marble")),
        SceneError::UnknownMaterial {
            entity: "b".into(),
            material: "marble".into()
        }
    );
}

#[test]
fn bad_colours_are_rejected() {
    for bad in [
        "#12345",
        "123456",
        "#gggggg",
        "#1234567",
        "",
        "#",
        "#12 456",
        "#１２３４",
    ] {
        assert_eq!(
            error_with(|v| v["palette"][1] = json!(bad)),
            SceneError::BadColor(bad.into()),
            "{bad:?}"
        );
    }
    assert!(matches!(
        error_with(|v| v["palette"][1] = json!(255)),
        SceneError::Json(_)
    ));
}

#[test]
fn bad_glyphs_are_rejected() {
    for bad in ["", "ab", "é", "字", "\t", "\n", "\u{7f}", "\u{0}"] {
        assert_eq!(
            error_with(|v| v["materials"][0]["side_x"]["glyph"] = json!(bad)),
            SceneError::BadGlyph(bad.into()),
            "{bad:?}"
        );
    }
    assert_eq!(
        error_with(|v| v["frame"] = json!({ "background": { "glyph": "..", "fg": 0, "bg": 0 } })),
        SceneError::BadGlyph("..".into())
    );
}

#[test]
fn bad_names_are_rejected() {
    let long = "n".repeat(65);
    for bad in ["", long.as_str(), "a\nb"] {
        assert_eq!(
            error_with(|v| v["name"] = json!(bad)),
            SceneError::BadName(bad.into())
        );
        assert_eq!(
            error_with(|v| v["materials"][0]["id"] = json!(bad)),
            SceneError::BadName(bad.into())
        );
        assert_eq!(
            error_with(|v| v["entities"][0]["id"] = json!(bad)),
            SceneError::BadName(bad.into())
        );
    }
    // 64 bytes is still fine.
    let mut v = base();
    v["entities"][0]["id"] = json!("n".repeat(64));
    build_world(&load(&v.to_string()).unwrap()).unwrap();
}

#[test]
fn bad_numbers_are_core_errors_with_context() {
    // 1e39 overflows f32 to infinity.
    let e = error_with(|v| v["entities"][1]["min"] = json!([1e39, 3, 0]));
    let (context, source) = core_source(&e);
    assert_eq!(context, "entities[1] \"b\"");
    assert!(matches!(source, CoreError::NonFinite { .. }));

    let e = error_with(|v| v["world"]["max"] = json!([1e6, 10, 5]));
    assert_eq!(core_source(&e).0, "world");
    assert!(matches!(core_source(&e).1, CoreError::OutOfRange { .. }));

    let e = error_with(|v| v["entities"][0]["max"] = json!([0.5, 2, 1]));
    assert_eq!(*core_source(&e).1, CoreError::InvalidAabb);

    let e = error_with(|v| v["entities"][0]["max"] = json!([2, 2, 50]));
    assert_eq!(*core_source(&e).1, CoreError::OutsideWorld);

    let e = error_with(|v| v["entities"][1]["motion"]["speed"] = json!(1e4));
    assert!(matches!(core_source(&e).1, CoreError::OutOfRange { .. }));

    let e = error_with(|v| v["entities"][1]["motion"]["points"] = json!([]));
    assert!(matches!(core_source(&e).1, CoreError::InvalidMotion { .. }));

    let e = error_with(|v| v["entities"][1]["motion"]["points"] = json!(vec![[5, 5, 0]; 65]));
    assert!(matches!(core_source(&e).1, CoreError::LimitExceeded { .. }));

    let e = error_with(|v| {
        v["entities"][1]["motion"] = json!({ "type": "linear", "velocity": [1e30, 0, 0] })
    });
    assert!(matches!(core_source(&e).1, CoreError::OutOfRange { .. }));

    // Out of the f64 range: rejected by the JSON parser itself.
    let text = base().to_string().replacen("[1,1,0]", "[1e400,1,0]", 1);
    assert!(matches!(error_of(&text), SceneError::Json(_)));
}

#[test]
fn bad_palette_indices_and_sizes_are_core_errors() {
    let e = error_with(|v| v["materials"][0]["top"]["fg"] = json!(9));
    assert_eq!(core_source(&e).0, "materials[0] \"m\"");
    assert_eq!(*core_source(&e).1, CoreError::InvalidPaletteIndex(9));

    assert!(matches!(
        error_with(|v| v["materials"][0]["top"]["fg"] = json!(300)),
        SceneError::Json(_)
    ));

    let e = error_with(|v| v["palette"] = json!([]));
    assert_eq!(*core_source(&e).1, CoreError::EmptyPalette);

    let e = error_with(|v| v["palette"] = json!(vec!["#000000"; 257]));
    assert!(matches!(core_source(&e).1, CoreError::LimitExceeded { .. }));

    let e =
        error_with(|v| v["frame"] = json!({ "background": { "glyph": " ", "fg": 0, "bg": 7 } }));
    assert_eq!(core_source(&e).0, "frame.background");
}

#[test]
fn bad_camera_and_frame_are_core_errors() {
    for camera in [
        json!({ "zoom": 0 }),
        json!({ "zoom": 1000 }),
        json!({ "pitch_deg": 0 }),
        json!({ "pitch_deg": 120 }),
        json!({ "char_aspect": 10 }),
        json!({ "yaw_deg": 1e39 }),
        json!({ "target": [1e39, 0, 0] }),
    ] {
        let e = error_with(|v| v["camera"] = camera.clone());
        assert_eq!(core_source(&e).0, "camera", "{camera}");
    }
    for frame in [json!({ "width": 0 }), json!({ "height": 2000 })] {
        let e = error_with(|v| v["frame"] = frame);
        assert!(matches!(
            core_source(&e).1,
            CoreError::InvalidGridSize { .. }
        ));
    }
    assert!(matches!(
        error_with(|v| v["frame"] = json!({ "width": 70000 })),
        SceneError::Json(_)
    ));
}

#[test]
fn too_many_entities_is_a_limit_error() {
    let limit = omni_core::Limits::HARD.max_entities;
    let mut v = base();
    v["entities"] = json!("ENTITIES");
    let mut list = String::from("[");
    for i in 0..=limit {
        if i > 0 {
            list.push(',');
        }
        list.push_str(&format!(
            r#"{{"id":"e{i}","material":"m","min":[0,0,0],"max":[1,1,1]}}"#
        ));
    }
    list.push(']');
    let text = v.to_string().replace("\"ENTITIES\"", &list);
    assert!(text.len() <= MAX_SCENE_BYTES);
    let e = error_of(&text);
    let (_, source) = core_source(&e);
    assert_eq!(
        *source,
        CoreError::LimitExceeded {
            what: "entities",
            limit
        }
    );
}

#[test]
fn too_many_materials_is_a_limit_error() {
    let e = error_with(|v| {
        let m = v["materials"][0].clone();
        let list = v["materials"].as_array_mut().unwrap();
        for i in 0..300 {
            let mut m = m.clone();
            m["id"] = json!(format!("m{i}"));
            list.push(m);
        }
    });
    assert!(matches!(core_source(&e).1, CoreError::LimitExceeded { .. }));
}
