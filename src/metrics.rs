//! Layout metrics for the FiveSeven font.
//!
//! `scale` is absolute: 1 is the 5×7 base. Native and smooth rendering occupy
//! the same layout box at the same scale.

use crate::glyph::{self, Glyph};

/// Base glyph width in source pixels.
pub const GLYPH_W: i32 = 5;
/// Base glyph height in source pixels.
pub const GLYPH_H: i32 = 7;
/// Descent in source pixels.
pub const DESCENT: i32 = 2;
/// Base line height.
pub const LINE_H: i32 = 10;
/// Base monospace advance.
pub const ADVANCE: i32 = 6;

/// How a glyph is rasterized.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RenderMode {
    /// Draw source pixels as solid blocks.
    Native = 0,
    /// Draw softened coverage masks.
    #[default]
    Smooth = 1,
}

impl RenderMode {
    /// Both supported modes.
    pub const ALL: [RenderMode; 2] = [RenderMode::Native, RenderMode::Smooth];

    /// Stable display name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Native => "Native",
            Self::Smooth => "Smooth",
        }
    }
}

/// Font metrics at scale 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontMetrics {
    /// Source cell width.
    pub cell_w: i32,
    /// Source cell height.
    pub cell_h: i32,
    /// Source line height.
    pub line_h: i32,
    /// Source descent.
    pub descent: i32,
}

/// Metrics at scale 1.
pub const fn metrics() -> FontMetrics {
    FontMetrics {
        cell_w: GLYPH_W,
        cell_h: GLYPH_H,
        line_h: LINE_H,
        descent: DESCENT,
    }
}

const fn scale_of(scale: i32) -> i32 {
    if scale < 1 {
        1
    } else {
        scale
    }
}

const fn bleed(scale: i32) -> i32 {
    if scale_of(scale) >= 2 {
        1
    } else {
        0
    }
}

/// Ink box plus its bleed ring, used for centering and row allocation.
pub fn glyph_height(scale: i32) -> i32 {
    GLYPH_H * scale_of(scale) + 2 * bleed(scale)
}

/// Full line box, including descent and the bleed ring.
pub fn line_height(scale: i32) -> i32 {
    let s = scale_of(scale);
    if s >= 2 {
        9 * s + 2 * bleed(scale)
    } else {
        LINE_H
    }
}

/// One monospace cell: ink + ring + one pixel of gap.
pub fn char_advance(scale: i32) -> i32 {
    let s = scale_of(scale);
    if s >= 2 {
        5 * s + 2 * bleed(scale) + 1
    } else {
        ADVANCE
    }
}

/// Scaled descent.
pub fn descent(scale: i32) -> i32 {
    DESCENT * scale_of(scale)
}

/// Native cell size `(width, height)` at a scale.
pub fn native_cell(scale: i32) -> (i32, i32) {
    let s = scale_of(scale);
    (GLYPH_W * s, GLYPH_H * s)
}

/// Monospace string width in pixels, without a trailing gap.
pub fn text_width(text: &str, scale: i32) -> i32 {
    let scale = scale_of(scale);
    let cells = text.chars().count() as i32;
    if cells <= 0 {
        0
    } else {
        cells * char_advance(scale) - 1
    }
}

fn prop_advance(glyph: &Glyph, scale: i32) -> i32 {
    let s = scale_of(scale);
    let ring = 2 * bleed(s);
    match glyph {
        Glyph::Text(t) if t.ink_w == 0 => 3 * s + ring,
        Glyph::Text(t) => t.ink_w as i32 * s + 1 + ring,
        Glyph::Missing => GLYPH_W * s + 1 + ring,
    }
}

/// Proportional advance of one character at a scale.
pub fn char_advance_prop(ch: char, scale: i32) -> i32 {
    prop_advance(&glyph::resolve(ch as u32), scale)
}

/// Proportional string width in pixels, without a trailing gap.
pub fn text_width_prop(text: &str, scale: i32) -> i32 {
    let scale = scale_of(scale);
    let sum: i32 = text
        .chars()
        .map(|c| prop_advance(&glyph::resolve(c as u32), scale))
        .sum();
    if sum <= 0 {
        0
    } else {
        sum - 1 - 2 * bleed(scale)
    }
}

/// Raw 5×7 row masks for a codepoint, or the missing-glyph box.
pub fn resolve_glyph(code: u32) -> [u8; 7] {
    glyph::lookup_fiveseven(code)
        .map(|g| g.rows)
        .unwrap_or(glyph::MISSING_ROWS)
}
