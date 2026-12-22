# Terminal (TUI) dialect

NSH's terminal backend (`nsh run --target tui`, `nsh-platform-tui`) renders
the same TSX or Rust component tree into a terminal's Cell grid. `nsh-glyph`
stays one Rust implementation: behavior comes from `nsh/base`, props and
events stay semantic, and components switch their **presentation dialect**
inside the Rust source when the platform idiom is `terminal`
(`nsh_base::terminal::is_terminal()`, TSX `platform.idiom === "terminal"`).

## Guarantees

Every component keeps these in both dialects:

- `nsh/base` behavior: presses, keyboard traversal and activation, focus and
  focus-within, disabled, selection, scrolling, modals, menus, text editing;
- role, label, accessibility state and reading order;
- a complete resting frame: terminal hosts report reduced motion, so motion
  never carries information on its own;
- semantic theme tokens (the terminal maps them to its own palette: default
  ink, dim, accent).

Best-effort GUI-only decoration (fills, rings, outlines, shadows, opacity,
radial gradients, blur, non-translation transforms, pixel sizes) is left out
by the terminal painter rather than imitated.

## Cell mappings

| Component family | GUI dialect | Terminal dialect |
|---|---|---|
| `DotMatrix` (`Characters` / `Braille`) | character ramp / Braille text | unchanged; one Cell per glyph |
| `DotMatrix` (`Led`) | 5px LED views | `braille_lines` 2×4 Braille rows |
| `DotDigits` (`Led`) | 5×7 pixel dot views | 2-row Braille text (`encode_braille_string`) |
| `DotDigits` (`Braille` / `Unicode`) | Braille / block text | unchanged |
| `PixelMotion` | 5×5 LED views | 3×2 Braille cells (`braille_5x5`) |
| `Spinner` (`Matrix` / `Dots` / `Led`) | LED views | single-cell Braille frames; `Ascii` stays `\|/-\`; `accessibilityLabel` is spoken only |
| `RefreshIndicator` | LED orbit chip | single-cell Braille frame, `↓` while pulling |
| `Skeleton` | 18 × 8pt dither rows | rows from the app's height / Cell height, absolute fill so the explicit height applies |
| `Progress` | segmented LED view bar | `nsh/base` terminal bar (`━` / `─`) |
| `Switch` / `Checkbox` | 3×7 dot-matrix track with 3×3 thumb / 3×3 pixel well | `nsh/base` terminal marks (`[✓]` / `[ ]` / `[-]`) |
| `Radio` | 3×3 pixel well | `nsh/base` terminal mark (`[●]` / `[ ]`), custom mark omitted |
| `Slider` | 2.5px rail + box thumb | `nsh/base` terminal track (`━` / `─` / `●`), perpendicular root so the track fills; step labels and current value render as ASCII rows below/above the track |
| `Tabs` | underline pixel strip, closable tabs and `+N` overflow | selected reversed band from `nsh/base`; custom strip omitted, one-row close/status text and overflow menu kept |
| `Separator` | 1px filled rule | `─` row / `│` column sized to the Cell grid |
| `StatusLine` | 8px filled dot | `●` / `○` glyph in the tone's ink |
| `DropdownMenu` / `ContextMenu` / `Menubar` checkable items | 3×3 pixel well | `nsh/base` menu mark at the row's end (`✓` / `●`) |
| `Select` / `Combobox` rows | pixel well / render item | `nsh/base` listbox terminal row and mark |
| `ResizablePanelGroup` | grip dots, collapsible rail, double-click reset | `nsh/base` terminal divider line; Ctrl/Cmd+Arrow steps and Home/End limits use the same geometry |
| `PixelIcon` | 24×24 SVG | one-cell Unicode/ASCII glyph from `terminal_icon_glyph`, keeping `accessibilityLabel` |
| `AsciiRule` / `DitherSurface` / `PixelGrid` / `AsciiFrame` / `Cursor` / status chrome | glyph text | unchanged |
| `AsciiRule` (`stretch`) | fills measured width | fills measured Cell width; label and gaps reserved |
| `Textarea` / `Composer` | native multiline input | native terminal multiline input; Return submits in `Composer`, Shift+Return adds a line; `cancelling` disables Stop, `fieldTestID` names the native input, and `trailing`/`footer` slots and the focus ref match desktop |
| `DiffView` | native diff with `maxHeight` cap and parse fallback | native Cell diff; `maxHeight` caps the Cell viewport, and a malformed patch shows the same ASCII `[ERR] DIFF UNAVAILABLE` fallback plus `onParseError` |
| `CodeText` / `CodeBlock` | selectable monospace text | leading spaces preserved; tabs expanded to ordinary spaces; `language` highlighting uses the shared nsh-base syntax palette on both dialects; `wrap={false}` scrolls horizontally inside the block |
| `MessageScroller` | native scroll + follow controller | native Cell scroll; same follow state, threshold, jump control and ref |
| `ToolCall` | card with header, command, changes and output | Cell card, ASCII status/prefixes, bounded scroll output, inline byte readout with compact ASCII meter |
| `Bubble` | fit-content bubble capped at 80% | full-width fit-content bubble so long text wraps instead of clipping |
| `Empty` | centered header capped by `max-w-sm` | `EmptyHeader` takes `w-full max-w-sm` so its description wraps inside the bound |
| `DialogBody` | content-sized body capped by its semantic size + scrollbar gutter | content-sized Cell body bounded by its size cap with content padding |
| `AlertAction` | bordered action strip | wrapping Cell action row with native buttons |
| `Badge` (`dot`) | 2×2 LED dot | `■` glyph in the badge's text color |

### P0 agent surface mappings

| Component | GUI dialect | Terminal dialect |
|---|---|---|
| `RefChip` | `@path#range` chip with × remove | middle-truncated path with `@path#range`, `[!]`/`…` state and Backspace removal |
| `AttachmentStrip` | thumbnail/file tiles with optimized sizes and × | `[IMG]`/`[TXT]`/`[PDF]` tiles, byte readings, `[!]` rejection reason and × |
| `QueueList` | bordered action rows with ↑ Take back / × Delete and drag reorder | `>` + `○`/`●` rows, text actions, Alt+↑↓ reorder, same collapse footer |
| `Checklist` | ASCII boxes, pixel meter, blocked notes | `[x]`/`[~]`/`[ ]`/`[!]`, Braille active frame, character meter |
| `DecisionCard` | full card with tone line, Kbd number hints and option buttons | compact card, `[!]`/`[~]` tone, digit options and text footer hints |
| `QuestionForm` | radio/checkbox glyphs, progress marks, underline text field | identical ASCII marks, one-Cell progress and native terminal input |
| `ElapsedTimer` / `ShimmerLabel` | tabular digits with Braille/shade frames | single-Cell Braille frames, `[OK]`/`[ERR]`/`[-]` settled marks; countdown values use the same ASCII time units |
| `Button` copy receipt | copy/check icon and `[OK] Copied` label on the lattice hold | same ASCII label and `[OK]`/`check` fallback, no pixel-only cue |
| `NoticeBanner` / `ErrorState` | `[i]`/`[OK]`/`[~]`/`[!]` symbol with tone bar | identical symbol + word, wrapped actions and folded details |
| `ReconnectBar` | status dot, attempt count, Retry/Cancel/Dismiss | `○`/Braille/`[OK]`/`×` markers, same actions and recovery text |
| `SecretField` | masked field with explicit Show/Hide and validation mark | native terminal input/read-only, `[OK]`/`[ERR]`/Braille status, explicit text buttons |
| `ListPicker` | grouped listbox, marker, meta/badge, star and disabled reason | `:: Group` headings, `▸` marker, text meta/reason, no pixel icons |
| `ReviewFileList` | M/A/D row, tail-truncated path, ± counts, `[✓]`/`[ ]`, filter/sort | same rows in Cells, tail truncation, Alt+↑↓/keys where the base provides them |
| `Composer` P0 slots | header/queue/toolbar chips, `! SHELL`, `[~] WAITING`, `[!] INVALID`, ghost/history | same badge text, native multiline input, Tab ghost accept and Up/Down history |
| `Command` P0 metadata | `/`/`@`/`#` header, source badge, detail and Kbd footer | same text header/badges, Cell key hints, `▸` active row |
| `ToolCall` P0 | status icon + word, `[BG]`, live timer, re-run, tail preview note | `[OK]`/`[ERR]`/`[~]` + word, `[BG]`, tail preview and truncation note, text re-run |
| `Tree` file mode | Pixelarticons folder/file, chevrons, status letters and marks | `▸`/`▾`, M/A/D letters, ± counts, `[✓]`/`[ ]`, loading/error text |
| `FileIcon` | Pixelarticons file categories (`code`, `terminal`, `sliders`, `book-open`, `chart`, `image`, `archive`, `music`, `video`, `file-text`, `file`, `folder`) | one-cell terminal glyph per category (`#`, `>`, `≡`, `▤`, `▥`, `▣`, `♪`, `▸`, `□`, `▰`) |
| `ToggleGroup` segmented | joined 1px border, ink-filled active segment, optional dot | `[Plan] Act` bracket styling, bold active, same disabled reason |
| `DiffView` P0 | scope toolbar, reviewed bar, Accept/Reject hunk buttons, summary strip | unified Cells below 80 columns, text tabs/marks/hunk actions, same events |

