# nsh-ascii

An NSH component library (`nshm`) that draws its interface on a character grid.
Components are TSX built from `nsh` primitives (`View`, `Text`) and `nsh/base`
controls (`Button`, `Checkbox`, `Radio`, `Input`, `Switch`, `Tabs`, `Tree`).

The package metadata in [`nsh.json`](nsh.json) declares `version` `0.1.0` and
`nsh >=0.9`, and maps the `nsh-ascii` entry and its per-component subpath
exports.

## Install

In an app with an `nsh.json`:

```sh
nsh add --path ../nsh-ascii
```

```tsx
import { mount, signal, View } from "nsh";
import { Grid, Meter, Partition, Status, StatusBar } from "nsh-ascii";

const columns = [
  { title: "NAME", width: 14 },
  { title: "STATE", width: 10 },
  { title: "CPU", width: 5, align: "end" as const },
];

function App() {
  const nodes = signal([
    { cells: ["api-1", "online", "12%"] },
    { cells: ["worker-7", "degraded", "88%"], tone: "warning" as const, active: true },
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

A terminal renders the component characters, schematically:

```
╭─ RESOURCES ─────────────────────────────────────── 4 / 6 up ─╮
│ cpu ━━━━━━━━━━━━──────── 62%                                 │
│ ● all systems nominal                                        │
╰──────────────────────────────────────────────────────────────╯
╭─ NODES ──────────────────────────────────────────────────────╮
│   NAME            STATE         CPU                          │
│   ────────────────────────────────────────────────────────── │
│   api-1           online        12%                          │
│ ▸ worker-7        degraded      88%                          │
│   [space] toggle · [enter] open                              │
╰──────────────────────────────────────────────────────────────╯
────────────────────────────────────────────────────────────────
 NORMAL │cpu 62%                                   12:04:33 UTC
```

## Components

Exported from `nsh-ascii` (`src/index.ts`):

| Family | Components |
| --- | --- |
| Frame and layout | `Partition`, `Rule`, `StatusBar`, `StatusKeys`, `Log`, `LogLine`, `LogMessage`, `Outline`, `OutlinePane`, `Grid`, `Frame`, `FrameTop`, `FrameBody`, `FrameBottom`, `FrameEdge`, `Line` |
| Type | `Label`, `LabelFill`, `Key`, `KeyHints`, `Caret` |
| Readouts | `Meter`, `Spark`, `Status` |
| Choice | `Check`, `CheckList`, `Choice`, `ChoiceGroup`, `ChoiceRow`, `Switch`, `SwitchRow`, `Tabs`, `TabPanel` |
| Action and input | `Action`, `ActionRow`, `Field`, `PromptLine` |

Also exported: `checkMark`, text helpers (`width`, `truncate`, `pad`, `rowText`,
`tableWidth`, `headerText`), size constants and helpers (`ROW`, `COLUMN`,
`type`, `line`, `gap`, `fixed`, `cells`), and theme/glyph helpers.

`GridHead` and `cellText` are exported from the `nsh-ascii/grid` subpath;
`STROKES_UNICODE` and `STROKES_ASCII` from `nsh-ascii/theme` and
`nsh-ascii/glyphs`.

## Fidelity

`setFidelity("unicode" | "ascii" | "mono")` sets the `fidelity` signal
(default `"unicode"`). Components that read `strokes()` and `marks()` at render
time use:

| Fidelity | Strokes | Marks | `isColoured()` |
| --- | --- | --- | --- |
| `unicode` | `╭ ╮ ╰ ╯ ─ │` | `✓ ✕ ● ○ ▸ ▾ › … •`; bars `░ ▒ ▓ █`; spark `▁ ▂ ▃ ▄ ▅ ▆ ▇ █` | `true` |
| `ascii` | `+ + + + - \|` | `x X * o > v > ... *`; bars `. : + #`; spark `. : ; + * # % @` | `true` |
| `mono` | same as `ascii` | same as `ascii` | `false` |

`mono` currently falls back to the `ascii` strokes and marks. `isColoured()`
returns `false` for `mono`, but no component reads it, so colours are unchanged.
Some glyphs are fixed and do not change with fidelity: `Meter` (`━ ─ █ ░`),
`Grid` (the `▸` caret, `─` header rule and `…` truncation), `Rule`'s heavy run
(`━`), `Log`'s tone marks, and brackets/parentheses in `Action`, `Key`, `Check`,
`Choice`, `Switch` and `Tabs`.

## Themes

[`theme.json`](theme.json) defines `cssVars.theme` (monospace font stack and
zero radii) and `light` and `dark` palettes in OKLCH. `gallery/nsh.json` points
NSH at `../theme.json`. Relative to NSH's default tokens, `theme.json` adds
`brand`, `faint`, `info`, `inset`, `line`, `success`, `surface`, `warning`,
`media`, `on-media`, `scrim`, `font-sans`, `font-mono`, `radius-md`,
`radius-lg` and `radius-xl`.

`src/theme.ts` maps `Tone` to `ink`, `fill` and `edge` utility classes, and
`FrameInk` to stroke classes. Components use utility classes rather than colour
literals. `ink` and `frameInk` are read by components; `fill`, `edge` and
`surface` are exported maps not currently used by component render code.

## Development

`gallery/` contains sample apps (`App.tsx`, `ascii.tsx`, `outline.tsx`) and
tests (`App.test.tsx`, `text.test.ts`, `outline.test.tsx`). Run the tests from
the gallery:

```sh
cd gallery && nsh test
```

See [`docs/DESIGN.md`](docs/DESIGN.md) for the implementation notes, component
behaviour and export map.
