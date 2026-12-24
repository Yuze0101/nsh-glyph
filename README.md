# nsh-glyph

A glyph-drawn and dot-pixel component library for [NSH (Native Shell)](https://nsh.dev),
with ASCII art as part of the visual and interaction language.

The Rust nshm and TSX web showcase cover **165 catalog entries**: 132 pages
(142 selectable variants) and 23 composition-only parts.

## Direction

The working visual thesis is **ASCII + Unicode + Matrix Dot precision UI**:

- monospace type, uppercase control chrome, hard edges and square corners;
- 2-point pixel rhythm inside a 4-point layout grid;
- two strong surface colors plus at most one accent;
- Unicode box drawing, corner brackets (`⌜ ⌝ ⌞ ⌟`), shade blocks (`░▒▓█`) and
  geometric symbols (`▸ ◆ ● ✓ ✕`) for structure and texture;
- Matrix-dot surfaces — Braille 2×4 dot grids (`⠁⠃⠇⠏⠟⠿⡿⣿`), LED/flip-dot
  arrays and 5×7 dot-matrix numerals (`DotDigits`) — for focal readouts and
  stepped frame motion;
- ASCII prompts and status chrome (`> RUN_`, `[OK]`, `:: TITLE`), never as the
  only carrier of meaning;
- stepped, deliberate motion on fixed clocks: immediate state keys, a
  ~90 ms frame clock for Braille/LED spinners, flip-dot waves, type-on and
  scanline reveals, a 540 ms hard blink and a slow standby heartbeat, all
  frozen on a resting frame under reduced-motion settings.

The library design contract is in [DESIGN.md](DESIGN.md). The dot-code UI
design rules, including the token, workbench, state-machine, keyboard, component
and acceptance rules, is in [docs/DESIGN.md](docs/DESIGN.md).
The component inventory is in [docs/COMPONENTS.md](docs/COMPONENTS.md), the
terminal (Cell) dialect is documented in [docs/TUI.md](docs/TUI.md), capability
queries for both dialects live in [docs/DIALECT.md](docs/DIALECT.md), and the
local visual-snapshot contract is in [docs/SNAPSHOTS.md](docs/SNAPSHOTS.md).

One Rust component tree renders on every NSH target, including the terminal:
`nsh run --target tui` draws the same components in their Cell dialect
(Braille, block and box-drawing glyphs, one-Cell rows, `nsh/base` terminal
marks) while desktop and web keep the pixel-grid presentation.

## Architecture

`nsh-glyph` follows the `nshm` model used by other NSH component libraries:

```text
src/                  Rust component crate, the single implementation
  ui/                 components and their public props/events
    foundation/       pixel/ASCII primitives and the shared style vocabulary
                      (`style.rs` holds the sx! roles components compose)
assets/               fonts shipped by the crate's assets!()
brand/                repository brand artwork
examples/gallery/     TSX documentation showcase for visual and interaction review
examples/blocks/      full-page block compositions built from nsh-glyph
docs/                 design, component inventory and dialect documentation
```

The Rust crate is the source of truth. Rust apps call constructors such as
`button("Run")`; TSX apps import components registered by
`#[native_module("nsh-glyph")]`. This avoids maintaining separate React and
Rust component implementations.

## Fonts

`assets/Doto.ttf` is Doto 1.0, the upstream hinted static Black cut
(SIL Open Font License, [docs/licenses/Doto-OFL.txt](docs/licenses/Doto-OFL.txt)).
The bundled TrueType hints keep Doto's dot-matrix glyphs, including the
small uppercase `T` crossbar, legible through Linux's FreeType and Pango
rasterizer. `font-display` names `Doto` (with a `Doto Black` family fallback) first and
falls back to the system monospace stack; the static cut renders at Black
weight, so weight utilities do not select lighter Doto instances and
display headings omit `font-bold`. Use `font-display` for display headings at
15px or larger and keep small uppercase labels on `font-mono`.

Pixel icons come from Pixelarticons (MIT,
[docs/licenses/Pixelarticons-MIT.txt](docs/licenses/Pixelarticons-MIT.txt)).

## Current components

The gallery catalog groups 165 entries into 13 runtime families:

- **Actions** (1): `Button` with its treatments, sizes, icons, truncating
  labels and copy receipt.
- **Basics** (22): `FileIcon`, `Alert` with `AlertAction`, `AspectRatio`,
  `Avatar`, `Badge`, `Breadcrumb`, `Card`, `Empty`, `Item`, `Kbd`, `Label`,
  `Pagination`, `Progress` with the `AsciiMeter` variant, `Separator`,
  `Skeleton`, `Spinner`, `RefreshIndicator`, `Stat`, `Table` and `StatusLine`.
- **Drag & Drop** (2): `DragDrop` and `SortableList`.
- **Forms** (21): `ButtonGroup`, `Toggle` with `ToggleGroup`, `Checkbox`,
  `Field`, `Input`, `InputGroup`, `InputOtp`, `NativeSelect`, `RadioGroup`,
  `Slider`, `Switch`, `Textarea`, `Composer`, `NumberInput`, `DatePicker`,
  `TimeField`, `ColorPicker`, `SecretField`, `SettingsList` and
  `ThemeSwatches`.
- **Overlays** (10): `Dialog` with `DialogBody`, `AlertDialog`, `Sheet`,
  `Drawer`, `Popover` with the `Tooltip` and `HoverCard` variants,
  `ImageViewer` and `Toast`.
- **Menus** (27): `NavigationMenu`, `DropdownMenu` with `MenuButton` and
  `Submenu`, `ContextMenu`, `Menubar` with `ApplicationMenuBar`, `Select`,
  `Combobox` with `EmojiPicker` and its ten composition parts, `Command` with
  its five composition parts, and `ListPicker`.
- **Layout** (16): `Accordion` with `Collapsible`, `Calendar`, `Carousel`,
  `NavStack`, `NavPage`, `Tabs`, `Stepper`, `Toolbar`, `TitleBar`, `Resizable`,
  `ScrollArea`, `Sidebar`, `Scrollbar`, `SplitView` and `CollapsingHeader`.
- **Chat** (46): `Attachment`, `Bubble`, `Marker`, `Message` with the
  `MessageScroller` and `Direction` variants, `ToolCall` with its five parts,
  and the agent surfaces `RefChip`, `AttachmentStrip`, `QueueList`,
  `Checklist`, `DecisionCard`, `QuestionForm`, `ElapsedTimer`, `ShimmerLabel`,
  `NoticeBanner`, `ErrorState`, `ReconnectBar`, `ReviewFileList`, `HintNote`,
  `PasteChip`, `ImageAttachmentCard`, `DraftChip`, `StepGroup`, `KeyValueList`,
  `CommentThread`, `ChangeSummary`, `FilterBar`, `ViewToolbar`, `FindBar`,
  `AnchorRail`, `PermissionCard`, `CommandMeta`, `HistorySearchPopover`,
  `VoiceButton`, `ChecksList`, `LayoutSwitcher`, `ShortcutRecorder`,
  `DensitySwitch`, `BrowserBar` and `AnnotatedScreenshot`.
- **Data** (4): `Plot` (21 live chart scenarios), `DataTable`, `Tree` and
  `Trace`.
- **Documents** (6): `DiffView`, `CodeBlock`, `CodeText`, `Editor`,
  `TextView` and `RichEditor`.
- **Workspace** (2): `DockArea` and `Terminal`.
- **ASCII** (7): `AsciiRule`, `PixelGrid`, `DitherSurface`, `DotMatrix`,
  `DotDigits`, `Cursor` and `PixelIcon`.
- **Motion** (1): `PixelMotion`.

The crate also exports and registers Rust components that are not separate
catalog pages: the `Chart` family (`Chart`, `ChartContainer`, `ChartLegend`,
`ChartLegendContent`, `ChartTooltip`, `ChartTooltipContent`, `ChartArea`,
`ChartBar`, `ChartLine` and `Sparkline`), the native `Plot` marks, the chart
recipes `WaterfallChart`, `FunnelChart`, `CandlestickChart`, `HeatmapChart` and
`RadarChart`, the signature recipes `TerminalWindow`, `BootSequence`,
`LogViewer`, `ProcessTable` and `StatusDashboard`, and `AsciiFrame`. The Plot
page's usage snippet shows the chart and recipe components; see
[docs/COMPONENTS.md](docs/COMPONENTS.md) for their APIs.

The runtime theme module ships three built-in palettes (ASCII Terminal, Amber
Phosphor and Monochrome) and switches them with `selectTheme(id)`, with
optional runtime font-family overrides via `selectTheme(id, { fontMono, fontDisplay, fontSans })`,
`setFonts(fonts)` and `resetFonts()`; they are read through the same tokens
`nsh/base` and the Tailwind classes name.

`examples/gallery` is the TSX documentation showcase. Its landing page has
install snippets, interactive examples and a quickstart; the component index
has family filters and every page follows the reference `nsh-shadcn` family
and page order. Each component page has live preview, usage and API tabs with
compact metadata and a full-width preview. Related variants such as
Dialog/AlertDialog/Sheet/Drawer share one route, so related concepts stay
together instead of becoming separate destinations. Exceptional families keep
their own layouts: `Plot` shows the 21 scenarios with group filters, detail
readouts and responsive charts; `Icons` has the searchable 704-icon
Pixelarticons catalog; `Motion` is a stepped dot-field workbench; and `Blocks`
composes full pages from `examples/blocks/src`.

Gallery addresses are `/`, `/components`, `/components/<family>`,
`/c/<id>`, `/c/<id>/usage`, `/c/<id>/api`, `/icons`, `/motion`, `/blocks` and
`/blocks/<id>` (`saas`, `ai-agent`, `login`, `signup`). Navigation is a
`SearchDialog` built on `Command`, opened with `mod+k` (or `ctrl+k` in the
terminal).

The component inventory is in [docs/COMPONENTS.md](docs/COMPONENTS.md).

## Run

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets
nsh check examples/gallery
nsh check examples/blocks
nsh test examples/gallery
nsh test examples/blocks
nsh test examples/gallery --target tui --filter "terminal"
python3 examples/snapshots/tools/snapshot.py check
examples/gallery/tools/preview-tui.sh
examples/gallery/tools/serve-web.sh
```

The library targets NSH 0.11.x. `serve-web.sh` builds and serves the static web
showcase at `http://127.0.0.1:4173/`. `preview-tui.sh` (or
`nsh run examples/gallery --target tui`) opens the gallery in the terminal:
the shell adapts from an 80×24 compact header and `Menu` navigation dialog
through a ~100-column detail layout that keeps the text nav without a sidebar
to 120×40 and wider with a component sidebar and two-column catalogs (text nav
from 720pt, sidebar from 960pt). Components, Icons, Motion and Blocks use
terminal-native layouts with live Cell-dialect specimens; `Ctrl+K` opens the
command palette over focused controls, and component pages expose Preview,
Usage and API tabs plus previous/next navigation. `nsh test examples/gallery
--target tui --filter "terminal"` runs the terminal-only gallery tests
(components index previews, every component page, LED/Skeleton/control
adapters, CodeBlock and FileIcon output, slider step labels, menu marks,
Cell-row wrapping and pixel icon glyphs). The blocks showcase runs on the web
with
`nsh run examples/blocks --target web`.