### P1 agent surface mappings

| Component | GUI dialect | Terminal dialect |
|---|---|---|
| `HintNote` | `[i]` title, numbered options, inline details and read collapse | same `[i]`/1–9/Enter/Esc marks, wrapped text and one-row read state |
| `PasteChip` | `Pasted text #N · M lines` chip, expandable numbered raw text, remove | same chip text, `▸`/`▾` state, numbered lines and `[OK]`/`×` actions |
| `ImageAttachmentCard` | square thumbnail/placeholder, dimensions, byte before/after, status | `[IMG]`/`[TXT]`/`[PDF]` placeholder, dimensions, byte readings and status words |
| `DraftChip` | saved time, restore and dismiss, hidden when empty | one-row saved time and text actions, hidden when empty |
| `StepGroup` | collapsible group header, `›` step rows, forced-open failures | same `▸`/`▾` header, `›` rows and `[!]` failure reason without pixel icons |
| `KeyValueList` | grouped left-label/right-value rows, right-aligned tabular values | same left/right Cell columns, `—` unknown value and `::` footer |
| `CommentThread` | anchor, comment headers, pending/resolved, drift, quote, composer | text thread with `[✓]`/`●`/`[~]` marks, resolved collapse and native input |
| `ChangeSummary` | file count, `+N −M`, undo and action slot, hidden at zero | same one-row `3 files · +66 −12` text and undo action |
| `FilterBar` | scope/status controls, search, active count, clear, empty result | `/` search icon, bracket segmented scopes and status chips, same clear/empty text |
| `ViewToolbar` | search, filter menu, show-all, export, actions, narrow icon folding | text labels, `/` search icon, same filter menu and show-all state |
| `FindBar` | match count, previous/next, `Aa`/`.*`, error, close | same count and text buttons, `n`/`p` keys and inline error suggestion |
| `AnchorRail` | right-edge turn ticks, status glyphs, hover labels, jump highlight | hidden in terminal so it never covers text |
| `SettingsList` | page title, groups, rows with right controls, keyword search, disabled reasons | same text groups, search field, row descriptions, control slots and reasons |
| `ThemeSwatches` | mini-workbench previews, current `[✓] Current`, hover preview, Auto, disabled reasons | same mini-workbench previews with names/descriptions, `[✓] Current` text marker, Auto/disabled text and optional localized `labels`; no color-only cue |
| `PermissionCard` | status line, real notification triggers, request/test/disable/settings actions | same `[OK]`/`[!]`/`[~]` status, trigger list, text actions and unsupported reason |
| `CommandMeta` | description, wrapped command, cwd, duration, background/kill/output actions | `$` command row, tail/middle-truncated cwd, `●`/`[OK]`/`[!]`/`[BG]` marks and text actions |

