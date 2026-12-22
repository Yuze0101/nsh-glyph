# Command

Status: stable.

## Usage

```tsx
<Command
  items={[
    { id: "run", label: "Run build", group: "Build", shortcut: "mod+r" },
    { id: "docs", label: "Open docs", group: "Reference", keywords: ["manual"] },
  ]}
  placeholder="Search commands..."
  trigger="/"
  meta={[{ id: "run", description: "Run the default build", source: "project", recent: true }]}
  renderItem={(entry) => <CommandRow entry={entry} />}
  renderGroup={(group) => <CommandHeading group={group} />}
  emptySuggestion="/review or /compact"
  onSelect={(event) => run(event.id)}
/>
```

## Parts

- `Command`: the palette. `nsh/base` owns the filtering, the highlight, the
  query and the keys; the ASCII look is applied here. Props: `items`
  (`CommandItem` list), controlled `query` or `defaultQuery`, `placeholder`,
  `empty` text, `autoFocus`, `accessibilityLabel`, `renderItem`, `renderGroup`,
  `trigger` (the typed prefix character such as `/`, `@` or `#`), `meta`
  (`CommandItemMeta` entries keyed by item id), `showRecent=true`,
  `showDetail=true`, `showFooterHints=true` and `emptySuggestion`.
- `CommandRow`: a row as `renderItem` draws it, taking `entry`, optional
  `lead`, `detail` (a second line under the label) and `note` (left of the
  shortcut), plus the entry's shortcut keys and a check for the item in effect.
- `CommandHeading`: a section header as `renderGroup` draws it, taking
  `group`.
- `CommandEmpty`: what the palette shows while nothing matches (`label`).
- `CommandShortcut`: a key cap naming a shortcut (`keys`), and
  `CommandSeparator`: a rule between sections.

`trigger` draws a header row with the trigger character in a badge and a noun
(`/@#` map to Commands, Mentions, Memory; other values to Palette). `meta`
supplies per-item `description` (shown at the right of the highlighted row
while `showDetail` is true), `source` (a `[source]` badge) and `recent`;
recent items are placed in a leading `Recent` group while `showRecent` is
true. `showFooterHints` renders the `↑↓ Select · Enter Run · Esc Close` row.
`emptySuggestion` adds `try <suggestion>` below the empty message. The default
row marks the highlighted item with `▸`, shows the description, source badge,
shortcut cap and check mark.

## Events

`onSelect({ id })`, `onQueryChange({ query })`, `onCancel` (Escape pressed
with an empty query) and `onHighlightChange({ id })` (`id` is `null` while no
row is highlighted).

## Accessibility

The list is a listbox and the search field is named; the highlighted row is
its active descendant and follows the keys with focus styling (its content
can follow `group-focus:`). Rows are options that expose disabled and checked
state to screen readers, so a check mark or shortcut cap is not the only
signal.
