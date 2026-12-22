# NSH Glyph gallery

The TSX showcase for the Rust `nsh-glyph` nshm.

```sh
nsh run
nsh test
nsh test --target tui --filter "terminal"
./tools/preview-tui.sh
./tools/serve-web.sh
```

`serve-web.sh` builds the static web app and serves it at
`http://127.0.0.1:4173/`. On macOS it supplies the LLVM paths the NSH web
runtime's `rust-lld` needs.

`preview-tui.sh` opens the gallery on NSH's terminal host (`nsh run --target
tui`). The terminal shell adapts to the Cell grid: 80×24 (compact, under 90
columns) has a text header with search, palette, GitHub and a `Menu` navigation
dialog; 90–119 columns such as 100-column pages keep the text nav without a
sidebar so prose and specimens stay full width; 120×40 and wider add the
component sidebar and two-column catalogs. Every component shows a live
`TUI SPECIMEN` in the Cell dialect and opens its full live demo, usage and API
page. Use `Ctrl+K` (or `Cmd+K` where reported) to
open the command palette from anywhere, Tab/Enter to focus and activate, and
arrow keys for tab/variant movement. `nsh test --target tui --filter "terminal"`
runs the terminal-only tests; without the target they are skipped.

The gallery is a TSX documentation site modeled on the `nsh-shadcn` site:

- an introduction page with install snippets, interactive examples and a
  quickstart;
- a searchable sidebar and a `SearchDialog` command palette built on `Command`
  across the 165 catalog entries (132 pages, 142 selectable variants and 23
  composition-only parts), opened with `mod+k` (`ctrl+k` in terminals);
- a component index with family filters in the reference order: Actions,
  Basics, Drag & Drop, Forms, Overlays, Menus, Layout, Chat, Data, Documents,
  Workspace, ASCII and Motion;
- pages at `/`, `/components`, `/components/<family>`, `/c/<id>`,
  `/c/<id>/usage`, `/c/<id>/api`, `/icons`, `/motion`, `/blocks` and
  `/blocks/<id>`;
- a content-first detail page for every component, with compact metadata,
  full-width live preview, usage, generated API and in-place variant tabs;
- related variants grouped under one route (for example, Dialog, Alert Dialog,
  Sheet and Drawer open as separate pages, while Tooltip and Hover Card are
  variants on the Popover route);
- a Plot gallery covering all 21 chart scenarios, grouped into Market and time
  series, Part-to-whole and structure, and Comparison and analysis, with native
  axes, grid, tooltips, keyboard/pointer readouts and responsive charts;
- demo bodies that show state matrices (variants, sizes, disabled, invalid,
  loading and contextual usage) instead of a single sample;
- an Icons page with the searchable 704-icon Pixelarticons catalog;
- a standalone Motion lab for stepped instrument effects;
- a Blocks section that composes full pages (SaaS dashboard, AI agent workspace,
  login and sign-up) from the same components, importing `examples/blocks/src` directly.

It imports the components from `nsh-glyph` directly; the Rust crate stays the
single implementation. The showcase includes a light/dark switch, ASCII,
Monochrome and Amber palette cycling, controlled inputs and checkboxes, overlay
interactions, menus, the full Plot scenario set, document/workspace surfaces
and chat surfaces.

The same showcase runs in the terminal with `--target tui`: the header, Intro,
Components index, component detail pages, Icons, Motion and Blocks use
terminal-native layout and focus behavior, with live per-component TUI
previews. See [../../docs/TUI.md](../../docs/TUI.md) for the dialect contract,
responsive shell and mappings.
