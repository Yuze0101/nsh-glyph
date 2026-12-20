# Roadmap

## Phase 0: foundation proof (complete)

- Initialize the Rust `nshm` crate and standalone gallery app.
- Establish the visual contract and component API conventions.
- Prove one control (`Button`) and one surface (`AsciiFrame`).
- Verify that every class used by the library parses under NSH's default theme.

## Phase 1: foundation and primitives (complete)

- Define design tokens for pixel size, spacing, border widths, focus rings,
  control heights, motion durations and the ASCII palette.
- Add light and dark themes with a grayscale accessibility pass.
- Build `AsciiRule`, `PixelGrid`, `DitherSurface`, `Cursor`, `PixelIcon` and
  `StatusLine`.
- Decide the font strategy: system monospace only, or a bundled licensed pixel
  or terminal font.
- Add screenshot fixtures for light and dark review.

## Phase 2: core controls (complete)

- Button: variants, sizes, icons, loading and expanded.
- Badge, Kbd, Checkbox, Radio, Switch, Toggle.
- Input, Textarea, Select, Slider and field composition.
- Tabs, Progress, Separator and Skeleton.

Each component ships with a spec, accessibility behavior, class-parser tests,
light/dark gallery states and an interaction test.

## Phase 3: surfaces and overlays (complete)

- Card, Table, Empty, Alert and Toast.
- Dialog, Sheet, Popover, Tooltip, Dropdown and Command palette.
- A shared focus, popup and motion foundation that delegates behavior to
  `nsh/base` where possible.

## Phase 4: signature compositions (complete)

- Terminal window with a title/status line.
- Boot sequence and typewriter reveal.
- ASCII data table, log viewer and progress system.
- Optional 8-bit or paper presets if the base language proves stable.

## Phase 5: parity with shadcn-nsh (in progress)

- Split every compound control into flat parts (`Select`, `Combobox`,
  `Command`, `Popover`, the modal family and their triggers), so the API
  matches the reference library.
- Add the useful extended components: `Stat`, `RefreshIndicator`,
  `ImageViewer`, `CodeBlock`, `Trace`, `CollapsingHeader`, and the
  `Combobox`, `Command` and `Popup` parts.
- Add a runtime theme module with built-in palettes, alongside the app's
  `theme.json`, and switch between them with `selectTheme`.
- Register every component as its own statement of the `#[native_module]` set,
  so a web build links only the components the app imports.
- Give every new component a catalog row, usage snippet, generated API and
  gallery demo.

Remaining gap: the reference's system-control wrappers (`SystemSwitch`,
`SystemSegmentedControl`, `SystemDateTimePicker`), which stand in for the
system's controls on iOS and Android and need `nsh-system-controls`.

## Phase 5.5: ASCII + Unicode + Matrix Dot craft pass (in progress)

- Upgrade `DotMatrix` into the library's core dot-matrix renderer:
  high-density 2×4 Braille encoding (`U+2800–U+28FF`), lit/unlit LED /
  flip-dot grid mode, and Unicode shade dithering (` ░▒▓█`), alongside ASCII
  ramps.
- Add `DotDigits` for 5×7 dot-matrix numerals and focal telemetry readouts.
- Add `PixelMotion` as the shared 5×5 LED frame primitive—orbit, scan, wave,
  flip, dither and blink—and adopt it across busy indicators, including
  `Spinner`’s LED variant.
- Replace soft pulse placeholders with stepped Unicode/Braille frame motion
  in `Spinner` (`⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏`, wave, blocks, ASCII) and hard-cut `Cursor`
  (`█`, `▄`, `⣿`, `_`, `|`).
- Replace the legacy `GlyphIcon` set with `PixelIcon`, and upgrade `AsciiMeter`,
  `DitherSurface`, `AsciiRule`, `AsciiFrame` and `Checkbox` with Unicode
  geometric symbols, eighth-block meters, adaptive shade textures and
  corner-bracket (`⌜ ⌝ ⌞ ⌟`) / box-drawing frames, keeping ASCII presets
  available where needed.
