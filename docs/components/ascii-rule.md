# AsciiRule

Status: stable.

## Usage

```rust
ui::ascii_rule()
    .label("Section")
    .stretch(true);
ui::ascii_rule().label("Fixed").length(18).with_glyph("=");
```

```tsx
<AsciiRule label="Section" stretch />
<AsciiRule label="Fixed" length={18} glyph="=" />
```

## Props and defaults

- `label`: optional `[ LABEL ]` between the horizontal rule segments, or
  below the vertical rule.
- `orientation="horizontal"` or `"vertical"`.
- `glyph`: `─` horizontally, `│` vertically by default.
- `length=12`: fixed repeat count (horizontal clamped to 1..60; vertical
  2..16).
- `stretch=false`: horizontal rules measure the container width through
  `on_layout`, reserve the label and gaps, and repeat the glyph on both sides
  (safety cap 4096). Vertical stretch uses `length` because the container has
  no defined height.
- `decorative=true`: hidden from assistive technology.

Rust builders also provide `.with_glyph(...)` and `.vertical()`.

## TUI dialect

The same glyph string is drawn in Cells. `text_metrics` uses the terminal's
Cell width when measuring `stretch`, so the rule fills the available terminal
columns rather than pixel width. Box-drawing and ASCII glyphs remain one Cell
and need no visual fallback.

## Accessibility

Rules are decorative by default. When `decorative=false`, the rule is exposed
to assistive technology, including the label text and the repeated glyph; the
label is text, not an icon.
