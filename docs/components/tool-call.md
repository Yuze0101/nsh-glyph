# ToolCall

Status: stable.

## Usage

```rust
ui::tool_call()
    .child(ui::tool_call_header().name("run_command").status(ToolCallStatus::Ok).duration_ms(1200).exit_code(0))
    .child(ui::tool_call_command().command("cargo test --all-targets"))
    .child(ui::tool_call_changes().files(changes))
    .child(
        ui::tool_call_output()
            .output(log.get())
            .path("target/test.log")
            .eof(eof.get())
            .loaded_bytes(loaded.get())
            .total_bytes(total.get())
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

## Parts

- `ToolCall`: bordered, square-cornered card (`Group`) for any of the parts
  below. It carries no agent-specific concepts.
- `ToolCallHeader`: status marker and word, tool name, optional duration
  (`durationMs`) and exit code. Statuses: `queued`, `running`, `ok`, `error`,
  `cancelled`. `cancelled` is neutral and is never styled as an error.
- `ToolCallCommand`: prompt (`$` default) plus selectable `CodeText`.
- `ToolCallChanges`: bounded list of `ToolCallFileChange` rows; `maxFiles=8`
  (0 shows all), with built-in "Show all N files" / "Show fewer files"
  controls. `ToolCallFile` renders one row as a standalone part.
- `ToolCallFileChange`: `{ path, status="modified", added=0, removed=0,
  binary=false }`; status glyphs are `+ ADDED`, `~ MODIFIED`, `- DELETED` and
  counts are `+n -m` or `BIN`.
- `ToolCallOutput`: bounded preview (default `previewLines=6`,
  `previewChars=900`), `expanded`/`defaultExpanded` with a native scroll
  region (`max-h-64`), lazy `eof=false` and `loadedBytes`/`totalBytes`
  progress with an `AsciiMeter`, load-more and open-file actions.
  `loading=false` shows `LOADING / <loaded>` and disables load-more;
  `eof=true` by default. An optional `error` renders a destructive banner above
  the output rather than hiding the bounded preview or expanded output.
  `loadMoreLabel="Load more output"`, `openFileLabel="Open file"`,
  `expandLabel="Show full output"` and `collapseLabel="Collapse output"` are
  overridable for localization.

## Events

- `ToolCallChanges`: `onOpenChange({ open })`.
- `ToolCallOutput`: `onOpenChange({ open })`, `onLoadMore`, `onOpenFile`.

## States and bounds

- Header status is conveyed by the text word and an ASCII bracket/shape
  (`[ ]`, `[~]`, `[OK]`, `[ERR]`, `[-]`). Error is destructive; queued and
  cancelled are quiet; running and ok are readable foreground.
- The output preview is capped by both lines and characters. Truncation shows
  a visible note and a "Show full output" action; expanded output scrolls
  within `max-h-64`.
- When `error` is set it appears as a destructive banner above the output, so
  failure context and the bounded stderr/stdout preview remain available
  together. Empty output still shows loading or no-output guidance.
- File lists are capped at `maxFiles`; a clear show-all/show-fewer action
  reveals the rest. Long file paths truncate visually, while their full path
  stays in the row's accessibility label.
- Lazy output shows loaded/total bytes when supplied. "Load more" is disabled
  while `loading` and emits `onLoadMore` only after a real activation. The
  readout and compact ASCII meter stay inline on one row; a narrow readout
  truncates visually while the meter's accessibility label keeps the full
  loaded and total values.
- No timers are involved; all resting frames are complete and reduced motion
  does not change any state.

## Accessibility

Header rows expose a composed spoken summary (`name`, status, duration, exit
code) so truncated names do not lose information. File rows expose the full
path, status word and addition/deletion counts. Status never relies on color
alone. Action buttons use `nsh/base` button behavior and named labels; output
groups expose busy/expanded state. The lazy-output meter announces the full
loaded and total byte counts plus percentage.

## TUI dialect

The same Rust tree renders in the Cell grid: card borders, status markers,
command prefix, file rows and scroll region use character Cells; the progress
meter uses the library's compact ASCII meter beside the inline byte readout,
without wrapping the percentage onto its own row. `CodeText` preserves leading
spaces and expands tabs, so command and output indentation match the desktop
dialect. Button labels, Enter/Space activation and native scrolling are
identical.

## Open questions

- Should `loadedBytes`/`totalBytes` represent logical text bytes or transport
  chunks?
- Should long paths truncate at the end (current) or use a middle ellipsis?
- Should `ToolCallOutput` support copy-to-clipboard as a built-in action?
