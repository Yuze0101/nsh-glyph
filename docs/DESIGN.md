# nsh-ascii — the design

**An operator interface, drawn on the character grid.** nsh-ascii is a component
library for [NSH (Native Shell)](https://nsh.dev): the same TSX draws a native
window on macOS, a page on iOS, a sheet on Android, HTML on the web, and a
character grid in a terminal. The library takes the cheapest of those surfaces
as its design and lets every richer one follow it, rather than the other way
round.

## Why a grid first library

Every cross platform UI toolkit is designed in points and then degraded toward a
terminal, and the terminal is where the compromise shows: shadows become
nothing, corners become square, icons become missing glyphs, two columns stop
lining up. nsh-ascii inverts the order.

- **The cell is the unit.** A row is 16 points, a column 8. Every gap, inset and
  height is a whole number of rows or columns, so a design holds its alignment
  in a 16 point terminal cell and in a 2× display alike.
- **A box is characters.** A partition is a top rule carrying its title, a
  stroke down each side, a bottom rule. It is drawn from `─│╭╮╰╯`, not from a
  border property, so nesting a partition in a partition is a change of ink and
  not a change of shape.
- **A value is a glyph as well as a colour.** A meter fills with `━` and empties
  with `─`; a status is `● online`, not a green dot alone; a checkbox is `[✓]`.
  With colour removed (a monochrome terminal, `NO_COLOR`, a colour blind
  reader) everything still reads.
- **One typeface.** Monospace, at every size. It is what a terminal has, and it
  is what makes a column of numbers line up.

## The fidelity ladder

`setFidelity()` switches how much of the character set the interface may use.
It is the library's one global decision, and the same contract NSH's terminal
backend follows.

| Fidelity | Strokes | Marks | Colour |
| --- | --- | --- | --- |
| `unicode` (default) | `╭╮╰╯ ─ │` | `✓ ✕ ● ○ ▸ ▾ ▁▂▃▄▅▆▇█ ░▒▓█` | accents |
| `ascii` | `+ + + + - \|` | `x X * o > v .,;+*#%@` | accents |
| `mono` | as `ascii` | as `ascii` | one ink |

A component reads `strokes()` and `marks()` at draw time, so a switch redraws
every frame on the next commit. A font without the box drawing block, an SSH
session into a minimal terminal, a monochrome reader: each is one call, not a
second theme.

## Colour is a role, never a literal

Every ink, edge and fill is a role of the app's `theme.json`. The library adds
these roles:

| Role | Meaning in the interface |
| --- | --- |
| `foreground` | the body of a line |
| `muted-foreground` | a label, a column title |
| `faint` | a timestamp, a count, a key cap's neighbour |
| `line` | a rule, a frame's stroke, a separator |
| `border` | the one silhouette that matters (a `strong` partition) |
| `inset` | a well: the ground a field or a log sits in |
| `brand` | the current thing: a caret, the chosen tab, a filled meter |
| `success` / `warning` / `info` / `destructive` | a state, always beside a word or a mark |

No component writes a hex value. A theme switch, an appearance change and a
host app's own theme all reach every frame through the same classes.

## What a component is made of

- **Behavior belongs to `nsh/base`.** A button is a `Button`, a checkbox a
  `Checkbox`, a tab list `Tabs` and `Tab`. Presses, keyboard activation, focus,
  the roles and the states come from the element; nsh-ascii supplies the
  characters and the ink. That is why a `Check` is a `Checkbox` with `[✓]`
  around its label, and why a `Tabs` strip is keyboard navigable without the
  library implementing a single key.
- **A component draws text, not widgets, where the grid is stronger.** A `Grid`
  is a table of aligned text: columns are padded by cells (wide characters
  count two) and a long cell is cut with the ellipsis of the active fidelity.
  A `Log` is time, source and message on one row per line. Neither is a table
  with sortable headers; a data heavy view is built from them and composed by
  the app.
- **A container is a `Partition`, not a card.** An interface is a set of
  partitions, each titled in its own rule, each holding rows. Nesting uses a
  quieter ink, so the hierarchy is depth of frame rather than depth of shadow.
- **The bottom row is a `StatusBar`.** Mode, readings, clock, always one line,
  always last. The keys a page accepts are `Key`s on the row above.
- **Terminals draw their own controls.** Where `nsh/base` already paints a
  checkbox, radio or switch as `[x]`, `[●]`, `[on ]` in the terminal idiom,
  nsh-ascii draws no second mark: it styles the label and leaves the terminal's
  own form alone.

## Voice

The interface speaks like a terminal: short, lowercase, factual, no
exclamation. `> all systems nominal`, not `✓ All Systems Operational!`. A
reading carries its unit; a hint names the key before the action
(`[space] toggle`); an empty state says what is missing in one line. Labels
are sentence case, and a heading is the only thing in bold.

## The parts

| Family | Components |
| --- | --- |
| Grid | `Partition`, `Rule`, `Grid`, `Log`, `StatusBar` |
| Type | `Label`, `LabelFill`, `Key`, `KeyHints`, `Caret` |
| Readouts | `Meter`, `Spark`, `Status` |
| Choice | `Check`, `Choice`, `Switch`, `Tabs` |
| Action | `Action`, `ActionRow`, `Field`, `PromptLine` |

Everything is one registry entry per file, importable whole (`nsh-ascii`) or one
part at a time (`nsh-ascii/meter`), which is the distribution model NSH modules
share with shadcn: the source belongs to the app the moment it is installed.