- Refine `Stat` hierarchy and theme contrast across Graph Paper, Amber
  Phosphor and Flip-Dot Monochrome.

## Phase 5.6: terminal (TUI) dialect (complete)

- Add the shared terminal dialect helper (`src/ui/foundation/terminal.rs`)
  with `is_terminal()`, Cell metrics and 5×5 Braille encoding.
- Adapt LED/point primitives to Cells: `DotMatrix` LED → Braille rows,
  `DotDigits` LED → Braille text, `PixelMotion` → 3×2 Braille, `Spinner` →
  single-cell Braille/ASCII frames, `RefreshIndicator` → Braille glyph.
- Adapt layout-sensitive pieces: `Skeleton` Cell-height fill, `Progress` base
  terminal bar, `Radio` base terminal mark, `Tabs` base selected band,
  `Slider` perpendicular root so the base track fills, `Separator` and
  `StatusLine` glyph forms.
- Let `nsh/base` terminal forms own checkable menu rows and selects
  (`✓` / `●`) instead of drawing custom pixel wells.
- Make the gallery terminal-aware: single-column live TUI component catalog,
  per-component TUI previews, `examples/gallery/tools/preview-tui.sh`, and
  terminal-only tests covering the catalog, every component page and adapted
  primitives (`nsh test examples/gallery --target tui --filter "terminal"`).
- Document the dialect contract and mappings in [TUI.md](TUI.md).

## Phase 5.7: P0 library wave (complete)

The first P0 wave is split in two: Wave L0 fixes the rules and baseline,
then the library pieces land against that baseline.

- **Wave L0 (done)**: `Dialect` capability interface in
  `src/ui/foundation/dialect.rs` with a source guard; L0 snapshot app and
  tool for Button, Input, Checkbox, Select, Dialog, Tabs, Table and Toast at
  120×40 and 80×24 in the terminal and 1200×800 in the GUI, in ascii light,
  ascii dark and monochrome; `tui.cells.json` role maps; manifest. The naming
  and applicability matrix are confirmed with the reviewer. The v1.1
  baseline later keeps these snapshots as optional local checks rather than a
  CI gate.
- **Wave P0 new components (done)**: `RefChip`, `AttachmentStrip`,
  `QueueList`, `Checklist`, `QuestionForm`, `DecisionCard`, `ElapsedTimer`,
  `ShimmerLabel`, `NoticeBanner`, `ErrorState`, `ReconnectBar`,
  `SecretField`, `ListPicker`, `ReviewFileList`.
- **Wave P0 enhancements (done)**: Resizable (step, reset, collapse,
  remember), DiffView (scope toolbar, per-file reviewed, hunk accept/reject,
  summary strip), Composer (toolbar/header/mode/ghost/queue/history slots),
  Command (prefix trigger, source badges, descriptions, footer, recents),
  ToolCall (live duration, background, collapsed preview, truncation,
  re-run), Tree (file mode), ToggleGroup (single segmented mode).
- **v0.4 settings alignment (done)**: `Kbd` uses a thin flat 1px cap,
  `ToggleGroup` segmented items fill with ink and expose disabled reasons, and
  `Input` / `ListPicker` follow the same hairline, square-cornered and
  disabled-reason rules. No settings-specific exports were added to P0.
- **Switch Bloom restoration (done)**: `Switch` returns to the Motion page's
  3×7 dot-matrix track with a 3×3 thumb stepping on 1→2→4 and off 2→1→0,
  replacing the 32×18 track and square thumb that drifted in during the v0.4
  alignment; the design baseline and L1 `switch` goldens follow.
- **L1 P0 snapshots (done)**: `examples/snapshots/l1/` captures 24 components
  (14 new exports, 7 enhanced components and the v0.4-aligned `Kbd`, `Switch`
  and `Input`) across 52 named states in ascii light, ascii dark and
  monochrome, in both the 120×40 / 80×24 TUI dialects and 1200×800 GUI. The
  wave has its own `matrix.json` and `manifest.json`; `snapshot.py check`
  verifies both L0 and L1.

## Phase 5.8: P1 library wave (complete)