### P1 enhancement states

- `Trace` collapsible groups keep the `▸`/`▾` summary row, step count, duration
  and `[!]` failure marker in Cells; failures stay forced open.
- `MessageScroller` keeps the same follow state, jump button with `· N new`
  count, `End` key and latest highlight behavior on a Cell scroll view.
- `Toast` keeps the three-item stack, same-id replacement, timer pause and
  every `[OK]`/`[!]`/`[~]`/`[i]` tone in the terminal.
- `Composer` keeps `! SHELL`, `[~] WAITING`, `[!] INVALID`, ghost text and
  disabled reasons as text on its native terminal input.
- `QueueList` keeps inserted correction numbers, `●` insert note, withdraw
  action and 2-second confirmation fade (immediate under reduced motion).
- `Progress` keeps the terminal bar and renders the P1 label slot with the
  same screen-reader count and completion copy.
- `Tabs` keeps Delete close, `+N` overflow, unread/running words, and
  Alt+←→ reorder in the one-row terminal tab list.
- `Breadcrumb` keeps middle truncation and `Copy`/`[OK]` receipt as text in
  the terminal trail.

### P2 agent surface mappings

| Component | GUI dialect | Terminal dialect |
|---|---|---|
| `HistorySearchPopover` | anchored 1px popover with highlighted matches, `›` selection and `1/N` count | same one-row search input and result list, `[match]` highlighting, `›` marker and key hints |
| `VoiceButton` | square icon button, waveform bars, pulse, timer and status words | `[mic] Speak` / `[REC] Stop`, `[REC] Recording 00:07`, `[OK]`/`[!]` status and the same disabled reasons |
| `ChecksList` | no-frame rows with `[OK]`/`[ERR]`/`[~]`/`—`, durations, failure tail and text actions | same row marks, waiting word, numbered log tail, full-log scroll and Rerun/Open log text actions |
| `LayoutSwitcher` | segmented `Edit`/`Split`/`Full` with icon labels, panel/terminal toggles and Kbd caps | `[Edit] Split Full` bracket segmented row, text toggles and key labels; unavailable Full is greyed with its reason |
| `ShortcutRecorder` | 1px recording box, Kbd keycaps, pulse, platform modifiers and conflict text | `Ctrl+K` cell text, `[~] Waiting for keys...` recording row, Esc cancel and named conflict |
| `DensitySwitch` | segmented `Compact`/`Cozy`/`Spacious`, `A− 14px A+` stepper and bound reasons | same bracket segmented row, `14px` readout, `[i] Min/Max` reasons and host TUI cell note |
| `BrowserBar` | back/forward, mono address input, refresh/open, Desktop/Mobile segmented row and breakpoint readout | `←`/`→`, address input, `Refresh` / `↗ Open` text actions, `[Desktop] Mobile` segmented row and breakpoint |
| `AnnotatedScreenshot` | image container with numbered square markers, editable rows and insert button | `[IMG] name · N annotations` header, numbered text rows, `×` delete and `↵ Insert` action |