Continuous integration in [.github/workflows/ci.yml](.github/workflows/ci.yml)
runs on pushes to `main`, pull requests and manual dispatch. The Rust job runs
formatting, clippy, tests and package verification; the NSH job runs `nsh
check` for the gallery and blocks examples; and pushes to `main` package the
web gallery and deploy it to
[GitHub Pages](https://yuze0101.github.io/nsh-glyph/). `nsh test` and the
L0/L1 snapshots are optional local checks, not CI gates. Releases in
[.github/workflows/release.yml](.github/workflows/release.yml) are tag-driven:
push a `v*` tag matching the `Cargo.toml` version, or run the Release workflow
manually with a version tag, to publish the crate to crates.io and create a
GitHub Release with the packaged web gallery archive
(`nsh-glyph-gallery-<tag>.tar.gz`) and `SHA256SUMS` (the crates.io publish
step reads the `CARGO_REGISTRY_TOKEN` environment secret, and the crates.io
account must have a verified email address). Release commits must be on
`main`, where the CI checks have passed.

## References

- [NSH](https://github.com/longbridge/nsh)
- [nsh-shadcn](https://github.com/caoxing9/nsh-shadcn) for the Rust `nshm`
  packaging pattern and shadcn-compatible API discipline.
- [nsh-longbridge](https://github.com/longbridge/nsh-longbridge) for token
  tiers, component specs and contribution conventions.

## License

MIT. See [LICENSE](LICENSE).
