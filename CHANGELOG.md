# Changelog

## 0.2.0 — 2026-12-14

- Added 60 glyphs for full printable ASCII, Windows-1252, and CP437 coverage
  (including the CP437 control-range graphics and mixed single/double box
  drawing), bringing the table to 592 glyphs.
- Added ANSI/CP437 coverage tests and a generated font-map PNG in
  `docs/font-map.png`.

## 0.1.0 — 2026-12-12

- Extracted the FiveSeven 5×7 glyph tables, metrics, and smooth coverage masks
  from the `wasm-fb` appliance.
- Removed framebuffer drawing, theme resolution, icons, and UI code.
- Added standalone glyph, metric, and smooth-mask tests.
