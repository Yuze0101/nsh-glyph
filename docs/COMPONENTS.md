# Component completion plan

This is the authoritative completion checklist for `nsh-glyph`.

## Definition of complete

A component or family is complete only when all of these exist:

- a Rust `#[component]` implementation and public props/events;
- Rust constructors and crate-root exports;
- TSX registration through `#[native_module("nsh-glyph")]`;
- `nsh/base` behavior where a counterpart exists;
- dot-pixel / printable-ASCII presentation;
- accessibility labels, roles and decorative hiding where relevant;
- a test proving every Tailwind class is known to NSH;
- use in the TSX documentation showcase with a live preview, either directly or
  in a composition;
- generated API metadata and an accessibility note in the showcase;
- a row in this checklist.

## Status

Legend: `[x]` complete, `[ ]` missing.

The showcase catalogs these components in the reference `nsh-shadcn` order:
Actions, Basics, Forms, Overlays, Menus, Layout and Chat, followed by the
extended Data, Documents, Workspace, Recipes, ASCII and Motion families. The
sections below remain the component-by-component implementation checklist.

### Foundation primitives

| Status | Component | Notes |
|---|---|---|
| [x] | `AsciiRule` | Labeled rules, repeated dividers and container-width stretching |
| [x] | `PixelGrid` | Fixed pixel-cell grid surface |
| [x] | `DitherSurface` | Optional dither/scanline surface |
| [x] | `DotMatrix` | Unicode shade, 2x4 Braille and physical LED dot-matrix renderer |
| [x] | `DotDigits` | 5x7 matrix-dot numerals and telemetry readouts |
| [x] | `PixelMotion` | 5x5 LED frame motion: orbit, scan, wave, flip, dither and blink |
| [x] | `Cursor` | Blink/static terminal cursor |
| [x] | `PixelIcon` | Pixelarticons 24×24 pixel icons with one-cell terminal fallbacks |
| [x] | `FileIcon` | Path-derived file-type icon categories (code, shell, config, docs, data, image, archive, audio, video) with directory mode and terminal glyphs |

### Actions and basics

| Status | Component | Notes |
|---|---|---|
| [x] | `Button` | Default, secondary, outline, ghost, destructive, link and ASCII; optional label truncation; `copyValue` copies on press and swaps to a lattice receipt (`[OK] Copied` by default) |
| [x] | `ButtonGroup` | Joined action groups with collapsed interior borders |
| [x] | `Toggle` | Pressed state with icon, label, outline and four sizes |
| [x] | `ToggleGroup` | Single/multiple pressed group with inherited variant and size; segmented single mode, dot/description items, selected-description caption for verbosity switches, disabled reasons and focus-scoped arrow-key roving |
| [x] | `Alert` | Info/success/warning/danger with `AlertTitle`, `AlertDescription` and `AlertAction` |
| [x] | `AspectRatio` | Fixed-ratio media surface |
| [x] | `Avatar` | Initials and tones |
| [x] | `AvatarGroup` | Overlap and overflow count |
| [x] | `Badge` | Compact status labels; terminal `dot` uses the `■` glyph |
| [x] | `Breadcrumb` | ASCII path; P1 long-path middle truncation, full-path tooltip, copy with `[OK]` receipt and unreachable marks |
| [x] | `Card` | Terminal-header surface |
| [x] | `Empty` | Composable empty view with media, title, description and actions |
| [x] | `Item` | Structured row/card family: media, two-line content, badge actions, selected/disabled, pressable and compact density |
| [x] | `Kbd` | Key cap |
| [x] | `Label` | Standalone form label |
| [x] | `Pagination` | Page navigation |
| [x] | `Progress` | Solid bar; P1 label slot with screen-reader count, completion guidance and interruption copy; P2 budget `used`/`limit` states for normal, warning (>=80%), exceeded, unlimited, unknown and disabled |
| [x] | `AsciiMeter` | Text meter |
| [x] | `Separator` | Divider |
| [x] | `Skeleton` | Loading block |
| [x] | `Spinner` | Activity indicator with visible `label` or spoken-only `accessibilityLabel` |
| [x] | `RefreshIndicator` | Pull-to-refresh ASCII chip |
| [x] | `Table` | Table family |
| [x] | `Stat` / `StatGroup` | Label over a value, with unit and note, on a wrapping row |
| [x] | `StatusLine` | Dense status row |

