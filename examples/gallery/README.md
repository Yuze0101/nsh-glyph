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
tui`). The terminal shell adapts to the Cell grid: 80×24 has a text header
with search, palette, GitHub and a `Menu` navigation dialog; 100-column pages
keep the text nav without a sidebar so prose and specimens stay full width;
120×40 and wider add the component sidebar and two-column catalogs. Every
component shows a live `TUI SPECIMEN` in the Cell dialect and opens its full
live demo, usage and API page. Use `Ctrl+K` (or `Cmd+K` where reported) to
open the command palette from anywhere, Tab/Enter to focus and activate, and
arrow keys for tab/variant movement. `nsh test --target tui --filter "terminal"`
runs the terminal-only tests; without the target they are skipped.

The gallery is a TSX documentation site modeled on the `nsh-shadcn` site:

- an introduction page with install snippets, feature cards and a component grid;
- a searchable sidebar and command palette across all 131 component pages,
  each addressable at `/c/<component-name>`;
- a component index with the reference gallery's family filters and page order:
  Actions, Basics, Forms, Overlays, Menus, Layout and Chat, followed by the
  extended Data, Documents, Workspace, Recipes, ASCII and Motion families;
- a content-first detail page for every component, with compact metadata,
  full-width live preview, usage, generated API and in-place variant tabs;
- related variants grouped under one route (for example, Dialog, Alert Dialog,
  Sheet and Drawer) rather than duplicated as separate destinations;
- a Plot gallery covering all 21 official chart scenarios, with native axes,
  grid, tooltips, keyboard/pointer readouts, charts and responsive layouts.
  The scenario rail is chart-first, touch-sized and followed by a compact
  reference index;
- demo bodies that show state matrices (variants, sizes, disabled, invalid,
  loading and contextual usage) instead of a single sample;
- a standalone Motion lab for stepped instrument effects;
- a Blocks section that composes full pages (SaaS dashboard, AI agent workspace,
  login and sign-up) from the same components, importing `examples/blocks/src` directly.

It imports the components from `nsh-glyph` directly; the Rust crate stays the
single implementation. The showcase includes a light/dark switch, ASCII,
Monochrome and Amber palette cycling, controlled inputs and checkboxes, overlay
interactions, menus, the full Plot scenario set, reusable Rust chart recipes,
document/workspace surfaces and chat surfaces.

The same showcase runs in the terminal with `--target tui`: the header, Intro,
Components index, component detail pages, Icons, Motion and Blocks use
terminal-native layout and focus behavior, with live per-component TUI
previews. See [../../docs/TUI.md](../../docs/TUI.md) for the dialect contract,
responsive shell and mappings.


