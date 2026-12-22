# nsh-ascii implementation notes

These notes describe the code in `src/` as it exists in this repository.
`nsh.json` declares version `0.1.0`, `nsh >=0.9`, and subpath exports for the
entry module, `theme`, `glyphs`, and each component file (`partition`, `rule`,
`label`, `key`, `meter`, `spark`, `grid`, `field`, `tabs`, `check`, `choice`,
`status`, `action`, `switch`, `status-bar`, `log`, `outline`).

## Layout

- `src/index.ts` — public re-exports.
- `src/theme.ts` — `Tone`, `ink`, `fill`, `edge`, `FrameInk`, `frameInk`,
  `surface`, `MONO`; re-exports glyph/fidelity API.
- `src/lib/glyphs.ts` — `fidelity` signal, `setFidelity`, `marks()`,
  `strokes()`, `isColoured()`, `repeat()`.
- `src/lib/sizes.ts` — `type`, `line`, `gap`, `ROW`, `COLUMN`, `EDGE`,
  `MIN_LABEL`, `fixed()`, `cells()`.
- `src/lib/text.ts` — `width`, `truncate`, `pad`, `Column`, `rowText`,
  `tableWidth`, `headerText`.
- `src/lib/frame.tsx` — `Frame`, `FrameTop`, `FrameBody`, `FrameBottom`,
  `FrameEdge`, `Line`.
- `src/components/` — `grid.tsx` + `grid-line.tsx` and the other components.

## Sizes

`src/lib/sizes.ts`:

| Export | Values |
| --- | --- |
| `type` | `micro` 10, `small` 11, `body` 12, `title` 13, `display` 16 |
| `line` | `micro` 14, `small` 16, `body` 18, `title` 20, `display` 24 |
| `gap` | `none` 0, `hair` 2, `tight` 4, `snug` 6, `base` 8, `roomy` 12, `wide` 16, `page` 24 |
| `ROW` / `COLUMN` | 16 / 8 points |
| `EDGE` / `MIN_LABEL` | 1 / 3, not re-exported from `src/index.ts` |

Components use `ROW` as `lineHeight` and `type.micro`, `type.small` or
`type.body` as `fontSize`. `fixed()` and `cells()` are exported from
`src/index.ts` but not called by component render code.

## Text cells

`src/lib/text.ts` counts cells with `pointWidth()` over a `WIDE` range table:
CJK/Hangul/full-width ranges, emoji ranges and `0x20000-0x3fffd` count as two
cells; combining marks (`0x0300-0x036f`, `0xfe00-0xfe0f`) and ZWJ (`0x200d`)
count as zero; everything else as one.

- `width(text)` sums cell widths.
- `truncate(text, cells, ellipsis = "…")` cuts on a cell boundary and appends
  the given ellipsis; the default is always `…`, independent of fidelity.
- `pad(text, cells, align = "start")` truncates, then pads with spaces.
- `rowText(cells, columns, gap = 2)` pads each cell and joins with `gap`
  spaces, trimming trailing spaces.
- `tableWidth(columns, gap = 2)` sums column widths plus gaps.
- `headerText(columns, gap = 2)` applies `rowText` to column titles.

`Column` is `{ title: string; width: number; align?: "start" | "end" }`.

## Fidelity and glyphs

`src/lib/glyphs.ts`:

- `fidelity = signal<Fidelity>("unicode")`; `setFidelity(next)` updates it.
- `strokes()` returns `STROKES_UNICODE` for `"unicode"` and `STROKES_ASCII`
  for `"ascii"` and `"mono"`.

| Fidelity | Strokes | Marks | `isColoured()` |
| --- | --- | --- | --- |
| `unicode` | `╭ ╮ ╰ ╯ ─ │` | `✓ ✕ ● ○ ▸ ▾ › … •`; bars `░ ▒ ▓ █`; spark `▁ ▂ ▃ ▄ ▅ ▆ ▇ █` | `true` |
| `ascii` | `+ + + + - \|` (`topLeft`, `topRight`, `bottomLeft`, `bottomRight`, `horizontal`, `vertical`) | `x X * o > v > ... *`; bars `. : + #`; spark `. : ; + * # % @` | `true` |
| `mono` | same as `ascii` | same as `ascii` | `false` |

`isColoured()` is not called by any component; `mono` only switches strokes and
marks to the ASCII set. `marks().ellipsis` and `marks().bars` are not referenced
by component render code.

Read at render time:

- `strokes()`: frame (`Frame` / `FrameTop` / `FrameBody` / `FrameBottom` /
  `FrameEdge`), `Rule`, `StatusBar`.
- `marks()`: `Check` (`check`, non-terminal), `Choice` (`dot`, non-terminal),
  `Spark` (`spark`), `Status` (`dot`/`ring`), `Caret` (`caret`), `Tabs`
  (`caret`), `Outline` (`caret`, non-terminal).

Fixed glyphs that ignore fidelity: `Meter` (`━ ─ █ ░`), `Grid` (`▸`, `─`, `…`),
`Rule` heavy (`━`), `Log` tone marks (`▸ ✓ ! i ✕`), and brackets/parentheses
in `Action`, `Key`, `Check`, `Choice`, `Switch`, `Tabs`.

## Theme roles

`src/theme.ts` defines:

- `ink`: `Tone` -> `text-*` utility classes (`danger` -> `text-destructive`).
- `fill`: `Tone` -> `bg-*` classes (`danger` -> `bg-destructive`).
- `edge`: `Tone` -> `border-*` classes; `muted` and `faint` -> `border-line`.
- `frameInk`: `quiet` -> `text-line`, `strong` -> `text-border`, `accent` ->
  `text-brand`.
- `surface`: `page`/`panel` -> `bg-background`, `raised` -> `bg-surface`,
  `inset` -> `bg-inset`, `card` -> `bg-card`.
- `MONO = "font-mono"`.

Components read `ink` and `frameInk`; `fill`, `edge`, `surface` and `MONO` are
exported but not referenced by component render code (`meter.tsx` re-exports
`edge`/`fill`, `action.tsx` re-exports `ink`). Components otherwise use utility
classes directly (`font-mono`, `text-foreground`, `text-muted-foreground`,
`text-faint`, `text-brand`, `text-line`, `text-border`, `text-destructive`,
`text-success`, `text-warning`, `text-info`, `font-bold`, and `border-*`/`bg-*`
classes in `Switch`).

`theme.json` has `cssVars.theme` (`font-sans`/`font-mono` monospace stack,
`radius*` 0, `scrim`, `media`, `on-media`) and `light`/`dark` OKLCH palettes.
Relative to the default token list in `.nsh/types/nsh/tokens.d.ts`, it adds
`brand`, `faint`, `info`, `inset`, `line`, `success`, `surface`, `warning`,
`media`, `on-media`, `scrim`, `font-sans`, `font-mono`, `radius-md`,
`radius-lg`, `radius-xl`. `gallery/nsh.json` uses `"theme": "../theme.json"`.

## Component behavior

- `Partition` (`src/components/partition.tsx`): `Frame` in a `View` with `class`;
  passes `title`, `meta`, `ink`, `titleInk`, `metaInk`, `gap`, `pad`,
  `children`. No `style` prop.
- `Frame` (`src/lib/frame.tsx`): top rule (`╭─ title ── meta ─╮` style), body with
  `paddingStart`/`paddingEnd` `pad ?? 8`, `paddingVertical` and `gap`
  `gap ?? 2`, absolute side edges of up to 512 vertical strokes, bottom rule.
  Stroke runs are 320 horizontal glyphs clipped by one-line text.
- `Rule`: leading horizontal stroke, optional ` label `, flex run of 320
  horizontal strokes (`━` when `heavy`), optional ` meta`, trailing stroke.
- `StatusBar`: optional 320-stroke top rule (`rule ?? true`), optional
  ` mode ` + vertical stroke, flex row of items with `columnGap: 12`, optional
  trailing text. Item label in `text-faint`/`type.micro`, value in
  `ink[tone ?? "default"]`/`type.small`.
- `Label` / `LabelFill`: `Label` is one `Text`; `LabelFill` adds a growing
  `View` and `numberOfLines: 1`, `textOverflow: "ellipsis"`.
- `Key`: fixed `[children]` + optional ` action`; `pressed` -> `text-brand
  font-bold`; `KeyHints` wrapping row (`columnGap` default 12); `Caret` renders
  `marks().caret + " "` or two spaces when `shown === false`.
- `Meter`: filled cells `round(value * total)` clamped to `0..total`; default
  `total` 20, `tone` `brand`; `"rule"` uses `━`/`─`, `"blocks"` uses `█`/`░`.
- `Spark`: reads `marks().spark`; floor/ceiling default to min/max values, span
  clamped to at least 1; each value indexes one of 8 glyphs.
