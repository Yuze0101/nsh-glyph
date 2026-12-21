# nsh-glyph

A glyph-drawn and dot-pixel component library for [NSH (Native Shell)](https://nsh.dev),
with ASCII art as part of the visual and interaction language.

Status: **planned catalog complete**. The Rust nshm and TSX web showcase cover
all 164 catalog entries: 131 top-level pages (141 selectable variants) and 23
composition-only parts. The API is still allowed to evolve.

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
design baseline v1.1, including its owner-confirmed token, workbench,
state-machine, keyboard, component and acceptance rules, is in
[docs/DESIGN.md](docs/DESIGN.md). The build plan is in
[docs/ROADMAP.md](docs/ROADMAP.md), and the terminal (Cell) dialect is
documented in [docs/TUI.md](docs/TUI.md). Capability queries for both dialects
live in [docs/DIALECT.md](docs/DIALECT.md), and the local visual-snapshot
contract is in [docs/SNAPSHOTS.md](docs/SNAPSHOTS.md).

One Rust component tree renders on every NSH target, including the terminal:
`nsh run --target tui` draws the same components in their Cell dialect
(Braille, block and box-drawing glyphs, one-Cell rows, `nsh/base` terminal
marks) while desktop and web keep the pixel-grid presentation.

## Architecture

`nsh-glyph` follows the `nshm` model used by other NSH component libraries:

```text
src/                  Rust component crate, the single implementation
  ui/                 components and their public props/events
assets/               fonts shipped by the crate's assets!()
brand/                repository brand artwork
examples/gallery/     TSX documentation showcase for visual and interaction review
examples/blocks/      full-page block compositions built from nsh-glyph
docs/                 design, roadmap, audits and component specifications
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
rasterizer. `font-display` names `Doto` first and falls back to the system
monospace stack; the static cut renders at Black weight, so weight utilities
do not select lighter Doto instances. Use `font-display` for display headings
and keep small uppercase labels on `font-mono`.

## Current components

The showcase follows the reference `nsh-shadcn` families and page order:

- Actions: button, with every variant, size, icon and state.
- Basics: alert, aspect ratio, avatar, badge, breadcrumb, card, empty, item,
  kbd, label, pagination, progress, separator, skeleton, spinner and table,
  with their composable parts.
- Forms: input, textarea, composer, checkbox, radio group, switch, slider,
  toggle, toggle group, button group, native select, input OTP, input group and
  field, plus the masked secret field, settings list, and theme swatches.
- Overlays: dialog, alert dialog, sheet, drawer, popover, hover card, tooltip
  and toast.
- Menus: dropdown menu, context menu, menubar, select, combobox, command,
  list picker and navigation menu, plus the platform application menu and
  emoji picker.
- Layout: tabs, accordion, collapsible, scroll area, resizable, sidebar,
  carousel, calendar and chart.
- Chat: message, message scroller, tool call, bubble, attachment, marker and
  direction, plus the P0 agent surface: ref chip, attachment strip, queue list,
  checklist, decision card, question form, elapsed timer, shimmer label, notice
  banner, error state, reconnect bar and review file list; the P1 agent surface
  adds hint note, paste chip, image attachment card, draft chip, step group,
  key-value list, comment thread, change summary, filter bar, view toolbar, find
  bar, anchor rail, permission card and command metadata; the P2 agent surface
  adds history search popover, voice button, checks list, layout switcher,
  shortcut recorder, density switch, browser bar and annotated screenshot.

The P1 wave also enhances existing components in place: `Trace` grouping and
timing metadata, `MessageScroller` unread jump state, `Toast` stacking and
timer pause, `Composer` shell/waiting states, `QueueList` inserted corrections,
`Progress` copy slots, closable/reorderable/overflowing `Tabs`, and long-path
copyable `Breadcrumb`.

The P2 wave enhances existing components in place: `Progress` gains budget
`used`/`limit` semantics with normal, warning, exceeded, unlimited and unknown
states; `ToggleGroup` gains a selected-description caption for the three-step
`VerbositySwitch` composition; and `Tabs` gains an optional add control with a
12-tab cap for file/preview tab strips.

The runtime theme module ships three built-in palettes (ASCII Terminal,
Amber Phosphor and Monochrome) and switches them with `selectTheme(id)`,
read through the same tokens `nsh/base` and the Tailwind classes name.

The library also keeps its extended Data, Documents, Workspace, Recipes, ASCII
and Motion families: the Plot-backed chart system and recipes, data table and
tree, diff/editor/text/rich document surfaces, dockable workspace and terminal,
the terminal/status recipes, and the dot-pixel primitives (rules, grids,
dither, dot matrix, cursor, pixel icons and LED frame motion).
- Recipes: terminal windows, boot sequences, log viewers, process tables and
  status dashboards.

The completion checklist contains **164 catalog entries**: 131 top-level pages
(141 selectable variants) plus exported composition parts such as menu
checkbox rows, table captions, dialog bodies and the individual color-picker
controls. The Plot catalog entry exposes the native NSH plot
engine with line, area, bar, rule, dot, cell, grid, axis, label, pie, arc,
radial, Sankey and treemap marks. The Chart family composes the same engine
with typed rows, axes, grid, tooltip, legend and registered line, area and bar
marks; Sparkline remains the compact summary form. The Plot page mirrors the
official NSH gallery's complete market, structural and analytical scenario set
without an ASCII mirror overlay.

`examples/gallery` is the TSX documentation showcase. Its landing page follows
the structure of the `nsh-shadcn` docs site: a component index with family
filters, a searchable sidebar, and per-component live preview, usage and API
pages with compact metadata and a full-width preview. Variant families such as
Dialog/AlertDialog/Sheet/Drawer share one route, so related concepts stay
together instead of becoming separate destinations. The demo bodies expose
state matrices at desktop and compact widths instead of a single happy-path
sample. Six consolidated playgrounds keep the controlled fields, overlays,
menus, advanced layouts, document surfaces, chat surfaces and recipes together
for interaction review.
Routes are addressable (`#/components`, `#/c/button`, `#/c/button/usage`,
`#/playground/forms/08`), and every component opens its relevant playground
section.

