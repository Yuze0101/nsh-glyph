# Button

Status: stable.

## Usage

```rust
ui::button("Run").on_press(run);
ui::button("Stop").outline().destructive();
ui::button("Open log").ascii();
```

```tsx
<Button label="Run" onPress={run} />
<Button label="Stop" variant="outline" size="lg" />
<Button label="Open log" variant="ascii" />
```

## Variants

- `default`: reverse-video fill for the primary action.
- `outline`: bordered action on the page surface.
- `ghost`: dashed quiet frame, filled on hover.
- `destructive`: destructive action.
- `secondary`: quieter fill.
- `link`: inline link styling with an underline.
- `ascii`: text-only `> LABEL_` treatment for low-emphasis command actions.

Icon-only buttons use `Button` with the `icon` prop and one of the four
`icon*` sizes; provide `accessibility_label` because the icon is decorative.

## Sizes

- `default`: 36 points high.
- `xs`: 24 points high.
- `sm`: 32 points high.
- `lg`: 40 points high.
- `icon`, `icon-xs`, `icon-sm`, `icon-lg`: 36, 24, 32 and 40 point square
  icon-only controls.

## Props and defaults

- `label`: optional visible label.
- `variant="default"`, `size="default"`.
- `icon`: optional Pixelarticons icon name drawn before the label.
- `leading`: optional slot drawn before the label; `children` are drawn after
  it.
- `disabled=false`: blocks presses and applies the muted disabled surface.
- `loading=false`: marks the action busy, blocks presses and draws a stepped
  spinner before the label; the `ascii` variant keeps its `> LABEL_` shape
  with the spinner between `>` and the label.
- `accessibility_label`, `accessibility_hint`: override or describe the spoken
  name.
- `expanded=false`, `has_popup=false`: expose the corresponding
  `AccessibilityState` flags.
- `hit_slop`: how far outside the button's bounds presses still count.
- `truncate=false`: see Truncation.
- `copy_value`: text copied to the clipboard on press; see Copy receipt.
- `copied_label`, `copied_accessibility_label`, `copied_icon`,
  `copy_receipt_ticks`: copy-receipt overrides.
- `events`: `Press` (`onPress`).

## Copy receipt

When `copy_value` is set, a press copies it to the clipboard and starts a
lattice copy receipt that holds for `copy_receipt_ticks` (36 ticks, about
1.62 seconds, by default). During the hold the visible label becomes
`[OK] Copied` (`copied_label`), the spoken label becomes `Copied`
(`copied_accessibility_label`) and the icon becomes `check` (`copied_icon`).
Without a `label`, the resting button shows `Copy` and the `copy` icon.
Icon-only sizes stay square and swap only the icon. The receipt is announced
in a polite live region.

## Truncation

`truncate` keeps the selected size's padding and height while allowing the
button to shrink inside a constrained parent. The label gets a single-line
ellipsis (`min-w-0 shrink truncate`) instead of forcing the whole button to
expand. NSH's default flex shrink is 0, so the label and button both opt into
shrinking explicitly. When `truncate` is false (default), the button keeps
`shrink-0` and never breaks its label.

```tsx
<View class="w-44">
  <Button label="Connect to production workspace" truncate class="w-full" />
</View>
```

In the TUI the same constraint becomes Cell ellipsis; padding and the button's
keyboard target are unchanged.

## Accessibility

The root is announced as a button. `accessibility_label` overrides visible
text when needed. `loading` blocks presses, exposes the busy state, keeps the
spoken label (or uses `Loading` when no label exists), and shows the stepped
Braille spinner. ASCII decoration is added visually and is not required to
understand the action.
