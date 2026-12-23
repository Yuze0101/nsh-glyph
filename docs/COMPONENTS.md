# Component inventory

This is the component inventory for `nsh-glyph`, grouped by the 13 runtime
families the gallery catalog uses.

## Catalog

The gallery catalog holds **165 entries**:

- **132 pages**, each addressable at `/c/<id>`;
- **142 selectable variants**, which includes 10 extra variant entries that
  share a page with their family (for example `ToggleGroup` on the `Toggle`
  page and `Tooltip` and `HoverCard` on the `Popover` page); and
- **23 composition-only parts**, which are searchable with their own usage
  and API metadata but are shown inside their parent demo rather than as
  variant tabs.

165 = 132 pages + 10 extra variant entries + 23 composition-only parts.

| Family | Entries | Pages | Variants | Parts |
|---|---:|---:|---:|---:|
| Actions | 1 | 1 | 0 | 0 |
| Basics | 22 | 20 | 1 | 1 |
| Drag & Drop | 2 | 2 | 0 | 0 |
| Forms | 21 | 20 | 1 | 0 |
| Overlays | 10 | 7 | 2 | 1 |
| Menus | 27 | 8 | 3 | 16 |
| Layout | 16 | 15 | 1 | 0 |
| Chat | 46 | 39 | 2 | 5 |
| Data | 4 | 4 | 0 | 0 |
| Documents | 6 | 6 | 0 | 0 |
| Workspace | 2 | 2 | 0 | 0 |
| ASCII | 7 | 7 | 0 | 0 |
| Motion | 1 | 1 | 0 | 0 |

Every catalog entry has a Rust implementation or crate re-export, an explicit
usage snippet and generated API metadata. All components follow the library
contract in [DESIGN.md](../DESIGN.md) and the terminal behavior in
[TUI.md](TUI.md).

## Component inventory

