use ldlt_fiveseven::{
    char_advance, char_advance_prop, glyph_height, line_height, native_cell, text_width,
    text_width_prop,
};

#[test]
fn monospace_width_scales() {
    let one = text_width("AB", 1);
    let two = text_width("AB", 2);
    assert_eq!(one, 2 * char_advance(1) - 1);
    assert!(two > one);
}

#[test]
fn proportional_width_is_no_wider_than_monospace_for_narrow_text() {
    let mono = text_width("ii", 2);
    let prop = text_width_prop("ii", 2);
    assert!(prop <= mono);
}

#[test]
fn layout_boxes_scale() {
    assert_eq!(native_cell(1), (5, 7));
    assert_eq!(native_cell(3), (15, 21));
    assert_eq!(glyph_height(1), 7);
    assert_eq!(line_height(1), 10);
    assert!(line_height(2) > line_height(1));
    assert!(char_advance_prop('i', 2) > 0);
}

#[test]
fn scale_zero_is_clamped_to_one() {
    assert_eq!(text_width("A", 0), text_width("A", 1));
    assert_eq!(native_cell(0), native_cell(1));
}
