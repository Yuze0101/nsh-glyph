# Item

Status: stable.

## Usage

```rust
ui::item()
    .variant(ItemVariant::Card)
    .density(ItemDensity::Compact)
    .pressable(true)
    .selected(selected.get())
    .accessibility_label("Local workspace, selected")
    .on_press(|| select("local"))
    .child(
        ui::item_content()
            .child(ui::item_title().text("Local workspace").truncate(true))
            .child(ui::item_description().text("No credentials").max_lines(2)),
    )
    .child(ui::item_actions().child(ui::badge("Default")));
```

```tsx
<ItemGroup>
  <Item
    variant="card"
    density="compact"
    pressable
    selected={chosen() === "local"}
    accessibilityLabel="Local workspace connection"
    onPress={() => chosen.set("local")}
  >
    <ItemContent>
      <ItemTitle text="Local workspace" truncate />
      <ItemDescription text="No credentials; bounded to this machine." maxLines={2} />
    </ItemContent>
    <ItemActions><Badge label="Default" /></ItemActions>
  </Item>
</ItemGroup>
```

## Parts

`ItemGroup` (`role=List`), `Item`, `ItemMedia`, `ItemContent`, `ItemTitle`,
`ItemDescription`, `ItemActions`, `ItemSeparator`, `ItemHeader`, `ItemFooter`.
Badges and inline controls compose through `ItemActions`.

## Props and defaults

- `Item`: `variant="row"` or `"card"`; `density="default"` or `"compact"`;
  `pressable=false`, `selected=false`, `disabled=false`,
  `accessibilityLabel`, `children`. Events: `onPress`.
- `ItemTitle` / `ItemDescription`: `truncate=false`, `maxLines=0` (unclamped),
  `text`, `children`.
- `ItemMedia`: `9x9` by default, `7x7` in compact density.
- `ItemGroup`, `ItemContent`, `ItemActions`, `ItemSeparator`, `ItemHeader`,
  `ItemFooter`: content containers; `ItemSeparator` is decorative
  (`accessibilityElementsHidden`).

## States and interactions

- Pressable items become buttons: focus reaches them, activation emits
  `onPress`, and `disabled` items emit nothing. Non-pressable items remain
  groups with `selected`/`disabled` accessibility state.
- Selected: muted surface plus a 2-point primary leading rule, so selection is
  visible in grayscale without moving content. Every item reserves the
  2-point leading rule width (`border-l-2 border-l-transparent`), replaced by
  the primary ink when selected. Pressable items show a foreground hover rule.
- Disabled: presses are blocked and the row is dimmed but still legible.
- Card: full bordered surface; two-line selection cards use `ItemContent` with
  title and description, `ItemActions` with a badge, and optional truncation.

## TUI dialect

The same `Item` tree maps to Cell rows/cards. The selected rule becomes a
leading Cell/line; Badge dots use a terminal glyph (`■`), not a sub-cell fill.
Focus, activation and Tab order remain native `nsh/base` behavior.

## Accessibility

`Item` carries selected/disabled state and a label; pressable items are
buttons. Title/description use native text ellipsis/clamping while keeping the
full text for assistive technology. Any decorative media is not the only
label.