Component names are the TSX exports of the `#[native_module("nsh-glyph")]`
registry and their Rust counterparts; the Rust crate is the source of truth.
The Rust components with no standalone catalog page are listed under
[Rust-exported components without catalog pages](#rust-exported-components-without-catalog-pages).

### Actions

| Component | Role | Notes |
|---|---|---|
| `Button` | Page | Default, secondary, outline, ghost, destructive, link and ASCII treatments; sizes from `xs` to `lg` plus icon sizes; optional label truncation; `copyValue` copies on press and swaps to a lattice receipt (`[OK] Copied` by default). |

### Basics

| Component | Role | Notes |
|---|---|---|
| `FileIcon` | Page | Path- or file-name-derived file-type icon (code, shell, config, docs, data, image, archive, audio, video and generic) with directory mode and one-cell terminal glyph fallbacks. |
| `Alert` | Page | Attention callout with info, success, warning and danger tones, ASCII state and a structured action area. |
| `AlertAction` | Part of `Alert` | The structured action row inside an alert. |
| `AspectRatio` | Page | Fixed-ratio media surface. |
| `Avatar` | Page | Initials and tones, with `AvatarBadge`, `AvatarGroup` overlapping rows and `AvatarGroupCount` overflow counts. |
| `Badge` | Page | Compact status, provenance and count labels; terminal `dot` uses the `■` glyph. |
| `Breadcrumb` | Page | Printable-ASCII path with long-path middle truncation, full-path tooltip, optional copy with `[OK]` receipt and unreachable marks. |
| `Card` | Page | Terminal-header surface with header, title, description, action, content and footer parts. |
| `Empty` | Page | Composable empty view with header, media, title, description, content and actions. |
| `Item` | Page | Structured rows and selectable two-line cards with media, content, badges, actions, selection, disabled state, press and compact density. |
| `Kbd` | Page | Hard-edged flat key cap for shortcuts and sequences, with `KbdGroup` for combinations. |
| `Label` | Page | Standalone label with native association support. |
| `Pagination` | Page | One-based page navigation with previous, next, link, current and ellipsis states. |
| `Progress` | Page | Segmented native progress bar; label slot with screen-reader count and completion copy; budget `used`/`limit` states for normal, warning (>=80%), exceeded, unlimited, unknown and disabled. |
| `AsciiMeter` | Variant of `Progress` | Selectable, copyable text meter for logs and screenshots. |
| `Separator` | Page | Quiet semantic divider, horizontal or vertical. |
| `Skeleton` | Page | Stepped loading placeholder. |
| `Spinner` | Page | Stepped dot-matrix activity indicator with five frame families; visible `label` or spoken-only `accessibilityLabel`. |
| `RefreshIndicator` | Page | ASCII pull-to-refresh chip. |
| `Stat` | Page | Muted label over a figure with unit and note; `StatGroup` lays figures out on a wrapping row. |
| `Table` | Page | Dense table family with header, body, footer, row, head, cell and `TableCaption` parts. |
| `StatusLine` | Page | Single-line health and runtime status row. |

### Drag & Drop

| Component | Role | Notes |
|---|---|---|
| `DragDrop` | Page | One surface for both ends of a drag: a source with a JSON value and preview chip, a drop zone filtered by kind, or both. |
| `SortableList` | Page | Vertical rack list that reorders rows by native drag or keyboard move buttons. |

### Forms

| Component | Role | Notes |
|---|---|---|
| `ButtonGroup` | Page | Joined buttons, inputs and text with collapsed interior borders and shared seams, plus `ButtonGroupText` and `ButtonGroupSeparator`. |
| `Toggle` | Page | Two-state action with icon, label, variants and four sizes. |
| `ToggleGroup` | Variant of `Toggle` | Single or multiple pressed group sharing icon, variant and size; segmented single mode, dot items, descriptions, selected-description caption (`showDescription`), disabled reasons and focus-scoped arrow-key roving. |
| `Checkbox` | Page | ASCII checked, empty and indeterminate states. |
| `Field` | Page | Label, control, help and error in one accessible field, with field set, legend, group, content, label, title, description, error and separator parts. |
| `Input` | Page | Native text field with a terminal finish. |
| `InputGroup` | Page | Addons, actions and text composed around one field. |
| `InputOtp` | Page | Fixed cells for one-time codes and pasted values. |
| `NativeSelect` | Page | Native selector styled as part of the system. |
| `RadioGroup` | Page | One choice from a visible, keyboard-native group, with `Radio` and `RadioGroupItem`. |
| `Slider` | Page | Native-adjustable range with optional `marks`/`stepLabels`, current-value bubble (`valueLabel`/`showValue`), tick marks and labels. |
| `Switch` | Page | Binary setting with a 3×7 dot-matrix track and 3×3 pixel thumb stepping through two detents. |
| `Textarea` | Page | Native multiline field surface with submit behavior, selection, `onPaste` stating the full `PasteEvent` (`text`, `File`s, `tooLarge`, local `file:` URLs) plus `pasteMaxSize`/`pasteBehavior`, key events, tab-safe rendering and focus ref. |
| `Composer` | Page | Prompt composition with an ASCII prompt, native multiline input, Send/Stop, `onPaste` full paste payload with `pasteMaxSize`/`pasteBehavior`, `allowEmptySubmit` (submit with an empty field for attachment-only prompts), hint/error, `cancelling`, `fieldTestID`, focus ref, `header`/`queue`/`toolbar` slots, `mode`, ghost suggestion (Tab or Right arrow; never sends), `listContinuation` (default true: Shift+Enter continues `-`/`*`/`+`, numbered and task lists), history and disabled reason. |
| `NumberInput` | Page | Numeric field with ASCII step controls and clamped values. |
| `DatePicker` | Page | Calendar picker for dates, ranges and optional time. |
| `TimeField` | Page | Segment-based time editing with 12/24-hour cycles. |
| `ColorPicker` | Page | Color editor with explicit ASCII labels and values, plus `ColorArea`, `ColorSlider`, `ColorField`, `ColorSwatch` and `ColorEyeDropper`. |
| `SecretField` | Page | Masked secret input with explicit Show/Hide, validation states, env-var source, safe labels and no secret content in logs or accessibility labels. |
| `SettingsList` | Page | Grouped settings rows with `SettingsGroup`/`SettingsRow`, controls, keywords search, disabled reasons and saving/error states. |
| `ThemeSwatches` | Page | Mini-workbench theme preview cards with current marker, hover preview, Auto option and disabled reasons. |

### Overlays

| Component | Role | Notes |
|---|---|---|
| `Dialog` | Page | Centered modal surface with `DialogTrigger`, `DialogContent`, `DialogHeader`, `DialogTitle`, `DialogDescription`, `DialogFooter` and `DialogClose`; focus containment and native dismissal. |
| `DialogBody` | Part of `Dialog` | Bounded, scrollable dialog body that keeps the header and footer visible. |
| `AlertDialog` | Page | Confirmation layer that interrupts with one clear choice and its trigger, header, footer, title, media, description, action and cancel parts. |
| `Sheet` | Page | Edge surface for inspectors and contextual detail. |
| `Drawer` | Page | Bottom or edge drawer for dense secondary work. |
| `Popover` | Page | Non-modal anchored surface with trigger, content, header, title, description and footer. |
| `Tooltip` | Variant of `Popover` | Short hint on hover or keyboard focus. |
| `HoverCard` | Variant of `Popover` | Richer preview that stays out of the main flow. |
| `ImageViewer` | Page | Full-screen image over the page ground. |
| `Toast` | Page | Controlled toasts and a global timed `Toaster`; configurable stack cap, same-id replacement and hover/focus timer pause. |

### Menus

| Component | Role | Notes |
|---|---|---|
| `NavigationMenu` | Page | Hover- and focus-open navigation with one shared animated viewport, controlled open state, Escape, outside presses and keyboard movement. |
| `DropdownMenu` | Page | Anchored action menu with keyboard navigation and submenu, trigger, item, checkbox/radio item, label, separator, shortcut, group and content parts. |
| `MenuButton` | Variant of `DropdownMenu` | Data-driven button for the platform's native menu. |
| `Submenu` | Part of `DropdownMenu` | Nested menu row with back-aware sheet presentation. |
| `ContextMenu` | Page | Actions invoked from a right click or long press, with the menu parts and checkable rows. |
| `Menubar` | Page | Composable persistent row of application-style menus. |
| `ApplicationMenuBar` | Variant of `Menubar` | Platform application menu drawn as an ASCII menubar where the system does not provide one. |
| `Select` | Page | Compact controlled option list: `Select`, `SelectTrigger`, `SelectValue`, `SelectContent`, `SelectItem`, `SelectGroup` and `SelectLabel`. |
| `Combobox` | Page | Searchable option field with multi-selection. |
| `ComboboxChips`, `ComboboxChip`, `ComboboxTrigger`, `ComboboxContent`, `ComboboxItem`, `ComboboxGroup`, `ComboboxLabel`, `ComboboxGroupLabel`, `ComboboxEmpty`, `ComboboxOption` | Parts of `Combobox` | Chips before the input, the disclosure, the filterable list and its groups, labels, empty state, options and render hooks. |
| `EmojiPicker` | Variant of `Combobox` | Searchable grouped emoji panel with recents, skin tones and custom cells. |
| `Command` | Page | Native-filtered command palette with keyboard control, trigger prefixes, source badges, descriptions, recent group, detail view and footer hints. |
| `CommandRow`, `CommandHeading`, `CommandEmpty`, `CommandShortcut`, `CommandSeparator` | Parts of `Command` | Palette rows, group headings, empty state, key caps and section rules. |
| `ListPicker` | Page | Searchable, keyboard-driven listbox with groups, favorites, disabled reasons, loading skeleton, no-results clear and empty states. |

### Layout

| Component | Role | Notes |
|---|---|---|
| `Accordion` | Page | Stacked disclosure headings with native expanded state and item, trigger and content parts. |
| `Collapsible` | Variant of `Accordion` | Single inline disclosure for details and settings. |
| `Calendar` | Page | Month and date selection with dense day cells. |
| `Carousel` | Page | Previous, next and direct page selection with content, item, arrow and pagination parts. |
| `NavStack` | Page | Native route stack with preserved page state; re-exported from `nsh_base` (`nsh::NavStack`), not a `nsh-glyph` wrapper. |
| `NavPage` | Page | Route page with terminal header and dismissal hooks; re-exported from `nsh_base` (`nsh::NavPage`), not a `nsh-glyph` wrapper. |
| `Tabs` | Page | Layered sections with boxed and underlined selected states; closable tabs, `+N` overflow menu, unread/running states, drag and Alt+Arrow reorder, Delete close and an `addable` control capped at 12 tabs. |
| `Stepper` | Page | Completed, active and pending process steps. |
| `Toolbar` | Page | Dense row of related document actions. |
| `TitleBar` | Page | Square window chrome with title, status and actions. |
| `Resizable` | Page | Split panes with drag, keyboard steps, Home/End limits, double-click reset, remembered sizes, collapsible panels and narrow-stack layout; `withHandle` shows a live drag readout, and `renderHandle` receives a `ResizablePanelHandleContext` with the live panel `sizes` (`index` is the boundary after that visible panel, so the right/after panel is `index + 1`). The catalog page groups `ResizablePanelGroup`, `ResizablePanel` and `ResizableHandle`, which are the exported component names. |
| `ScrollArea` | Page | Bounded region with native scroll behavior. |
| `Sidebar` | Page | Composable workspace rail with groups, menu buttons, separator, inset and provider parts. |
| `Scrollbar` | Page | Square overlay scrollbar for native scroll views. |
| `SplitView` | Page | Native three-column navigation workspace. |
| `CollapsingHeader` | Page | Header that shrinks into a bar as the page scrolls, with backdrop, bar, title and description parts. |

### Chat

| Component | Role | Notes |
|---|---|---|
| `Attachment` | Page | File or media attachment with metadata and state, with media, content, title, description, actions, trigger and group parts. |
| `Bubble` | Page | Conversational content with direction, grouping and reactions. |
| `Marker` | Page | System note, status row or labeled separator. |
| `Message` | Page | Avatar, header, body and footer in one turn, with avatar, content, header, footer and group parts. |
| `MessageScroller` | Variant of `Message` | Bounded transcript with controlled auto-follow, pause threshold, initial end, custom jump control, unread jump count, latest highlight, End key and ref `scrollToEnd`. |
| `Direction` | Variant of `Message` | Incoming, outgoing and system conversation direction. |
| `ToolCall` | Page | Tool call card with status, live duration, background mark, re-run, command, changed files and a bounded lazy output viewer. |
| `ToolCallHeader`, `ToolCallCommand`, `ToolCallChanges`, `ToolCallFile`, `ToolCallOutput` | Parts of `ToolCall` | Tool name/status/duration/exit header, selectable command, bounded changed-file list and row, and bounded output preview with expansion, lazy-load progress and open-file action. |
| `RefChip` | Page | Removable `@` reference with path, range, preview loading/failure, plain-text write-back and Backspace removal. |
| `AttachmentStrip` | Page | Staged attachments with size budget, optimization toggle, rejection reasons, adding/empty states, removal and optional pixel image `thumbnail` (pixel dialects; terminal keeps the kind glyph). |
| `QueueList` | Page | Queued follow-ups with take-back, delete, drag/Alt+Arrow reorder, collapse, editing state, numbered inserted corrections, withdraw event and reduced-motion fade. |
| `Checklist` | Page | Data-decoupled tasks with ASCII `[x]`/`[~]`/`[ ]`/`[!]` marks, progress meter, notes, folding and blocked rows. |
| `DecisionCard` | Page | Approval card with risk tone, preview, default-safe options, number/Enter/Esc keys, note, submitting/decided/expired states. |
| `QuestionForm` | Page | Keyboard single/multiple/yes-no/text questions with progress, read-back, skip/cancel, validation and one answer array. |
| `ElapsedTimer` | Page | Injectable-clock duration readout with running, paused, timeout, compact and Braille/shade frames; countdown via `endsAtMs`/`remainingMs` with spoken remaining text. |
| `ShimmerLabel` | Page | Stepped activity label with slowed/reduced motion and success, failed and cancelled states. |
| `NoticeBanner` | Page | Inline info/success/warning/danger notice with symbol + color, actions, collapsible details and dismissal. |
| `ErrorState` | Page | Error line with code/tone, redacted details, guarded retry, cooldown, copy receipt, switch/edit actions and recovered state. |
| `ReconnectBar` | Page | Connection status with disconnected/reconnecting/recovered/abandoned states, attempt counts, retry/cancel and collapse. |
| `ReviewFileList` | Page | Changed-file list with M/A/D status, line counts, reviewed marks, all/modified filter, recent sort and context-menu hooks. |
| `HintNote` | Page | Non-blocking hint with numbered choices, inline details, read collapse and dismissal. |
| `PasteChip` | Page | Pasted-text chip that expands to numbered raw lines and restores the exact text on send. |
| `ImageAttachmentCard` | Page | Square image attachment with dimensions, optimization sizes, status placeholders, preview and removal. |
| `DraftChip` | Page | Saved-draft chip with time, restore confirmation and dismiss, hidden when empty. |
| `StepGroup` | Page | Collapsible tool-step group with summary, count, duration, forced-open failures and show-all. |
| `KeyValueList` | Page | Left-label right-value rows with groups, units, unknown values, dense mode and machine-voice footer. |
| `CommentThread` | Page | Anchored inline comment thread with pending/resolved states, drift, reopen, quote and read-only modes. |
| `ChangeSummary` | Page | Changed-file count strip with added/removed readings, undo, actions and hidden zero state. |
| `FilterBar` | Page | Session filter bar with scopes, status, search, active count, clear and empty results. |
| `ViewToolbar` | Page | Transcript toolbar with search count, filter menu, show-all toggle, export and action slot. |
| `FindBar` | Page | Inline find bar with match count, previous/next, case and regex toggles, errors and close. |
| `AnchorRail` | Page | Right-edge transcript rail with turn ticks, status glyphs, hover labels and keyboard jumps. |
| `PermissionCard` | Page | Notification permission card with real triggers, request/test/disable/settings actions and unsupported reasons. |
| `CommandMeta` | Page | Command row with cwd, duration, background and kill confirmation, output entry and exit codes. |
| `HistorySearchPopover` | Page | Reverse history search over host `entries[]` with match highlighting, arrow selection, `1/N` count, Enter fill, Esc restore and per-project isolation. |
| `VoiceButton` | Page | Square voice control with idle, recording (timer + waveform), transcribing, complete, error, unavailable and busy states plus toggle/hold activation. |
| `ChecksList` | Page | No-frame check list with `[OK]`/`[ERR]`/`[~]`/`—` marks, durations, auto-expanded failure tail, full-log scroll, rerun and open-log events. |
| `LayoutSwitcher` | Page | Edit/Split/Full segmented layout bar with bottom-panel and terminal toggles, Kbd shortcut labels, full-screen TUI reason and narrow wrapping. |
| `ShortcutRecorder` | Page | Keybinding row capturing combos with modifier normalization, platform keycaps, named conflicts, reset default, Esc cancel and disabled reasons. |
| `DensitySwitch` | Page | Compact/Cozy/Spacious segmented density plus bounded font-size stepper with min/max reasons, reset, TUI cell note and disabled state. |
| `BrowserBar` | Page | Preview address bar with URL validation, navigation, refresh, desktop/mobile width switch, external open, annotation toggle and unavailable reasons. |
| `AnnotatedScreenshot` | Page | Screenshot annotation block with numbered markers, editable rows, placement mode, readonly/error/empty states and insert-into-input callback. |

### Data

| Component | Role | Notes |
|---|---|---|
| `Plot` | Page | Native NSH plot engine with line, area, bar, rule, dot, cell, grid, axis, label, pie, arc, radial, Sankey and treemap marks, plus 21 live gallery scenarios and the reusable chart recipes. |
| `DataTable` | Page | Native data grid with fixed, grouped, resized and moved columns, sorting, row/cell/range selection, loading state and the complete `DataTableApi` ref surface. |
| `Tree` | Page | Expandable hierarchy with branch structure; file-review mode with M/A/D status, ± counts, reviewed marks, filters, query pruning, lazy folders, loading/error rows and context-menu hooks. |
| `Trace` | Page | Step lines with status and collapsible detail, including collapsible groups with summary, count, duration and forced-open failures. |

See [PLOT_SCENARIOS.md](PLOT_SCENARIOS.md) for the chart scenario contract.

### Documents

| Component | Role | Notes |
|---|---|---|
| `DiffView` | Page | Native split or unified diff with inline changes, collapsed context, `maxHeight`, `onParseError` fallback, scope toolbar, per-file reviewed bar, hunk accept/reject, summary strip and path-correct hunk events. |
| `CodeBlock` | Page | Composable code block family: the exported root is `CodeBlockView` (the gallery demo aliases it as `CodeBlock`), with `CodeBlockHeader`, `CodeBlockTitle`, `CodeBlockActions`, `CodeBlockCopyButton`, `CodeBlockContent`, `CodeBlockLine` and `CodeBlockFooter`; copy, line numbers, diff line states, `language` syntax highlighting in desktop and TUI, and `wrap`/horizontal scroll. |
| `CodeText` | Page | Selectable code/output text preserving leading whitespace, with tab stops expanded to ordinary spaces. |
| `Editor` | Page | Native code editor with language highlighting, folding, search and diagnostics. |
| `TextView` | Page | Markdown and HTML document view; flat borderless/transparent root by default (add `border border-border bg-card p-3` to frame it). Math (`$…$`, `$$…$$`, `\(…\)`, `\[…\]`, fenced `math`, and bare `\begin{…}…\end{…}` environments) typesets on desktop and falls back to TeX for malformed formulas; `options.streaming` repairs open Markdown while streaming; fenced code highlights by language, with `codeBlockActions` (`copy`) and `renderCodeBlock` for per-block wrap/content; supports `renderMath`/`renderImage`/`renderCustom` and `onLinkPress`. `tableLayout="fit"` shares each desktop table's columns in the view and wraps cells (headers keep muted cell backgrounds), while default `"scroll"` keeps nsh/base floors; TUI tables remain box-drawing cells. |
| `RichEditor` | Page | Schema-driven rich text with plugins, tables and native input. |

The document, workspace and data-table components wrap `nsh/base` while
preserving its props, events and ref methods:

- `DiffView`, `Editor`, `RichEditor`, `TextView`, `DockArea` and `Terminal`
  run the upstream view in the wrapper's scope and keep the `nsh/base` prop
  and event surface; `Terminal` exposes the complete `TerminalApi` ref:
  `write`, `reset`, `text`, `focus` and `clearInput`.
- `DataTable` preserves the complete upstream prop, event and `DataTableApi`
  ref surface. Its ASCII defaults are merged before app-provided part classes,
  so application styling still wins.
- `ApplicationMenuBar` wraps `nsh_base::MenuBar` and forwards the platform
  menu-bar class surface without reimplementing native menu behavior.
- Overlays, menus and advanced controls delegate focus, dismissal, keyboard
  handling and accessibility to `nsh/base` wherever a counterpart exists.

### Workspace

| Component | Role | Notes |
|---|---|---|
| `DockArea` | Page | Dockable tabs, splits and workspace regions with drag, resize and compact mode. |
| `Terminal` | Page | Native VT terminal emulator and input surface with program output, input, resize reporting and the complete `TerminalApi` ref surface. |

### ASCII

| Component | Role | Notes |
|---|---|---|
| `AsciiRule` | Page | Labeled rules, repeated printable-ASCII dividers and container-width stretching. |
| `PixelGrid` | Page | Fixed pixel-cell grid surface for dot-pixel texture and spacing. |
| `DitherSurface` | Page | Optional dithered or scanline surface for callouts. |
| `DotMatrix` | Page | Unicode shade, 2×4 Braille and physical LED dot-matrix renderer. |
| `DotDigits` | Page | 5×7 matrix-dot numerals and telemetry readouts in LED, Braille or Unicode. |
| `Cursor` | Page | Blink/static block, underscore or bar terminal cursor. |
| `PixelIcon` | Page | 704 open-source 24×24 pixel icons from Pixelarticons (MIT) with currentColor theme tinting and one-cell terminal fallbacks. |

### Motion

| Component | Role | Notes |
|---|---|---|
| `PixelMotion` | Page | 5×5 LED frame primitive for orbit, scan, wave, flip, dither and blink motion. |

## Rust-exported components without catalog pages

These components are implemented and registered in the Rust crate
(`src/lib.rs`), and many are used by the gallery, but they are not separate
gallery catalog entries or routes.

### Chart family

`src/ui/data_viz/chart.rs` exports and registers the chart container family
built on `nsh_base::plot`. The gallery Plot page shows the `Chart` usage
snippet alongside the five chart recipes, and the gallery demo sources include
`Chart`/`ChartLegend`/`ChartTooltip` branches.

| Component | Notes |
|---|---|
| `Chart` | Complete chart container owning typed rows, per-series config, scales, axes, a grid, a hover tooltip and an optional legend; children are `ChartArea`, `ChartBar` and `ChartLine` marks built with `chart_area`, `chart_bar` and `chart_line`. |
| `ChartContainer` | The chart container surface; `chart` builds a configured chart, and `ChartSeries`, `ChartConfigItem` and `ChartTone` describe its data and tones. |
| `ChartLegend` / `ChartLegendContent` | Configured chart legend with swatches, alignment and accessibility label; `chart_legend` builds one. |
| `ChartTooltip` / `ChartTooltipContent` | Chart tooltip for one row of series values or a single-value title/value/description tooltip; `chart_tooltip` builds one. |
| `ChartArea` | Registered area mark child of `Chart`. |
| `ChartBar` | Registered bar mark child of `Chart`. |
| `ChartLine` | Registered line mark child of `Chart`, with optional dots and curves. |
| `Sparkline` | Compact multi-line ASCII sparkline (glyph ramp over `ChartSeries`) with optional `max` and `accessibilityLabel`; `sparkline` builds one. It is distinct from the `Plot`-based sparkline rows used by the Watchlist scenario. |

### Native Plot marks

`src/ui/data_viz/plot.rs` exports and registers the `Plot` component and its
registered marks and helpers: `Plot`, `PlotAppearScope`, `Line`, `Area`, `Bar`,
`Rule`, `Dot`, `Cell`, `Grid`, `PlotAxis`, `PlotLabel`, `Pie`, `Arc`,
`RadialLine`, `RadialGrid`, `Sankey` and `Treemap`, with constructor helpers
(`plot`, `plot_appear_scope`, `line`, `area`, `bar`, `rule`, `dot`, `cell`,
`grid`, `axis`, `plot_axis`, `plot_label`, `pie`, `arc`, `radial_line`,
`radial_grid`, `sankey`, `treemap`). The marks carry `Plot`'s pointer and
keyboard interaction, accessibility, animation and accessibility labels.

### Chart recipes

`src/ui/data_viz/recipes.rs` exports and registers five reusable chart
recipes over the same native Plot engine:

| Component | Notes |
|---|---|
| `WaterfallChart` | Signed waterfall bars with totals; rows are `WaterfallRow`. |
| `FunnelChart` | Centered stage bars; stages are `FunnelStage`. |
| `CandlestickChart` | Open/close bodies over high/low wicks; rows are `CandlestickRow`. |
| `HeatmapChart` | Cell heatmap over row fields; data, `x`, `y`, `value` and `label` props. |
| `RadarChart` | Multi-series radar over `RadarSeries`. |

Each has Rust constructor helpers (`waterfall_chart`, `funnel_chart`,
`candlestick_chart`, `heatmap_chart`, `radar_chart`). They use the same Plot
events, motion and accessibility behavior as the raw plot marks; the gallery
Plot page composes the 21 scenarios directly so each keeps its own data model.

### Signature recipes

`src/ui/recipes/` exports and registers five signature terminal
compositions, also available through Rust constructors
(`terminal_window`, `boot_sequence`, `log_viewer`, `process_table`,
`status_dashboard`):

| Component | Notes |
|---|---|
| `TerminalWindow` | Window chrome with `::` title bar, right status, content and optional prompt/actions footer. |
| `BootSequence` | Ordered `BootLine` log with `BootState` states, optional overall `progress` and accessible list semantics. |
| `LogViewer` | Dense scrollable `LogEntry` list with `LogLevel` tones and a `maxRows` cap. |
| `ProcessTable` | Process rows (`ProcessRow`, `ProcessState`) with state badges and progress bars. |
| `StatusDashboard` | Compact status title with grouped `DashboardMetric` status rows, optional progress and footer content. |

### AsciiFrame

`AsciiFrame` (`src/ui/frame.rs`) is exported and registered in the crate root
and used inside gallery compositions. It is a hard-edged frame with a
`:: TITLE` solid style, a `⌜ ⌝ ⌞ ⌟` corner-bracket style or `╔═` double-line
chrome, with default, accent and danger tones (`ascii_frame(title)`). It has
no standalone catalog page.

## Themes

`nsh-glyph` reads the app's design tokens as `nsh/base` does, so the built-in
themes are theme files read through `Theme` and switched at run time.

| Theme | Notes |
|---|---|
| `Theme` module | `themes()`, `currentThemeId()`, `selectTheme(id, fonts?)`, `setFonts(fonts)`, `resetFonts()` over `set_tokens`; `ThemeFonts` has `fontMono`, `fontDisplay` and `fontSans` CSS family lists and preserves the selected theme colors. Rust functions are `select_theme`, `set_theme_fonts`, `reset_theme_fonts` and `theme_of`. |
| ASCII Terminal (`ascii`) | Paper and near-black surfaces with a signal orange accent (`#d95d16` light, `#ff7a1a` dark). |
| Amber Phosphor (`amber`) | A warm amber terminal palette (`#ffb000`). |
| Monochrome (`monochrome`) | Pure black and white with no chromatic accent. |

## Core NSH primitives

`Text`, `Image`, `Scroll`, `List`, `Canvas`, `Shader`, `WebView` and `Video`
are `nsh` core elements, not `nsh/base` components. They remain available
from `nsh` and are intentionally not wrapped by this visual component layer.
`nsh-glyph` compositions use them directly where a surface needs media,
scrolling or a canvas.
