# DiffView

Status: stable.

## Usage

```rust
ui::diff_view()
    .old_value("let ready = false;")
    .new_value("let ready = true;")
    .language("rust")
    .layout(DiffLayout::Split)
    .max_height(Points(220.0));

ui::diff_view()
    .patch(unified_patch)
    .layout(DiffLayout::Unified)
    .max_height(Points(220.0))
    .on_parse_error(|message: &SharedString| log(message.as_str()));
```

```tsx
<DiffView
  oldValue={"let ready = false;"}
  newValue={"let ready = true;"}
  language="rust"
  layout="split"
  maxHeight={220}
/>

<DiffView
  patch={unifiedPatch}
  layout="unified"
  maxHeight={220}
  onParseError={(event) => report(event.message)}
/>
```

## Parts

`DiffView` is one component over `nsh/base`'s diff surface and preserves its
complete prop and event surface. The `nsh-glyph` wrapper adds the bounded
viewport, the parse-failure state, the scope toolbar, per-file reviewed state,
hunk actions, the conflict-markers notice and the summary strip. There is no
second diff implementation.

## Props and defaults

All `nsh/base` props keep their names, defaults and behavior:
`oldValue`, `newValue`, `patch`, `language`, `ignoreWhitespace`,
`layout="split"`, `inline`, `indicators`, `contextLines=3`, `expandAll`,
`lineNumbers=true`, `background=true`, `fontFamily`, `fontSize=13`,
`lineHeight=20`, `renderSeparator`, `renderHunkActions`, `classes`, `styles`,
`softWrap`, `contentInset`, `selectLineOnPress`, `annotations`,
`renderAnnotation`, `renderAddAnnotation`, `renderFileHeader`, `decorations`
and `highlighting=true`.

Wrapper additions:

- `maxHeight`: optional maximum height in points. Content shorter than the cap
  keeps its natural height; taller content scrolls inside the viewport. When
  unset, the natural height is kept with a 192-point floor. App classes still
  apply alongside `maxHeight`.
- `toolbarTabs`: scope labels (such as `All`, `Committed`, `Base`) drawn as a
  toolbar above the diff when there is content. `activeTab` controls the
  selected scope; `defaultTab` sets the initial scope (the first tab when
  neither is given).
- `showReviewed`, `reviewedFiles`, `defaultReviewedFiles`: per-file review
  state. When `showReviewed` is true and no custom `renderFileHeader` is
  given, each patch file header draws a collapse control plus a `[ ] review`
  / `[✓] reviewed` checkbox; the toolbar shows `<reviewed>/<total> reviewed`.
- `showHunkActions`, `acceptLabel="Accept"`, `rejectLabel="Reject"`: accept and
  reject buttons on each hunk when no custom `renderHunkActions` is given.
  Accept calls the underlying `acceptHunk` and emits `onHunkAccept`; reject
  calls `revertHunk` and emits `onHunkReject`, with the patch file path (or
  `file <index>` when the path is unknown).
- `summaryStrip`: content rendered below the diff, inside the card, above a
  hairline.
- `testID` (host prop): names the outer frame for tests.

## Events

All `nsh/base` events remain (`onChange`, `onLineNumberPress`,
`onStatsChange`, `onLineSelectionChange`, `onFileToggle`, `onScroll`,
`onHunkBoundsChange`, `onVisibleRangeChange`). Wrapper additions:

- `onParseError({ message })`: emitted when a unified `patch` fails structural
  validation or the reported error changes. The message is the same
  plain-language text shown in the fallback.
- `onScopeChange({ scope })`: a toolbar scope tab was pressed.
- `onReviewChange({ path, reviewed })`: a file's reviewed state changed.
- `onHunkAccept({ path, index })` and `onHunkReject({ path, index })`: a hunk
  was accepted or rejected with the patch file path and hunk index.

## States and bounds

- **Valid text diff**: `oldValue`/`newValue` render through `nsh/base`
  unchanged.
- **Valid unified patch**: a patch whose hunk headers and line counts pass the
  structural check renders through `nsh/base` unchanged, including binary,
  rename and mode-only headers.
- **Malformed or truncated patch**: when `oldValue` and `newValue` are unset,
  the patch is checked before rendering. A malformed header, unexpected hunk
  line, count mismatch, early-ending hunk or text without any diff structure
  shows a destructive-framed fallback with `[ERR] DIFF UNAVAILABLE` and
  `Could not parse this unified diff: <line and reason>` instead of a blank
  view. No partial hunks are rendered and no misleading diff rows appear.
- **Conflict markers**: a patch containing `<<<<<<<`, `=======` or `>>>>>>>`
  lines shows a `[!] Conflict markers detected · resolve before accepting`
  alert above the diff.
- **Bounded viewport**: `maxHeight` caps the viewport height in points; rows
  beyond the cap scroll with the native diff scroll view. In a terminal the
  same cap is mapped through the Cell layout.

No timers or motion are involved. The parse-failure fallback is a complete
resting frame.

## Accessibility

The fallback is a role `Alert` with an assertive live region, visible text and
the same message delivered to `onParseError`, so parse failure is never
color-only. The conflict-markers notice is also an assertive `Alert`. Scope
tabs are named tabs with selected state; the review checkbox is a labelled
checkbox exposing checked state; hunk buttons are named buttons. Valid diffs
keep `nsh/base`'s line numbers, selection, navigation, labels and keyboard
behavior. `maxHeight` changes only layout; focus and keyboard scrolling remain
native.

## TUI dialect

The same Rust component renders in the terminal Cell grid. Below 80 columns a
split layout falls back to unified. `maxHeight` uses the same layout cap and
native scrolling; `layout`, syntax highlighting, line numbers, hunk
navigation and events behave as on desktop. A malformed patch shows the same
ASCII `[ERR] DIFF UNAVAILABLE` fallback and emits the same `onParseError`
event.
