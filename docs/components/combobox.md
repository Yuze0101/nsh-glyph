# Combobox

Status: stable.

## Usage

```tsx
<Combobox multiple value={tags()} onValueChange={(event) => tags.set(event.value)}>
  <ComboboxChips />
  <ComboboxTrigger />
  <ComboboxContent>
    <ComboboxItem value="core" title="Core" />
    <ComboboxItem value="forms" title="Forms" />
    <ComboboxEmpty label="No matching family" />
  </ComboboxContent>
</Combobox>
```

## Parts

- `Combobox`: the root. Props: `multiple=false`, `value` (controlled
  selection), `defaultValue`, `open` (controlled), `defaultOpen=false`,
  `placeholder`, `disabled=false`, `cleanable=false`,
  `accessibilityLabel`, and `children`. It owns the value, the open flag and
  the rows its parts register, and reports `onValueChange({ value })` and
  `onOpenChange({ open })`.
- `ComboboxTrigger`: the disclosure at the field's end. It registers its mark
  (`label`, default `v`) and draws nothing itself: `ComboboxContent` places
  its mark in the field. When no `ComboboxTrigger` is present, the field draws
  a chevron instead.
- `ComboboxChips`, `ComboboxChip`: the chosen values as chips before the
  input. `ComboboxChips` may be given a `render` function to draw each chip;
  `ComboboxChip` takes `value`, `label` (the item's title by default) and
  `showRemove=true` and shows a remove button that removes the value from the
  root.
- `ComboboxContent`: the field and its filterable list, built on
  `nsh/base`'s combobox. It takes direct `items` (`SelectItem`s) instead of
  registered parts, controlled `query` or `defaultQuery`, `accessibilityLabel`,
  `contentClass`, `placement="bottom"`, `align="start"`, `offset`, `margin`,
  a `renderItem` renderer, and `children` holding the registered rows. It
  emits `onQueryChange`.
- `ComboboxItem`, `ComboboxGroup`, `ComboboxLabel`: the rows and their
  sections. A row's `value`, `title` (defaults to `value`), `disabled` state
  and `group` are registered with the root; `ComboboxLabel` names its
  `ComboboxGroup` for its rows.
- `ComboboxEmpty`: the message (`label`) while nothing matches.
- `ComboboxOption`: a row for `renderItem`, with `item` (`SelectEntry`), and
  optional `lead`, `detail` and `note`.
- `ComboboxGroupLabel`: a group heading part taking `group` (`SelectGroup`),
  drawn with the list's group style. `ComboboxContent` does not expose a
  `renderGroup` prop; register a group's title with
  `ComboboxGroup`/`ComboboxLabel`.

## Accessibility

The input is a combobox with an expanded state and, while the list is open, the
active row as its active descendant. The trigger disclosure and its mark are
hidden from assistive technology; the chips' remove buttons are named buttons.
The chosen rows expose their selected state to screen readers; the `[✓]`/`[ ]`
mark (or the 3×3 pixel well on pixel surfaces) is not the only signal for a
chosen row.
