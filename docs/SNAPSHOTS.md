# L0 visual snapshots

`examples/snapshots` is the golden-image and text-frame baseline for the
eight core `nsh-glyph` components. It is the Wave L0 gate before new P0
components are added: every applicable state of Button, Input, Checkbox,
Select, Dialog, Tabs, Table and Toast is captured in both presentation
dialects and all three themes.

## Matrix and coordinates

- **Components** (directory names are kebab-case): `button`, `input`,
  `checkbox`, `select`, `dialog`, `tabs`, `table`, `toast`.
- **States**: `default`, `hover`, `focus`, `disabled`, `selected`, `invalid`.
- **Themes**: `light` (ascii light), `dark` (ascii dark), `mono` (monochrome
  light).
- **GUI**: 1200×800 PNG.
- **TUI**: 120×40 Cell text frame, plus an 80×24 narrow frame for layout
  collapse.

The source of truth for applicability is
`examples/snapshots/l0/matrix.json`. A state is either applicable in both
dialects, globally n/a with a reason, or n/a in one dialect with a reason.
In L0:

- TUI `hover` is n/a because `Dialect.has_hover()` is false in the terminal.
- Button has no `selected` or `invalid` state.
- Input `selected` is native editor runtime selection, not a field state.
- Dialog has no `selected` or `invalid` state.
- Tabs has no `invalid` state.
- Table has no `focus`, `disabled` or `invalid` state.
- Toast has no `disabled`, `selected` or `invalid` state.

This gives 28 applicable TUI states (84 TUI frames) and 36 applicable GUI
states (108 GUI frames). Applicable states are complete; n/a entries cannot
receive a fabricated file.

## Focus determinism

Every capture mounts a fresh specimen, including when only the theme changes:
`scenarioTheme()` is a dependency of the specimen render and changes for each
of `light`, `dark` and `mono`. Keyboard focus and transient component state
therefore cannot carry from one frame into the next.

The `focus` state is produced by a fixed number of Tab presses after that fresh
mount (`FOCUS_TABS` in `examples/snapshots/tests/l0.test.tsx`): one for a
single-control specimen, and two for Dialog, where opening auto-focuses Close
and two Tabs reach the primary Archive action. A `focus` capture must land on
the same control in `light`, `dark` and `mono`, in both TUI and GUI. Roving
groups such as Tabs land on their selected entry tab, which is the list's
intended keyboard-focus stop.

## Golden layout

Goldens live at `examples/snapshots/l0/`, with `l1/` and `l2/` reserved as
siblings for later waves. Each capture sits at
`<component>/<state>/<file>`:

| Theme | TUI 120×40 | TUI 80×24 | GUI |
|---|---|---|---|
| ascii light | `tui.txt`, `tui.cells.json` | `tui.80x24.txt`, `tui.80x24.cells.json` | `gui.png` |
| ascii dark | `dark.tui.txt`, `dark.tui.cells.json` | `dark.tui.80x24.txt`, `dark.tui.80x24.cells.json` | `dark.gui.png` |
| monochrome | `mono.tui.txt`, `mono.tui.cells.json` | `mono.tui.80x24.txt`, `mono.tui.80x24.cells.json` | `mono.gui.png` |

`manifest.json` records the coordinate, theme-to-file map, applicability
matrix, and the byte size and SHA-256 of every golden. It contains no
timestamps or machine paths. `matrix.json` remains the editable input; the
manifest embeds the resolved matrix.

### Text frames

Each `.txt` file is UTF-8, one line per Cell row (40 lines for 120×40, 24
lines for 80×24), lines separated by LF, no trailing blank line, no ANSI
escapes, and no header metadata. Trailing spaces are trimmed by Cell column;
wide glyphs count two columns. The first line may be blank when the specimen
starts below the top padding.

### Role and token files

`tui.cells.json` (and the dark, mono and 80×24 variants) carries the same
frame as styled runs:

```json
{
  "format": "nsh-glyph-roles",
  "version": 1,
  "width": 120,
  "height": 40,
  "theme": "ascii",
  "scheme": "light",
  "palette": {
    "foreground": "#161615",
    "background": "#f1f0ec",
    "primary": "#d95d16",
    "destructive": "#c82323"
  },
  "rows": [
    {
      "text": "…",
      "runs": [
        {
          "col": 0,
          "len": 120,
          "fg": "foreground",
          "bg": "background",
          "bold": false,
          "dim": false,
          "reverse": false,
          "underline": false
        }
      ]
    }
  ]
}
```

Every `fg`/`bg` value is a semantic role resolved to a token value in
`palette`. The palette is read from `src/theme/themes/ascii/theme.json`
(light or dark) or `src/theme/themes/monochrome/theme.json` (light): light
`primary` is `#d95d16`, dark `primary` is `#ff7a1a`, and monochrome uses its
own token table. Runs also carry whether the Cells are bold, dim, reversed
(inverse video) or underlined.

NSH's terminal host maps app colors onto the terminal's own palette before
painting Cells (default ink, dim, surface bands, ANSI hues and the platform
focus accent). The role file normalizes those terminal meanings back to the
glyph role that produced them, and stores the glyph theme token value; the
raw terminal hex/named colors are not committed, and components never write
hex colors. Acceptance scripts can count where a role such as `primary`
appears per component and state.

### GUI screenshots

PNG frames are captured on the Linux GTK host at 1200×800 with the app
window at that size. They cover ascii light, ascii dark and monochrome
light. The GUI frames are pixel-complete; the role mapping applies only to
the TUI side.

## Checking and updating

```sh
# Run both dialects and verify every golden, manifest hash and n/a entry.
python3 examples/snapshots/tools/snapshot.py check

# Capture and rewrite goldens and manifest. Refused when CI is set.
python3 examples/snapshots/tools/snapshot.py update

# Re-check already captured raw frames without running NSH again.
python3 examples/snapshots/tools/snapshot.py check --no-run

# Capture only one dialect (useful while iterating; check fills the other
# from committed goldens).
python3 examples/snapshots/tools/snapshot.py check --targets tui
```

Raw captures and GUI diff images are written under
`examples/snapshots/.out/`, which is ignored by git. `check` stops at the
first difference and prints the golden path, the line number, and the
expected and actual line. A GUI mismatch prints the first differing pixel
and total pixel count, and writes a diff image to
`examples/snapshots/.out/diffs/<component>/<state>/<file>.png`.

`update` is refused when `CI` or `GITHUB_ACTIONS` is set. CI runs
`snapshot.py check` for both dialects on pull requests; TUI and GUI
snapshots are both required.

## Adding a capture

1. Add the state to `matrix.json` with an applicability reason or an empty
   object for both dialects.
2. Render the state in `examples/snapshots/src/specimen.tsx`, give pointer
   targets `testID="l0-target"`, and keep the Tab count in `FOCUS_TABS` so the
   `focus` state lands on the intended control in every theme and dialect.
3. Run `snapshot.py update`, review the changed PNGs and role files, then
   commit the goldens, manifest and matrix together.
4. Keep every `.txt` row within its Cell width and keep every role in the
   theme palette; the tool rejects unmapped terminal colors.
