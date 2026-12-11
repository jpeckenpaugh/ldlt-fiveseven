use ldlt_fiveseven::{lookup_fiveseven, resolve, Glyph, MISSING_ROWS};

#[test]
fn basic_latin_is_present() {
    for ch in ' '..='~' {
        assert!(
            lookup_fiveseven(ch as u32).is_some(),
            "missing U+{:04X}",
            ch as u32
        );
    }
}

#[test]
fn representative_metrics_are_stable() {
    let a = lookup_fiveseven('A' as u32).unwrap();
    assert!(a.ink_w > 0);
    assert_eq!(a.rows.len(), 7);

    let space = lookup_fiveseven(' ' as u32).unwrap();
    assert_eq!(space.ink_w, 0);

    let g = lookup_fiveseven('g' as u32).unwrap();
    assert!(g.dy > 0, "g should have a descender bump");
}

#[test]
fn unknown_codepoint_is_missing() {
    assert!(matches!(resolve(0x10FFFF), Glyph::Missing));
    assert_eq!(ldlt_fiveseven::resolve_glyph(0x10FFFF), MISSING_ROWS);
}
