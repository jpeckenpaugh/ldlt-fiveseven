# Engine

`ldlt-fiveseven` is a data-and-mask engine:

```text
lookup_fiveseven(cp) -> Option<TextGlyph>
resolve(cp) -> Glyph
text_width(text, scale)
text_width_prop(text, scale)
smooth_glyph(font, index, rows, dy, step) -> &[u8]
```

It owns:

- the FiveSeven glyph table
- Unicode ranges and aliases that map to text glyphs
- glyph row masks
- per-glyph metrics
- monospace and proportional widths
- native/smooth render mode metadata
- coverage masks for scales 2–8

It does not own:

- a framebuffer or surface
- theme colors
- icons
- layout widgets
- UI policy
- application state

A renderer consumes `TextGlyph` rows for native drawing or `smooth_glyph`
masks for antialiased drawing. The crate is deliberately surface-independent so
the same glyph engine can serve a software framebuffer, a GPU texture path, or
a test harness.
