# Spinner

Status: stable.

## Usage

```rust
ui::spinner().label("syncing");
ui::spinner().accessibility_label("Background sync in progress");
```

```tsx
<Spinner label="syncing" />
<Spinner accessibilityLabel="Background sync in progress" />
```

## Props and defaults

- `label`: optional visible label drawn beside the spinner. It is also the
  spoken activity label when `accessibilityLabel` is not set.
- `accessibilityLabel`: optional spoken-only activity label. It overrides the
  spoken name without drawing text; use it when surrounding copy already
  names the activity or when the status word is supplied by another element.
- `size="md"` (`sm`, `md`, `lg`): indicator and label scale.
- `variant="braille"` (`matrix`, `dots`, `led`, `ascii`): indicator frame
  family.
- `animated=true`: advance frames on the shared fixed frame clock.

Rust builders also provide `.sm()`, `.lg()`, `.matrix()`, `.dots()`, `.led()`
and `.ascii()`.

## States and behaviour

- **Animated**: frames advance in a fixed stepped sequence; the indicator
  never depends on an animation completing to communicate status.
- **Static / reduced motion**: `animated=false` and platform reduced-motion
  settings hold the complete resting frame. The glyph remains a valid
  indicator, and any visible label stays drawn.
- **Visible label**: when `label` is set, text renders beside the frame; when
  absent, only the frame draws.
- **Spoken-only label**: `accessibilityLabel` changes the accessible name
  without adding a visible text child. If neither prop is set, the spoken
  fallback is `Loading`.

## Accessibility

The root is a `Progressbar` whose accessible name follows
`accessibilityLabel`, then `label`, then `Loading`. `accessibilityLabel`
never draws text, so an app can announce state without duplicating a visible
status word. The stepped glyph is decorative; status is carried by the
accessible name and, when the app chooses one, by visible text.

The gallery's Spinner page includes an icon-only spinner with
`accessibilityLabel="Background sync in progress"`; the desktop test asserts
the progressbar exposes that name while no visible text contains it.

## TUI dialect

The same Rust component renders the terminal frames: `Matrix`, `Dots` and
`Led` map to single-cell Braille frames and `Ascii` uses `|/-\`. A visible
`label` is drawn as Cells beside the frame; `accessibilityLabel` remains
spoken only. The resting frame and animated clocks match the desktop
dialect.