### Forms

| Status | Component | Notes |
|---|---|---|
| [x] | `Checkbox` | ASCII `[x]` |
| [x] | `Field` | Label/help/error composition |
| [x] | `Input` | Native text field |
| [x] | `InputGroup` | Addons and grouped field controls |
| [x] | `InputOtp` | Fixed-cell one-time code |
| [x] | `NativeSelect` | Native platform select |
| [x] | `RadioGroup` / `Radio` | ASCII selection |
| [x] | `Slider` | Native-adjustable range; optional `marks`/`stepLabels`, current-value bubble (`valueLabel`/`showValue`), tick marks and labels |
| [x] | `Switch` | Pixel switch |
| [x] | `Textarea` | Native multiline field surface: submit behavior, onSubmit, autocorrect, selection/paste/key events, tab-safe rendering and focus ref |
| [x] | `Composer` | Prompt composition: ASCII prompt, native multiline input, Send/Stop, hint/error, `cancelling`, `fieldTestID`, focus ref and P0 `header`/`queue`/`toolbar` slots, `mode`, ghost suggestion and history; P1 shell/waiting visuals, ghost generation/dismiss and disabled reason |
| [x] | `SecretField` | Masked secret input with explicit Show/Hide, validation states, env-var source, safe labels and no secret content in logs or accessibility labels |
| [x] | `NumberInput` | ASCII step controls and clamped numeric values |
| [x] | `DatePicker` | Date/range picker with optional time |
| [x] | `TimeField` | Segment-based time editing |
| [x] | `ColorPicker` | Explicit text label and color value |
| [x] | `SettingsList` | Grouped settings rows with `SettingsGroup`/`SettingsRow`, controls, keywords search, disabled reasons and saving/error states |
| [x] | `ThemeSwatches` | Mini-workbench theme previews with current marker, hover preview, Auto option and disabled reasons |

### Navigation and layout

| Status | Component | Notes |
|---|---|---|
| [x] | `Accordion` | Disclosure family |
| [x] | `Calendar` | Month/date selection |
| [x] | `Carousel` | Previous/next content flow |
| [x] | `Collapsible` | Single disclosure region |
| [x] | `Tabs` | Tab family; P1 closable tabs, `+N` overflow menu, unread/running states, drag and Alt+Arrow reorder, Delete close; P2 `addable` control with a 12-tab cap and disabled reason |
| [x] | `Stepper` | Process state |
| [x] | `Toolbar` | Dense action group |
| [x] | `Resizable` | Split panes with drag, keyboard steps, Home/End limits, double-click reset, remembered sizes, collapsible panels and narrow-stack layout |
| [x] | `ScrollArea` | Custom scroll region |
| [x] | `Sidebar` | Sidebar navigation family |
| [x] | `NavigationMenu` | Navigation menu family |
| [x] | `NavStack` | Native route stack |
| [x] | `NavPage` | Native route page |
| [x] | `TitleBar` | Workspace/window title chrome |
| [x] | `Scrollbar` | Square overlay scrollbar |
| [x] | `SplitView` | Native multi-column navigation |
| [x] | `CollapsingHeader` | Header that shrinks into a bar as the page scrolls |

### Overlays and feedback