The P1 library wave delivers 16 new agent-surface exports and 10 in-place
enhancements. Component pages live at `/c/<component-name>` with ascii
light/dark, monochrome and light/dark switching state matrices. CI stays
small: Rust formatting, clippy, tests and packaging plus `nsh check` for the
gallery and blocks examples, with no new L0/L1 snapshot gates.

- **Wave P1 new components (done)**: `HintNote`, `PasteChip`,
  `ImageAttachmentCard`, `DraftChip`, `StepGroup`, `KeyValueList`,
  `CommentThread`, `ChangeSummary`, `FilterBar`, `ViewToolbar`, `FindBar`,
  `AnchorRail`, `SettingsList` (with `SettingsGroup` and `SettingsRow`
  subcomponents), `ThemeSwatches`, `PermissionCard` and `CommandMeta`.
- **Wave P1 enhancements (done)**: `Trace` collapsible groups with
  summary/count/duration and forced-open errors, `MessageScroller` unread
  jump state and latest highlight, `Toast` stack cap and timer pause,
  `Composer` shell/waiting states and ghost lifecycle, `QueueList` numbered
  inserted corrections and withdraw, `Progress` label/completion slots,
  `Tabs` close/overflow/unread/running/drag and Alt+Arrow reorder, and
  `Breadcrumb` long-path truncation, copy receipt and unreachable marks.

### Remaining project candidate (dot-code)

- `SettingsWindow`: 8-page left navigation, grouped rows, filterable shortcut
  list, narrow horizontal navigation and `Ctrl+,` / command-palette entry.
  The `SettingsList`, `SettingsGroup`, `SettingsRow` and `ThemeSwatches`
  primitives it assembles are delivered in nsh-glyph.

## Phase 5.9: P2 library wave (complete)

The P2 library wave delivers 8 new agent-surface exports and 3 in-place
enhancements. Component pages live at `/c/<component-name>` with state matrices
and header theme switching (ASCII / Mono / Amber, light / dark). CI remains
Rust formatting, clippy, tests and packaging plus `nsh check` for the gallery
and blocks examples; no new L0/L1 snapshot gates are added.

- **Wave P2 new components (done)**: `HistorySearchPopover`, `VoiceButton`,
  `ChecksList`, `LayoutSwitcher`, `ShortcutRecorder`, `DensitySwitch`,
  `BrowserBar` and `AnnotatedScreenshot`.
- **Wave P2 enhancements (done)**: `Progress` budget `used`/`limit` states
  (normal, warning >=80%, exceeded, unlimited, unknown, disabled), `ToggleGroup`
  selected-description caption for the three-step `VerbositySwitch` usage, and
  `Tabs` `addable` control with a 12-tab cap for file/preview tab strips.
- **Gallery acceptance routes**: `/c/history-search-popover`, `/c/voice-button`,
  `/c/checks-list`, `/c/layout-switcher`, `/c/shortcut-recorder`,
  `/c/density-switch`, `/c/browser-bar`, `/c/annotated-screenshot`,
  `/c/progress`, `/c/toggle-group` and `/c/tabs`.

## Phase 6: distribution and docs (planned)

- Publish the Rust crate and verify `nsh add` installation.
- Publish a web gallery on GitHub Pages.
- Add an agent skill with component selection and composition guidance.
- Choose and add the project license.

## Decisions to make together

1. Primary audience: developer tools, AI products, games, or a general-purpose
   design system?
2. Visual direction: brutalist terminal, 8-bit game, or printed ASCII zine?
3. ASCII strictness: printable 7-bit only, or Unicode block/box drawing as a
   first-class second preset?
4. Font: system monospace for portability, or a bundled pixel font for a more
   distinctive identity?
5. Default palette: monochrome plus one accent, or multiple semantic colors?
6. First component milestone: forms, overlays, or the signature terminal
   compositions?
7. Platform order: macOS/web first, or equal review across desktop, mobile and
   terminal backends? (Terminal is now part of the equal-review contract: the
   gallery and its tests run on `--target tui`.)
8. Package identity and license: crate name, app id, repository owner and
   licensing model.

