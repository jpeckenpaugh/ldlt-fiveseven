//! FiveSeven glyph store: Unicode lookup, 5×7 text glyphs, and derived metrics.
//!
//! The tables are generated from the ASCII-art sources in the wasm-fb showcase
//! repository. This crate intentionally contains no framebuffer, theme, icon,
//! or UI code.

include!("tables.rs");

/// Available bitmap fonts. Today there is exactly one.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Font {
    /// The FiveSeven 5×7 bitmap font.
    #[default]
    FiveSeven = 0,
}

impl Font {
    /// All available fonts.
    pub const ALL: [Font; 1] = [Font::FiveSeven];

    /// Stable display name.
    pub const fn name(self) -> &'static str {
        match self {
            Font::FiveSeven => "FiveSeven",
        }
    }
}

/// The active font. This crate has one font and no mutable global font state.
pub const fn font() -> Font {
    Font::FiveSeven
}

/// Missing-glyph box (5×7).
pub const MISSING_ROWS: [u8; 7] = [0x1F, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1F];

/// A 5×7 source glyph plus its metrics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextGlyph {
    /// Seven row masks; bit 4 is the leftmost of five columns.
    pub rows: [u8; 7],
    /// Rows to shift the glyph down for descenders, 0..=3.
    pub dy: u8,
    /// Leftmost inked column.
    pub lsb: u8,
    /// Inked column span; 0 for blank glyphs such as space.
    pub ink_w: u8,
    /// Index into the FiveSeven table, used as the smooth-cache key.
    pub index: u16,
}

/// A resolved codepoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    /// A text glyph.
    Text(TextGlyph),
    /// No glyph was found.
    Missing,
}

/// Resolve a Unicode scalar value using the FiveSeven table.
pub fn resolve(cp: u32) -> Glyph {
    lookup_fiveseven(cp)
        .map(Glyph::Text)
        .unwrap_or(Glyph::Missing)
}

/// Find the contiguous range containing `cp` and return its glyph index.
fn index_for(cp: u32) -> Option<usize> {
    let (mut lo, mut hi) = (0usize, FIVESEVEN_RANGES.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        let (first, last, base) = FIVESEVEN_RANGES[mid];
        if cp < first {
            hi = mid;
        } else if cp > last {
            lo = mid + 1;
        } else {
            return Some(base as usize + (cp - first) as usize);
        }
    }
    None
}

/// Look up a text glyph by Unicode scalar value.
pub fn lookup_fiveseven(cp: u32) -> Option<TextGlyph> {
    let idx = index_for(cp)?;
    let (rows, dy) = unpack_glyph(&FIVESEVEN_PACKED[idx]);
    let (lsb, ink_w) = derive_metrics(&rows);
    Some(TextGlyph {
        rows,
        dy,
        lsb,
        ink_w,
        index: idx as u16,
    })
}

/// Decode one packed glyph: 35 row bits (5 per row, LSB-first) plus 2 `dy` bits.
pub fn unpack_glyph(p: &[u8; 5]) -> ([u8; 7], u8) {
    let w = (p[0] as u64)
        | ((p[1] as u64) << 8)
        | ((p[2] as u64) << 16)
        | ((p[3] as u64) << 24)
        | ((p[4] as u64) << 32);
    let mut rows = [0u8; 7];
    for (r, row) in rows.iter_mut().enumerate() {
        *row = ((w >> (5 * r)) & 0x1F) as u8;
    }
    (rows, ((w >> 35) & 0x3) as u8)
}

/// Left bearing and ink width derived from the row masks.
pub fn derive_metrics(rows: &[u8; 7]) -> (u8, u8) {
    let mask = rows.iter().fold(0u8, |a, &r| a | r);
    if mask == 0 {
        return (0, 0);
    }
    let left = (0..5).find(|&c| mask & (1 << (4 - c)) != 0).unwrap_or(0);
    let right = (0..5)
        .rev()
        .find(|&c| mask & (1 << (4 - c)) != 0)
        .unwrap_or(4);
    (left as u8, (right - left + 1) as u8)
}