| Status | Component | Notes |
|---|---|---|
| [x] | `Dialog` | Modal surface with `DialogTrigger`, capped `DialogContent`, `DialogHeader`, `DialogTitle`, `DialogDescription`, scrollable `DialogBody`, `DialogFooter` and `DialogClose` |
| [x] | `AlertDialog` | Confirmation surface and its `AlertDialogTrigger` |
| [x] | `Sheet` | Edge sheet and its `SheetTrigger` |
| [x] | `Drawer` | Bottom/edge drawer and its `DrawerTrigger` |
| [x] | `Popover` | Anchored popup: `Popover`, `PopoverTrigger`, `PopoverContent` and its header, title, description and footer |
| [x] | `Tooltip` | Short hint |
| [x] | `HoverCard` | Rich hover content |
| [x] | `Toast` | Controlled toasts and a global timed toaster; P1 three-toast stack cap, same-id replacement and hover/focus timer pause |
| [x] | `ImageViewer` | Full-screen image over the page ground |

### Menus and selection

| Status | Component | Notes |
|---|---|---|
| [x] | `DropdownMenu` | Anchored action menu |
| [x] | `ContextMenu` | Press/hold menu |
| [x] | `Menubar` | Composable desktop menu bar |
| [x] | `ApplicationMenuBar` | Native platform application menu bar |
| [x] | `Select` | Option list field: `Select`, `SelectTrigger`, `SelectValue`, `SelectContent`, `SelectItem`, `SelectGroup`, `SelectLabel` |
| [x] | `Combobox` | Searchable multi-select: `Combobox`, `ComboboxTrigger`, `ComboboxChips`, `ComboboxChip`, `ComboboxContent`, `ComboboxItem`, `ComboboxGroup`, `ComboboxLabel`, `ComboboxEmpty`, `ComboboxOption`, `ComboboxGroupLabel` |
| [x] | `Command` | Command palette with `CommandRow`, `CommandHeading`, `CommandEmpty`, `CommandShortcut` and `CommandSeparator`; P0 trigger prefixes, source badges, descriptions, recent group, detail and footer hints |
| [x] | `ListPicker` | Searchable keyboard-driven listbox with groups, favorites, disabled reasons, loading skeleton, no-results clear and empty states |
| [x] | `EmojiPicker` | Searchable grouped emoji panel with recents and skin tones |
| [x] | `MenuButton` | Native system-menu trigger |
| [x] | `Submenu` | Nested menu behavior |

`NavigationMenu` opens on hover or focus, keeps one shared animated viewport,
supports controlled open state and handles Escape, outside presses and keyboard
movement. `Menubar` is toolbar-backed for arrow-key roving and hover-to-switch.
`ApplicationMenuBar` exposes the platform application menu with ASCII defaults.

The menu family also exports the exact checkable rows
`ContextMenuCheckboxItem`, `ContextMenuRadioItem`,
`MenubarCheckboxItem` and `MenubarRadioItem`. `TableCaption` completes the
static table part set. `ColorPicker` also exports the composable
`ColorArea`, `ColorSlider`, `ColorField`, `ColorSwatch` and
`ColorEyeDropper` parts. These parts share their parents' routes rather than
counting as separate top-level catalog entries.

### Data and advanced layout

| Status | Component | Notes |
|---|---|---|
| [x] | `Chart` | Plot-backed charts with axes, grid, tooltip and legend |
| [x] | `DataTable` | Complete native table, selection and ref surface |
| [x] | `Tree` | Expandable hierarchy; P0 file-review mode with M/A/D status, ± counts, reviewed marks, filters, query pruning, lazy folders, error/loading rows and context-menu hooks |
| [x] | `ChartLegend` | Configured chart legend |
| [x] | `ChartTooltip` | Complete chart tooltip content |
| [x] | `Plot` | Native chart engine, 21 gallery scenarios and reusable chart recipes |
| [x] | `Trace` | Step lines with status and collapsible detail; P1 collapsible groups with summary, count, duration and forced open on failure |

### Documents and workspace

