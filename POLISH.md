# Next: what the first release leaves out

The first release covers the operator interface: grid, type, readouts, choice
and action. Each item below is a family the design already implies.

- **Overlay** — a modal partition over a dimmed page, drawn with the same
  frame; a confirmation is `[ SAVE ]` and `[ CANCEL ]` on its last row.
- **Trace** — a stack of spans on the grid (service, operation, duration),
  a bar meter per row, the terminal's `└─` at the deepest level.
- **Form** — a field list whose Return key walks the chain, with the error
  line under the field that failed.
- **Guide** — a key cheat sheet page that renders itself from the library's
  own registry, so a new component documents its keys where it is added.
- **Palette** — a command palette from characters: a prompt line, a grid of
  matches, the highlighted row banded.
