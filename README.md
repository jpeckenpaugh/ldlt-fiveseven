# ldlt-fiveseven

A deterministic, `no_std` 5×7 bitmap font engine extracted from the `wasm-fb`
framebuffer appliance.

It owns the glyph data and masks, not the display surface:

- Unicode → glyph lookup
- 5×7 packed glyph tables
- full printable ASCII, Windows-1252, and CP437 coverage (592 glyphs)
- per-glyph metrics (`dy`, left bearing, ink width)
- monospace and proportional text widths
- native and smooth render modes
- coverage masks for scales 2–8

It does **not** contain a framebuffer, theme, icons, UI, or app code.

## Install

```toml
[dependencies]
ldlt-fiveseven = "0.1"
```

The library name is `ldlt_fiveseven`.

## Quick start

```rust
use ldlt_fiveseven::{lookup_fiveseven, text_width, text_width_prop};

let a = lookup_fiveseven('A' as u32).expect("A is in the font");
assert_eq!(a.rows.len(), 7);
assert!(a.ink_w > 0);

assert!(text_width("HELLO", 2) > 0);
assert!(text_width_prop("Hello", 2) > 0);
```

Smooth masks:

```rust
use ldlt_fiveseven::{lookup_fiveseven, smooth_glyph, step_for_scale};

let a = lookup_fiveseven('A' as u32).unwrap();
let step = step_for_scale(4).unwrap();
let mask = smooth_glyph(0, a.index, &a.rows, a.dy, step);
assert!(!mask.is_empty());
```

## Design

```text
glyph tables  →  Unicode lookup  →  TextGlyph
                                  ├─ metrics / widths
                                  └─ native pixels or smooth coverage mask
```

The caller owns drawing. That makes the crate usable by a framebuffer renderer,
a GPU texture path, a terminal, or a test harness without inheriting any one
surface API.

## Testing

```sh
cargo test
cargo test --release
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo build --target wasm32-unknown-unknown
```

## License

MIT — see [LICENSE](LICENSE).