| Status | Component | Notes |
|---|---|---|
| [x] | `DiffView` | Native split or unified diff with `maxHeight`, `onParseError` fallback, and P0 scope toolbar, per-file reviewed bar, hunk accept/reject, summary strip and path-correct hunk events |
| [x] | `CodeBlock` | Titled code block with copy, line numbers, diff line states, `language` syntax highlighting (desktop + TUI) and `wrap`/horizontal scroll |
| [x] | `CodeText` | Selectable code/output text preserving leading whitespace; tab stops expand to ordinary spaces |
| [x] | `Editor` | Native code editor with highlighting and diagnostics |
| [x] | `RichEditor` | Schema-driven rich text with plugins and tables |
| [x] | `TextView` | Markdown and HTML document view; flat borderless/transparent root by default (add `border border-border bg-card p-3` to frame it) |
| [x] | `DockArea` | Dockable tabs, splits and workspace regions |
| [x] | `Terminal` | Native VT terminal emulator and input surface |

The document and workspace components wrap `nsh/base` while preserving its
props and events. `Terminal` additionally runs the upstream view in the
wrapper's scope and exposes the complete `TerminalApi` ref: `write`, `reset`,
`text`, `focus` and `clearInput`. `application_menu_bar` forwards the platform
menu-bar class surface without reimplementing native menu behavior.

`DataTable` likewise preserves the complete upstream prop, event and
`DataTableApi` ref surface. Its ASCII defaults are merged before app-provided
part classes, so application styling still wins.

The Plot page now covers the complete official-gallery scenario set and adds
reusable `WaterfallChart`, `FunnelChart`, `CandlestickChart`, `HeatmapChart` and
`RadarChart` recipes over the same native engine. The scenario contract is in
[PLOT_SCENARIOS.md](PLOT_SCENARIOS.md).

### Chat