The authoritative completion checklist is tracked in
[docs/COMPONENTS.md](docs/COMPONENTS.md).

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

The library targets NSH 0.10.x. `serve-web.sh` builds and serves the static web
showcase at `http://127.0.0.1:4173/`. `preview-tui.sh` (or
`nsh run examples/gallery --target tui`) opens the gallery in the terminal:
the shell adapts from an 80×24 compact header and `Menu` dialog through a
100-column no-sidebar detail layout to 120×40 with text nav, component
sidebar and two-column catalogs. Components, Icons, Motion and Blocks all use
terminal-native layouts with live Cell-dialect specimens; `Ctrl+K` opens the
command palette over focused controls, and component pages expose Preview,
Usage and API tabs plus previous/next navigation. `nsh test examples/gallery
--target tui --filter "terminal"` runs the terminal-only gallery tests (TUI
shell, catalog, every component page, LED/Skeleton/control adapters, menu
marks, palette access and wrapping). The blocks showcase runs on the web with
`nsh run examples/blocks --target web`.

Continuous integration in [.github/workflows/ci.yml](.github/workflows/ci.yml)
runs Rust formatting, linting, tests and package verification plus
`nsh check` for the gallery and blocks examples on every push and pull request.
The L0/L1 snapshots and broader UI suites stay available as optional local
checks rather than CI gates. On `main` it
packages the web gallery and deploys it to
[GitHub Pages](https://yuze0101.github.io/nsh-glyph/). Releases in
[.github/workflows/release.yml](.github/workflows/release.yml) are tag-driven:
push a `v*` tag matching the `Cargo.toml` version, or run the Release workflow
manually with a version tag, to publish the crate to crates.io and create a
GitHub Release with the packaged web gallery archive and its checksums (the
crates.io publish step reads the `CARGO_REGISTRY_TOKEN` environment secret,
and the crates.io account must have a verified email address).
Release commits must be on `main`, where the protected CI checks have passed.

## References

- [NSH](https://github.com/longbridge/nsh)
- [nsh-shadcn](https://github.com/caoxing9/nsh-shadcn) for the Rust `nshm`
  packaging pattern and shadcn-compatible API discipline.
- [nsh-longbridge](https://github.com/longbridge/nsh-longbridge) for token
  tiers, component specs and contribution conventions.

## License

MIT. See [LICENSE](LICENSE).

