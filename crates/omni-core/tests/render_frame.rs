//! CharacterFrame export tests (A1, A7): text rows and serde availability.

use omni_core::{Cell, CharacterFrame, GridSize, ObjectId, Rgb};

#[test]
fn empty_frame_text_is_rows_of_spaces_each_ending_in_newline() {
    let frame = CharacterFrame::new(GridSize::new(3, 2)).unwrap();
    assert_eq!(frame.to_text(), "   \n   \n");
}

#[test]
fn text_is_row_major_with_row_zero_first() {
    let mut frame = CharacterFrame::new(GridSize::new(4, 3)).unwrap();
    let w = 4;
    for (i, cell) in frame.cells_mut().iter_mut().enumerate() {
        cell.glyph = b'a' + (i % w) as u8 + (i / w) as u8 * 10;
    }
    assert_eq!(frame.to_text(), "abcd\nklmn\nuvwx\n");
    assert_eq!(frame.cell(1, 2).unwrap().glyph, b'v');
    assert!(frame.cell(4, 0).is_none() && frame.cell(0, 3).is_none());
}

#[test]
fn non_printable_glyphs_are_exported_as_question_marks() {
    let mut frame = CharacterFrame::new(GridSize::new(4, 1)).unwrap();
    for (cell, g) in frame.cells_mut().iter_mut().zip([0x00, 0x1F, 0x7F, 0xFF]) {
        cell.glyph = g;
    }
    assert_eq!(frame.to_text(), "????\n");
}

#[test]
fn single_cell_and_max_size_frames_export() {
    let one = CharacterFrame::new(GridSize::new(1, 1)).unwrap();
    assert_eq!(one.to_text(), " \n");
    let big = CharacterFrame::new(GridSize::new(1024, 1024)).unwrap();
    let text = big.to_text();
    assert_eq!(text.len(), 1025 * 1024);
    assert_eq!(text.lines().count(), 1024);
}

#[test]
fn invalid_sizes_are_errors() {
    for (w, h) in [(0, 1), (1, 0), (1025, 1), (1, 1025)] {
        assert!(CharacterFrame::new(GridSize::new(w, h)).is_err());
    }
}

#[test]
fn clear_resets_depth_and_object() {
    let mut frame = CharacterFrame::new(GridSize::new(2, 2)).unwrap();
    frame.cells_mut()[0] = Cell {
        glyph: b'#',
        fg: Rgb::new(1, 2, 3),
        bg: Rgb::new(4, 5, 6),
        depth: 1.5,
        object: Some(ObjectId(7)),
    };
    let bg = Cell::empty(Rgb::new(9, 9, 9), Rgb::new(0, 0, 1));
    frame.clear(bg);
    assert!(frame.cells().iter().all(|c| *c == bg));
    assert!(bg.depth.is_infinite() && bg.object.is_none() && bg.glyph == b' ');
}

/// JSON export: with the `serde` feature the frame and its cells (depth and
/// object id included, as the debug view) implement `Serialize`. The JSON
/// text itself is produced by serde_json in omni-cli.
#[cfg(feature = "serde")]
#[test]
fn frame_and_cell_are_serializable_with_serde_feature() {
    fn assert_serialize<T: serde::Serialize>() {}
    assert_serialize::<CharacterFrame>();
    assert_serialize::<Cell>();
    assert_serialize::<Option<ObjectId>>();
}