| Status | Component | Notes |
|---|---|---|
| [x] | `Attachment` | File attachment card |
| [x] | `Bubble` | Chat bubble family |
| [x] | `Marker` | Timeline/status marker |
| [x] | `Message` | Message family |
| [x] | `MessageScroller` | Scrollable transcript with controlled follow, pause threshold, initial end, custom jump control and ref `scrollToEnd`; P1 unread jump count, latest highlight and End key |
| [x] | `ToolCall` | Tool-call card: header status/duration/exit, command, bounded file changes and lazy bounded output viewer |
| [x] | `Direction` | Incoming/outgoing direction |
| [x] | `RefChip` | Removable `@` reference with path, range, preview loading/failure, plain-text write-back and Backspace removal |
| [x] | `AttachmentStrip` | Staged attachments with size budget, optimization toggle, rejection reasons, adding/empty states and removal |
| [x] | `QueueList` | Queued follow-ups with take-back, delete, drag/Alt+↑↓ reorder, collapse and editing state; P1 numbered inserted corrections, withdraw event and reduced-motion fade |
| [x] | `Checklist` | Data-decoupled tasks with ASCII `[x]`/`[~]`/`[ ]`/`[!]` marks, progress meter, notes, folding and blocked rows |
| [x] | `DecisionCard` | Approval card with risk tone, preview, default-safe options, number/Enter/Esc keys, note, submitting/decided/expired states |
| [x] | `QuestionForm` | Keyboard single/multiple/yes-no/text questions with progress, read-back, skip/cancel, validation and one answer array |
| [x] | `ElapsedTimer` | Injectable-clock duration readout with running, paused, timeout, compact and Braille/shade frames; countdown via `endsAtMs`/`remainingMs` with spoken remaining text |
| [x] | `ShimmerLabel` | Stepped activity label with slowed/reduced motion and success, failed and cancelled states |
| [x] | `NoticeBanner` | Inline info/success/warning/danger notice with symbol + color, actions, collapsible details and dismissal |
| [x] | `ErrorState` | Error line with code/tone, redacted details, guarded retry, cooldown, copy receipt, switch/edit actions and recovered state |
| [x] | `ReconnectBar` | Connection status with disconnected/reconnecting/recovered/abandoned states, attempt counts, retry/cancel and collapse |
| [x] | `ReviewFileList` | Changed-file list with M/A/D status, ± counts, reviewed marks, all/modified filter, recent sort and context-menu hooks |
| [x] | `HintNote` | Non-blocking hint with numbered choices, inline details, read collapse and dismissal |
| [x] | `PasteChip` | Pasted-text chip that expands to numbered raw lines and restores the exact text on send |
| [x] | `ImageAttachmentCard` | Square image attachment with dimensions, optimization sizes, status placeholders, preview and removal |
| [x] | `DraftChip` | Saved-draft chip with time, restore confirmation and dismiss, hidden when empty |
| [x] | `StepGroup` | Collapsible tool-step group with summary, count, duration, forced-open failures and show-all |
| [x] | `KeyValueList` | Left-label right-value rows with groups, units, unknown values, dense mode and machine-voice footer |
| [x] | `CommentThread` | Anchored inline comment thread with pending/resolved states, drift, reopen, quote and read-only modes |
| [x] | `ChangeSummary` | Changed-file count strip with added/removed readings, undo, actions and hidden zero state |
| [x] | `FilterBar` | Session filter bar with scopes, status, search, active count, clear and empty results |
| [x] | `ViewToolbar` | Transcript toolbar with search count, filter menu, show-all toggle, export and action slot |
| [x] | `FindBar` | Inline find bar with match count, previous/next, case and regex toggles, errors and close |
| [x] | `AnchorRail` | Right-edge transcript rail with turn ticks, status glyphs, hover labels and keyboard jumps |
| [x] | `PermissionCard` | Notification permission card with real triggers, request/test/disable/settings actions and unsupported reasons |
| [x] | `CommandMeta` | Command row with cwd, duration, background and kill confirmation, output entry and exit codes |
| [x] | `HistorySearchPopover` | Reverse history search over host `entries[]` with match highlighting, arrow selection, `1/N` count, Enter fill, Esc restore and per-project isolation |
| [x] | `VoiceButton` | Square voice control with idle, recording (timer + waveform), transcribing, complete, error, unavailable and busy states plus toggle/hold activation |
| [x] | `ChecksList` | No-frame check list with `[OK]`/`[ERR]`/`[~]`/`—` marks, durations, auto-expanded failure tail, full-log scroll, rerun and open-log events |
| [x] | `LayoutSwitcher` | Edit/Split/Full segmented layout bar with bottom-panel and terminal toggles, Kbd shortcut labels, full-screen TUI reason and narrow wrapping |
| [x] | `ShortcutRecorder` | Keybinding row capturing combos with modifier normalization, platform keycaps, named conflicts, reset default, Esc cancel and disabled reasons |
| [x] | `DensitySwitch` | Compact/Cozy/Spacious segmented density plus bounded font-size stepper with min/max reasons, reset, TUI cell note and disabled state |
| [x] | `BrowserBar` | Preview address bar with URL validation, navigation, refresh, desktop/mobile width switch, external open, annotation toggle and unavailable reasons |
| [x] | `AnnotatedScreenshot` | Screenshot annotation block with numbered markers, editable rows, placement mode, readonly/error/empty states and insert-into-input callback |

### Themes

`nsh-glyph` reads the app's design tokens as `nsh/base` does, so the built-in
themes are theme files read through `Theme` and switched at run time.

| Status | Theme | Notes |
|---|---|---|
| [x] | `Theme` module | `themes()`, `currentThemeId()`, `selectTheme(id)` over `set_tokens` |
| [x] | ASCII Terminal | Paper and near-black surfaces with an acid green accent |
| [x] | Amber Phosphor | A warm amber terminal palette |
| [x] | Monochrome | Pure black and white with no chromatic accent |

