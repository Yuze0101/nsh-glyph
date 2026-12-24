# Working on nsh-glyph

A dot-pixel and ASCII-art component library for NSH 0.11.x.

## Read first

- `README.md`: purpose, repository layout, current coverage and run commands.
- `DESIGN.md`: the visual and interaction contract.
- `docs/DESIGN.md`: the dot-code UI design baseline and acceptance rules.
- `docs/COMPONENTS.md`: the component inventory by runtime family.
- `docs/TUI.md`: the terminal (Cell) dialect contract.

## Conventions

- Rust is the single source of truth. TSX consumption goes through the
  `#[native_module("nsh-glyph")]` registry.
- Keep component behavior on `nsh/base` where a counterpart exists.
- Use semantic theme tokens or named design tokens. Do not scatter color
  literals through components.
- First-party glyphs combine Unicode (box drawing, block/shade elements,
  geometric symbols), Braille/LED matrix-dot graphics and ASCII prompts.
  Decorative glyphs must not be the only label.
- Code, comments, documentation, commit titles and pull requests are in
  English.
- Add a unit test proving every Tailwind class used by a component is known to
  NSH.

## Checks

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets
nsh check examples/gallery
nsh check examples/blocks
nsh test examples/gallery
nsh test examples/blocks
nsh test examples/gallery --target tui --filter "terminal"
examples/gallery/tools/serve-web.sh
```

CI (`.github/workflows/ci.yml`) runs on pushes to `main`, pull requests and
manual dispatch. It runs `cargo fmt --all --check`, `cargo clippy --all-targets
--locked -- -D warnings`, `cargo test --locked` and `cargo package --locked
--no-verify`, plus `nsh check` for `examples/gallery` and `examples/blocks`.
Pushes to `main` package the web gallery and deploy it to GitHub Pages. CI does
not run `nsh test`; those suites and the L0/L1 snapshots are optional local
checks.
