# nsh-ascii

**An operator interface, drawn on the character grid.** A component library for
[Native Shell (NSH)](https://nsh.dev): the same TSX draws a native window on
macOS, a page on iOS, a sheet on Android, HTML on the web, and a character grid
in a terminal.

nsh-ascii takes the cheapest of those surfaces as its design and lets the richer
ones follow. A box is box drawing characters rather than a border, a value is a
glyph as well as a colour, a row is a whole number of terminal cells, and one
monospace typeface carries the whole interface. What the library gains is not a
retro look: it is an interface whose alignment, hierarchy and state survive
being drawn in a terminal, on a phone and on a 2x display without a second
design.

## Install

nsh-ascii is a TSX `nshm`. In an app with an `nsh.json`:

```sh
nsh add --path ../nsh-ascii
```

```tsx
import { mount, signal, View } from "nsh";
import { Grid, Key, KeyHints, Meter, Partition, Status, StatusBar } from "nsh-ascii";

const columns = [
  { title: "NAME", width: 14 },
  { title: "STATE", width: 10 },
  { title: "CPU", width: 5, align: "end" as const },
];

function App() {
  const nodes = signal([
    { cells: ["api-1", "online", "12%"] },
    { cells: ["worker-7", "degraded", "88%"], tone: "warning" as const },
  ]);
  return (
    <View class="flex-1 bg-background">
      <View class="flex-1 p-4 gap-3">
        <Partition title="RESOURCES" ink="strong" meta="4 / 6 up">
          <Meter value={0.62} label="cpu" reading="62%" />
          <Status tone="success">all systems nominal</Status>
        </Partition>
        <Partition title="NODES">
          <Grid columns={columns} rows={nodes()} footer="[space] toggle · [enter] open" />
        </Partition>
      </View>
      <StatusBar
        mode="NORMAL"
        items={[{ label: "cpu", value: "62%" }]}
        trailing="12:04:33 UTC"
      />
    </View>
  );
}

mount(App);
```

That app draws this in a terminal:

```
╭─ RESOURCES ────────────────────────────────────── 4 / 6 up ─╮
│cpu ━━━━━━━━━━━━──────── 62%                                 │
│● all systems nominal                                        │
╰─────────────────────────────────────────────────────────────╯
╭─ NODES ─────────────────────────────────────────────────────╮
│  NAME            STATE         CPU                          │
│  ────────────────────────────────────────────────────────── │
│  api-1           online        12%                          │
│  ▸ worker-7      degraded      88%                          │
│  [space] toggle · [enter] open                              │
╰─────────────────────────────────────────────────────────────╯
────────────────────────────────────────────────────────────────
 NORMAL │cpu 62%                                    12:04:33 UTC
```

and the same tree in a macOS window, on an iPhone and in a browser, with the
system's text, input, focus and accessibility underneath.

## Components

| Family | Components |
| --- | --- |
| Grid | `Partition`, `Rule`, `Grid`, `Log`, `StatusBar` |
| Type | `Label`, `LabelFill`, `Key`, `KeyHints`, `Caret` |
| Readouts | `Meter`, `Spark`, `Status` |
| Choice | `Check`, `Choice`, `Switch`, `Tabs` |
| Action | `Action`, `ActionRow`, `Field`, `PromptLine` |

## Fidelity

`setFidelity("unicode" | "ascii" | "mono")` decides how much of the character
set the interface may use. `unicode` draws `╭╮╰╯ ─ │`, `✓ ✕ ● ▸` and the block
gauges; `ascii` replaces all of them with seven bit characters for a font or a
terminal without them; `mono` also drops the accent colours, so every state is
carried by a glyph and a word. See [`docs/DESIGN.md`](docs/DESIGN.md) for the
contract.

## Themes

Colors come from the app's `theme.json`: nsh-ascii adds `faint`, `line`,
`inset` and `brand` beside the roles NSH already knows. [`theme.json`](theme.json)
is a starting theme (amber-on-paper in light, phosphor-on-dark in dark), and a
host app's theme replaces it without a line changing in the library.

## Roadmap

The first release covers the operator interface: grid, type, readouts, choice
and action. The families that follow are `Overlay` (a modal partition drawn
over one), `Tree` (an outline with the terminal's own disclosure marks),
`Trace` (a stack of spans on the grid) and `Form` (a field list with the return
key's chain).

## License

MIT.