### Core NSH primitives

`Text`, `Image`, `Scroll`, `List`, `Canvas`, `Shader`, `WebView` and `Video`
are `nsh` core elements, not `nsh/base` components. They remain available
from `nsh` and are intentionally not wrapped by this visual component layer.
`nsh-glyph` compositions use them directly where a surface needs media,
scrolling or a canvas.

### Signature compositions

| Status | Component | Notes |
|---|---|---|
| [x] | `TerminalWindow` | Window chrome, prompt and actions |
| [x] | `BootSequence` | Sequential boot log |
| [x] | `LogViewer` | Dense log stream |
| [x] | `ProcessTable` | Process/status table composition |
| [x] | `StatusDashboard` | Metric/status dashboard composition |

## Implementation waves

1. **Wave 2 — baseline completion**: foundation primitives, AspectRatio, Item,
   Label, Pagination, ButtonGroup, ToggleGroup, InputGroup, InputOtp,
   NativeSelect, Slider, Collapsible.
2. **Wave 3 — overlays**: Dialog, AlertDialog, Sheet, Drawer, Popover,
   Tooltip, HoverCard, Toast.
3. **Wave 4 — menus**: DropdownMenu, ContextMenu, Menubar, ApplicationMenuBar,
   Select, Combobox, Command, NavigationMenu.
4. **Wave 5 — advanced layout/data**: Calendar, Carousel, Chart, DataTable,
   Tree, Resizable, ScrollArea, Sidebar.
5. **Wave 6 — chat and recipes**: Attachment, Bubble, Marker, Message,
   MessageScroller, Direction, TerminalWindow, BootSequence, LogViewer,
   ProcessTable, StatusDashboard.
6. **Final audit**: gallery coverage, docs, declarations, tests,
   formatting, clippy, web package and visual verification.
7. **Wave 7 — P0 agent wave**: 14 new agent exports (`RefChip`,
   `AttachmentStrip`, `QueueList`, `Checklist`, `DecisionCard`,
   `QuestionForm`, `ElapsedTimer`, `ShimmerLabel`, `NoticeBanner`,
   `ErrorState`, `ReconnectBar`, `SecretField`, `ListPicker`,
   `ReviewFileList`) and 12 enhancements to `Resizable`, `DiffView`,
   `Composer`, `Command`, `ToolCall`, `Tree` and `ToggleGroup`.
8. **Wave 8 — P1 agent wave**: 16 new agent exports (`HintNote`, `PasteChip`,
   `ImageAttachmentCard`, `DraftChip`, `StepGroup`, `KeyValueList`,
   `CommentThread`, `ChangeSummary`, `FilterBar`, `ViewToolbar`, `FindBar`,
   `AnchorRail`, `SettingsList`, `ThemeSwatches`, `PermissionCard`,
   `CommandMeta`) and 10 in-place enhancements to `Trace`, `MessageScroller`,
   `Toast`, `Composer`, `QueueList`, `Progress`, `Tabs` and `Breadcrumb`.
9. **Wave 9 — P2 agent wave**: 8 new agent exports (`HistorySearchPopover`,
   `VoiceButton`, `ChecksList`, `LayoutSwitcher`, `ShortcutRecorder`,
   `DensitySwitch`, `BrowserBar`, `AnnotatedScreenshot`) and 3 in-place
   enhancements to `Progress` (budget states), `ToggleGroup` (verbosity
   description) and `Tabs` (add control with 12-tab cap).

Overlays, menus and advanced controls delegate focus, dismissal, keyboard
handling and accessibility to `nsh/base` whenever a counterpart exists.
The planned catalog has no remaining PARTIAL entries: wrappers preserve their
upstream props, events and required ref methods, while app classes and styles
are applied after the ASCII defaults.

The catalog has **165 entries**: 132 top-level pages (142 selectable variants)
and 23 composition-only parts, each with usage and generated API metadata.

