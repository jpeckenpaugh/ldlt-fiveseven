//! A deterministic, `no_std` 5×7 bitmap font and coverage-mask rasterizer.
//!
//! This crate contains glyph data, Unicode lookup, layout metrics, and the
//! native/smooth glyph masks. It does not contain a framebuffer, theme, icons,
//! or UI. Callers draw the returned pixels or masks into their own surface.

#![cfg_attr(not(test), no_std)]
#![allow(unsafe_code)]
#![allow(clippy::needless_range_loop)]

pub mod glyph;
pub mod metrics;
pub mod smooth;

pub use glyph::{
    derive_metrics, font, lookup_fiveseven, resolve, unpack_glyph, Font, Glyph, TextGlyph,
    FIVESEVEN_GLYPH_COUNT, FIVESEVEN_PACKED, FIVESEVEN_RANGES, MISSING_ROWS,
};
pub use metrics::{
    char_advance, char_advance_prop, descent, glyph_height, line_height, metrics, native_cell,
    resolve_glyph, text_width, text_width_prop, FontMetrics, RenderMode, ADVANCE, DESCENT, GLYPH_H,
    GLYPH_W, LINE_H,
};
pub use smooth::{
    glyph as smooth_glyph, glyph_avg2, glyph_avg3, glyph_avg4, glyph_avg5, glyph_avg6, glyph_avg7,
    glyph_avg8, mask_h, mask_w, row_bytes, scale_for_step, step_for_scale, unpack, STEPS,
};
