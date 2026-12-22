# ToolCall

Status: stable.

## Usage

```rust
ui::tool_call()
    .child(
        ui::tool_call_header()
            .name("run_command")
            .status(ToolCallStatus::Ok)
            .duration_ms(1200)
            .exit_code(0),
    )
    .child(ui::tool_call_command().command("cargo test --all-targets"))
    .child(ui::tool_call_changes().files(changes))
    .child(
        ui::tool_call_output()
            .output(log.get())
            .path("target/test.log")
            .eof(eof.get())
            .loaded_bytes(loaded.get())
            .total_bytes(total.get()),
    );
```

```tsx
<ToolCall>
  <ToolCallHeader name="run_command" status="ok" durationMs={1200} exitCode={0} />
  <ToolCallCommand command="cargo test --all-targets" />
  <ToolCallChanges files={changes} maxFiles={8} />
  <ToolCallOutput
    output={output()}
    path="target/test.log"
    eof={eof()}
    loadedBytes={loaded()}
    totalBytes={total()}
    onLoadMore={() => loadMore()}
    onOpenFile={() => openFile("target/test.log")}
  />
</ToolCall>
```

## Parts and props

- `ToolCall`: bordered, square-cornered card (`Group`) for any of the parts
  below, with optional `accessibilityLabel` and `children`. It carries no
  agent-specific concepts.
- `ToolCallHeader`: takes `name`, `status="queued"`, optional `durationMs`,
  `startedAtMs`, `exitCode`, `background=false`, `canRerun=false`,
  `rerunLabel="Re-run"`, `accessibilityLabel` and trailing `children`. Statuses:
  `queued`, `running`, `ok`, `error`, `cancelled`. `cancelled` is neutral and
  is never styled as an error. `background` adds a `[BG]` badge. `canRerun`
  shows a Re-run button that emits `onRerun`. When `status="running"`,
  `durationMs` is absent and `startedAtMs` is supplied, a compact running
  `ElapsedTimer` labelled `Tool elapsed time` is shown. The default spoken
  summary is `<name>: <status>[, <duration>][, exit code <code>]`.
- `ToolCallCommand`: prompt (`prompt`, `$` by default) plus selectable
  `CodeText`; `accessibilityLabel` names the group (default `Command`).
- `ToolCallChanges`: bounded list of `ToolCallFileChange` rows; `files`,
  `maxFiles=8` (0 shows all), controlled `expanded` or `defaultExpanded=false`,
  `showAllLabel`, `showFewerLabel`, `accessibilityLabel` and `children` (extra
  rows/footer content). It draws built-in `Show all N files` / `Show fewer
  files` controls and a list role (`List`). Emits `onOpenChange({ open })`.
- `ToolCallFileChange`: `{ path, status="modified", added=0, removed=0,
  binary=false }`; status glyphs are `+ ADDED`, `~ MODIFIED`, `- DELETED` and
  counts are `+n -m` or `BIN`.
- `ToolCallFile`: renders one `ToolCallFileChange` row (`file`, optional
  `accessibilityLabel`).
- `ToolCallOutput`: bounded preview and viewer for `output`. Props:
  - `path`: enables the Open file action and shows the file path in the
    `OUTPUT` heading.
  - `expanded` (controlled) / `defaultExpanded=false`.
  - `previewLines=6`, `previewChars=900`: preview bounds.
  - `previewFromTail=true`: show the tail (true) or head (false) of long
    output when collapsed.
  - `loading=false`: shows `LOADING / <loaded>` and disables Load more.
  - `autoExpandOnError=true`: starts expanded on an error when uncontrolled.
  - `truncatedLines`: host-reported unloaded line count, shown as `… N more
    lines not loaded`.
  - `eof=true`: false offers the Load more action; true hides it.
  - `loadedBytes`, `totalBytes`: lazy-load progress. When omitted, loaded
    bytes default to the UTF-8 byte length of `output`.
  - `error`: destructive banner above the output.
  - Labels: `loadMoreLabel="Load more output"`, `openFileLabel="Open file"`,
    `expandLabel="Show full output"`,
    `collapseLabel="Collapse output"`, `accessibilityLabel`.
  - Events: `onOpenChange({ open })`, `onLoadMore`, `onOpenFile`.

## States and bounds

- Header status is conveyed by the status word and an ASCII bracket marker:
  `[ ] QUEUED`, `[~] RUNNING`, `[OK] OK`, `[!] ERROR`, `[-] CANCELLED`.
  Error is destructive; queued and cancelled are quiet; running and ok use the
  accent ink. On pixel surfaces an icon precedes the marker.
- The output preview is capped by both lines and characters. Truncation shows
  a visible note (`… N earlier lines` for a tail preview, `… N more lines` for
  a head preview, with `; preview shortened` when the character limit also
  applied) and a Show full output action; expanded output scrolls within
  `max-h-64`.
- When `error` is set it appears as a destructive banner above the output, so
  failure context and the bounded stdout/stderr preview stay visible together.
  Empty output without an error shows `Loading output...`, `Output loaded;
  expand to view.` or `No output.` depending on state.
- The output footer readout shows `LOADING / <loaded>` while loading, `<loaded>
  / <total>` when `totalBytes` is set, `<loaded> LOADED` when more chunks are
  expected without a total, and is omitted when there is nothing to report.
  With a positive `totalBytes`, a compact 8-cell ASCII meter appears beside the
  readout; its accessible name is `Output loaded <loaded> of <total>, <N>%`.
  The readout and meter stay inline on one row; a narrow readout truncates
  visually while the meter's label keeps the full values.
- Load more is disabled while `loading` and emits `onLoadMore` only after a
  real activation. Show full output / Collapse output is offered while the
  preview is shortened or the output is expanded. Open file is offered when
  `path` is non-empty.
- File lists are capped at `maxFiles`; a clear show-all/show-fewer action
  reveals the rest. Long file paths truncate visually, while their full path
  stays in the row's accessibility label.
- With `autoExpandOnError=true`, an `error` on an uncontrolled output opens the
  full output view.

## Accessibility

Header rows expose a composed spoken summary (`name`, status, duration, exit
code) unless `accessibilityLabel` overrides it, so truncated names do not lose
information. File rows expose the full path, status word and
addition/deletion counts. Status never relies on color alone because the
marker and word are visible. Action buttons use `nsh/base` button behavior and
named labels; the output group exposes busy (while `loading`) and expanded
state, and its preview/expanded text is labelled `Output preview` / `Tool
output`. The error banner is a labelled group, and the meter announces the
full loaded and total byte counts plus percentage.

## TUI dialect

The same Rust tree renders in the Cell grid: card borders, status markers,
command prefix, file rows and scroll region use character Cells; pixel icons
are omitted in favor of the ASCII status markers and prompts. The progress
meter uses the 8-cell ASCII meter beside the inline byte readout, without
wrapping the percentage onto its own row. `CodeText` preserves leading spaces
and expands tabs, so command and output indentation match the desktop dialect.
Button labels, Enter/Space activation and native scrolling are identical.