### P2 enhancement states

- `Progress` keeps the terminal bar for budget states and renders the same
  normal, warning, exceeded, unlimited, unknown and disabled copy in text,
  with `[~]`/`[!]` marks and no track when the limit is absent or unknown.
- `ToggleGroup` keeps its bracketed segmented row and renders the selected
  description caption below the group; disabled items keep their `· reason`.
- `Tabs` shows `+` for adding and `[i] Max 12 tabs` at the cap, keeps the
  one-row `[label×]` close text and `+N` overflow menu, and preserves add/close
  events in the terminal.

## Preview

```sh
# inside examples/gallery
./tools/preview-tui.sh
# or directly
nsh run --target tui
```

The terminal host uses a shell designed for the Cell grid rather than a
scaled-down desktop frame:

- **80×24 compact**: text-only header, search, palette, GitHub and a `Menu`
  dialog for navigation; no persistent sidebar. Component pages, Icons,
  Motion and Blocks stack into one full-width column.
- **100-column detail**: the text navigation bar (Home, Components, Icons,
  Motion, Blocks) is visible while the sidebar stays hidden, so wrapped prose
  and live specimens keep the full width.
- **120×40 and wider**: the text nav, component sidebar and two-column catalog
  or workbench layouts come together.

Every component page has a live `TUI SPECIMEN` / Cell-dialect preview, plus
`Preview`, `Usage` and `API` tabs, the `:: TUI CONTRACT` summary, and previous
/ next navigation. The command palette (`Ctrl+K` in terminals, or `Cmd+K` in
hosts that report the Command modifier) opens over a focused control as well
as an unfocused one. Use the terminal key scheme (Tab to focus, Enter/Space
to activate, arrows/Home/End to move within tabs and variants, Esc to close
overlays, scroll keys to read); focus changes have text/background cues, not
color alone.

Automated coverage:

```sh
nsh test examples/gallery --target tui --filter "terminal"
```

runs the terminal-only gallery tests: the TUI catalog, every component page
smoke sweep, LED/Skeleton/control adapters, menu marks, command-palette
keyboard access and Cell-row text wrapping. Without `--target tui` the same
tests are skipped.

## Known NSH terminal backend limits

These are `nsh-platform-tui` limits, not nsh-glyph styles: the native
`nsh_base::Terminal` VT emulator view is not drawn by the terminal host (its
frame stays an empty box), and the gallery's `Terminal` page still previews
its frame and status chrome. Other SVG pictures rasterize to Braille or
half-block cells; on 16-colour terminals pictures fall back to their label.
Focus rings, outlines, shadows, opacity, gradients and non-translation
transforms are intentionally left out by the terminal painter.

## Notes for new components

1. Keep behavior on `nsh/base`. Do not encode meaning in `ring-*`, opacity,
   fills or motion.
2. Put a visual branch behind `crate::ui::foundation::terminal::is_terminal()`
   and keep the same props/events.
3. Pixel view grids (`size-[Npx]`, sub-Cell gaps, tiny fills) need a glyph
   encoding in the terminal; use Braille 2×4 for dot matrices, block/box
   drawing for rulers and bars.
4. If a `nsh/base` control renders its own terminal form, do not mount your
   custom indicator as a child that survives; use the base `indicator` /
   `track` / `thumb` props or omit the part in the terminal.
5. When size comes from the app's classes in a terminal, remember content
   boxes take their height from content: make the fill absolute (as
   `Skeleton` does) so `h-*` classes still apply.
6. Add terminal classes to the component's `every_class_is_known_to_nsh`
   test and to the TUI gallery tests when behavior changes.
7. A container's `max-w-*` does not narrow the room its children measure in
   when it is narrower than the parent's width. Give the container an explicit
   width alongside the maximum (as `EmptyHeader` does with `w-full`), or let
   the text take the available width (as `Bubble` does with `max-w-full` in
   the terminal); otherwise measured text wraps to the wider room and clips
   at the box edge.