- `Status`: mark `marks().dot` or `marks().ring` (none omits) in `ink[tone ??
  "muted"]`; text `ink[tone]` with `strong`, else `text-foreground`.
- `Check` (`nsh/base` `Checkbox`): non-terminal draws `[mark] ` where mark is
  `indeterminate ? mixed ?? "-" : checked ? on ?? marks().check : off ?? " "`;
  terminal omits custom mark. `checkMark(on, mixed, unicode)` returns `-`, `x`
  or `marks().check`, else `" "`. `isTerminal = platform.idiom === "terminal"`
  is module-level.
- `Choice` (`nsh/base` `Radio`): non-terminal draws `(marks().dot|space) `;
  terminal omits custom mark. `ChoiceGroup` wraps `RadioGroup` with `gap: 0`;
  `ChoiceRow` uses `columnGap: 16`. `isTerminal` is module-level.
- `Switch` (`nsh/base` `Switch`): non-terminal draws `[onLabel]`/`[offLabel]`
  (defaults `on`/`off`) and supplies `trackClass`/`thumbClass`; terminal omits
  both. `isTerminal` is module-level.
- `Tabs` (`nsh/base` `Tabs`/`Tab`): selected tab shows `marks().caret + " "` in
  `text-brand font-bold` and `[title]` in `text-foreground font-bold`; others
  show two spaces and `[title]` in `ink[tone ?? "muted"]`. Always passes
  `indicatorClass=""`. `TabPanel` renders children while `value === of`.
- `Action` (`nsh/base` `Button`): fixed `[` + optional `glyph + " "` + ` label `
  + `]`; variant ink (`default` foreground, `primary` brand bold, `danger`
  destructive, `quiet` muted). `tone` prop is accepted but unused;
  `selectedStyle` is split out and not forwarded. `ActionRow` wraps with
  `columnGap` default 12.
- `Field` (`nsh/base` `Input`): optional ` prompt ` (`text-brand`), ` label `
  (`text-muted-foreground`), then `Input` with `flex-1`, `paddingHorizontal: 4`,
  `paddingVertical: 0`, `minHeight: ROW`, `autoCapitalize="none"`,
  `autoCorrect={false}`, `accessibilityState={{ invalid }}`; invalid uses
  `text-destructive`, else `ink[tone ?? "default"]`; optional ` hint`.
  `PromptLine` renders `prompt ?? ">"` before a `Field` with no prompt.
- `Grid`: header row + optional header rule (fixed `─` run of column rule plus
  200) + `GridLine` rows + optional footer. Caret column is 2 cells; active
  row shows `▸ ` in `text-brand font-bold`, others two spaces in `text-faint`.
  Cells use `rowText` and row tone. `GridHead`/`cellText` are module exports,
  not re-exported from `index.ts`.
- `Log`: `TONE_MARK` default/muted/faint `" "`, brand `▸`, success `✓`,
  warning `!`, info `i`, danger `✕`. `LogLine` mark column width 16 points,
  `at` column `(atWidth + 1) * COLUMN` points, `source` column
  `(sourceWidth + 1) * COLUMN` points, both omitted when width is 0 or value
  absent; message wraps. `Log` defaults `atWidth`/`sourceWidth` to 8, `marks`
  to `true`.
- `Outline` (`nsh/base` `Tree`): `renderItem` is `undefined` on terminal;
  otherwise `OutlineRow` indents `"  ".repeat(depth)`, draws `marks().caret +
  " "` for folders, and colors disabled labels `text-faint`, others `ink[tone
  ?? "muted"]`. `OutlinePane` shows `title` (plus `meta` after two spaces) and
  children. `isTerminal` is module-level.

## Exports and tests

`src/index.ts` exports the theme maps and glyph helpers, `Frame` parts, sizes,
text helpers, and the components/prop types listed in `README.md`. `GridHead`
and `cellText` are available only through the `nsh-ascii/grid` subpath.
`STROKES_UNICODE`/`STROKES_ASCII` are available from `nsh-ascii/theme` and
`nsh-ascii/glyphs`.

`gallery/` contains sample apps `App.tsx`, `ascii.tsx`, `outline.tsx` and tests
`App.test.tsx`, `text.test.ts`, `outline.test.tsx`; `cd gallery && nsh test`
passes all 9 tests. `gallery/outline.tsx` passes `style` to `Partition`, which
`PartitionProps` does not declare; `nsh check` in `gallery/` reports TS2322 for
that line.
