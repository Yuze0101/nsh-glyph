# Snapshot baselines

`examples/snapshots` is the local golden-image and text-frame regression suite
for `nsh-glyph`. Goldens are split into two independent waves, each with its
own `matrix.json` and `manifest.json`:

| Wave | Goldens | Coverage |
|---|---|---|
| L0 | `examples/snapshots/l0/` | The eight core controls across six states: Button, Input, Checkbox, Select, Dialog, Tabs, Table and Toast. |
| L1 | `examples/snapshots/l1/` | 24 components across 36 states: 14 agent-surface exports, enhanced Resizable / DiffView / Composer / Command / ToolCall / Tree / ToggleGroup, and Kbd / Switch / Input controls. |

Every capture is rendered in the GUI at 1200×800 and in the TUI at 120×40
plus an 80×24 narrow frame, in all three themes: ascii light, ascii dark and
monochrome light. The TUI capture also writes a `.cells.json` role file beside
each text frame.

L0 totals: 8 components, 6 distinct state names, 28 applicable TUI states and
36 applicable GUI states, 444 artifacts. L1 totals: 24 components, 36
distinct state names in the matrix, 52 applicable TUI component-state pairs
and 52 applicable GUI pairs, 780 artifacts. These snapshots are optional local
checks, not CI gates.

## L0 matrix

- **Components** (directory names are kebab-case): `button`, `input`,
  `checkbox`, `select`, `dialog`, `tabs`, `table`, `toast`.
- **States**: `default`, `hover`, `focus`, `disabled`, `selected`, `invalid`.
- **Themes**: `light` (ascii light), `dark` (ascii dark), `mono` (monochrome
  light).
- **GUI**: 1200×800 PNG.
- **TUI**: 120×40 Cell text frame, plus an 80×24 narrow frame for layout
  collapse.

The source of truth for applicability is `examples/snapshots/l0/matrix.json`.
A state is either applicable in both dialects, globally n/a with a reason, or
n/a in one dialect with a reason. In L0:

- TUI `hover` is n/a because `Dialect.has_hover()` is false in the terminal.
- Button has no `selected` or `invalid` state.
- Input `selected` is native editor runtime selection, not a field state.
- Dialog has no `selected` or `invalid` state.
- Tabs has no `invalid` state.
- Table has no `focus`, `disabled` or `invalid` state.
- Toast has no `disabled`, `selected` or `invalid` state.

This gives 28 applicable TUI states (84 TUI frames) and 36 applicable GUI
states (108 GUI frames), or 444 artifacts. Applicable states are complete;
n/a entries cannot receive a fabricated file.

## L1 matrix

Each component has its own applicable state names in
`examples/snapshots/l1/matrix.json`; a component-state pair is captured in all
three themes and both dialects (120×40 and 80×24 TUI plus 1200×800 GUI). The
matrix has 24 components and 52 component-state pairs: 156 TUI captures and
156 GUI captures, or 780 artifacts.

| Component | L1 states | Evidence carried by the frames |
|---|---|---|
| `ref-chip` | `default`, `failed`, `removed` | `@path#range`, preview failure `[!]`, plain-text write-back |
| `attachment-strip` | `optimized`, `rejected` | file-kind tiles, optimized before/after sizes, budget rejection reason |
| `queue-list` | `editing`, `collapsed` | editing mark, take-back/delete actions, collapsed count and expand |
| `checklist` | `mixed`, `completed` | `[x]`/`[ ]`/`[!]`, blocked reason, counts, automatic completion collapse |
| `decision-card` | `pending`, `expired` | safe default focus, danger bar, note field, expired state |
| `question-form` | `single`, `answered` | radio/checkbox marks, progress marks, read-only answer read-back |
| `elapsed-timer` | `running`, `timeout` | tabular duration, Braille frame, timeout `[!]` and underline |
| `shimmer-label` | `running`, `failed` | static reduced-motion frame, count, `[ERR]` failure mark |
| `notice-banner` | `info`, `warning`, `danger` | tone symbol + word, actions, collapsible details, wrapping |
| `error-state` | `rate-limit`, `details` | code + tone, retry actions, sanitized expanded details |
| `reconnect-bar` | `reconnecting`, `recovered` | attempt count, cancel/retry actions, recovery confirmation |
| `secret-field` | `masked`, `invalid` | masked saved key, env-var source, retained invalid draft and reason |
| `list-picker` | `default`, `unavailable` | group headings, favorites, meta and badges, disabled reasons |
| `review-file-list` | `default`, `empty` | M/A/D letters, ± counts, reviewed marks, empty state |
| `resizable` | `default`, `collapsed` | matrix grip, step rules, collapsed rail and Expand control; 80×24 stacks below 620px |
| `diff-view` | `review`, `invalid` | scope tabs, reviewed count and marks, Accept/Reject hunk actions, summary strip, parse fallback |
| `composer` | `slots`, `shell`, `invalid` | header/queue/toolbar/ghost/history slots, `! SHELL`, invalid frame and error |
| `command` | `default`, `empty` | `/` trigger, recent/group rows, source badges, detail, footer hints, no-match suggestion |
| `tool-call` | `running`, `error` | `[BG]`, fixed duration, tail preview, truncation note, re-run action, auto-expanded error output |
| `tree` | `files`, `error` | file mode status letters, ± counts, reviewed marks, lazy loading, unreadable folder |
| `toggle-group` | `single`, `disabled` | ink-filled segmented selection, dot, disabled item with visible reason, multiple row |
| `kbd` | `labels`, `symbols` | thin flat text keycaps and symbol keycaps |
| `switch` | `off`, `on`, `disabled` | 3×7 dot-matrix track, 3×3 thumb, on fill, disabled label |
| `input` | `invalid`, `disabled` | hairline input border, destructive invalid frame, muted disabled state |

L1 frames are deterministic by construction: each theme change remounts the
specimen, `ShimmerLabel` and `ReconnectBar` disable animation, timers use
injected values (`nowMs`, `durationMs`) rather than wall-clock prefixes,
`ErrorState` has no countdown or retry pending, `QueueList` has no transient
inserted badge, and no specimen uses a loading shimmer. The L1 capture tests
also open the app with `reducedMotion: true`, so `Checklist` and
`ElapsedTimer` rest on their first Braille frame instead of depending on
capture timing.

## Golden layout

Goldens live at `examples/snapshots/l0/` and `examples/snapshots/l1/`. Each
capture sits at `<component>/<state>/<file>`:

| Theme | TUI 120×40 | TUI 80×24 | GUI |
|---|---|---|---|
| ascii light | `tui.txt`, `tui.cells.json` | `tui.80x24.txt`, `tui.80x24.cells.json` | `gui.png` |
| ascii dark | `dark.tui.txt`, `dark.tui.cells.json` | `dark.tui.80x24.txt`, `dark.tui.80x24.cells.json` | `dark.gui.png` |
| monochrome | `mono.tui.txt`, `mono.tui.cells.json` | `mono.tui.80x24.txt`, `mono.tui.80x24.cells.json` | `mono.gui.png` |

Each wave has a `manifest.json` that records the coordinate, theme-to-file
map, applicability matrix, and the byte size and SHA-256 of every golden. It
contains no timestamps or machine paths. `matrix.json` remains the editable
input; the manifest embeds the resolved matrix. The manifest `summary.states`
counts distinct state names in that wave (6 for L0, 36 for L1).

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
    "card": "#fafaf8",
    "popover": "#ffffff",
    "primary": "#d95d16",
    "primary-foreground": "#ffffff",
    "secondary": "#e6e5e0",
    "secondary-foreground": "#161615",
    "muted": "#ebeae5",
    "muted-foreground": "#696863",
    "accent": "#faece2",
    "accent-foreground": "#9e3f08",
    "destructive": "#c82323",
    "border": "#d4d3cd",
    "input": "#c2c1ba",
    "ring": "#d95d16"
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

## Focus determinism (L0)

Every L0 capture mounts a fresh specimen, including when only the theme
changes: `scenarioTheme()` is a dependency of the specimen render and changes
for each of `light`, `dark` and `mono`. Keyboard focus and transient component
state therefore cannot carry from one frame into the next.

The `focus` state is produced by a fixed number of Tab presses after that
fresh mount (`FOCUS_TABS` in `examples/snapshots/tests/l0.test.tsx`): one for
a single-control specimen, and two for Dialog, where opening auto-focuses
Close and two Tabs reach the primary Archive action. A `focus` capture must
land on the same control in `light`, `dark` and `mono`, in both TUI and GUI.
Roving groups such as Tabs land on their selected entry tab, which is the
list's intended keyboard-focus stop.

## Checking and updating

```sh
# Run both waves and verify every golden, manifest hash and n/a entry.
python3 examples/snapshots/tools/snapshot.py check

# Limit a run to one wave or one dialect while iterating.
python3 examples/snapshots/tools/snapshot.py check --wave l0
python3 examples/snapshots/tools/snapshot.py check --wave l1
python3 examples/snapshots/tools/snapshot.py check --wave l1 --targets tui

# Capture and rewrite one wave. Refused when CI is set.
python3 examples/snapshots/tools/snapshot.py update --wave l1

# Re-check already captured raw frames without running NSH again.
python3 examples/snapshots/tools/snapshot.py check --no-run
```

Raw captures and GUI diff images are written under `examples/snapshots/.out/`
(namespaced by wave), which is ignored by git. `check` stops at the first
difference and prints the golden path, the line number, and the expected and
actual line. A GUI mismatch prints the first differing pixel and total pixel
count, and writes a diff image to
`examples/snapshots/.out/diffs/<wave>/<component>/<state>/<file>.png`.

`update` is refused when `CI` or `GITHUB_ACTIONS` is set, and needs both
`tui,gui` targets. The L0 and L1 snapshots are optional local checks; they are
not CI gates. See [DESIGN.md](DESIGN.md) for the gallery-first acceptance
rule.

## Adding a capture

1. Add the state to the wave's `matrix.json` with an applicability reason or
   an empty object for both dialects.
2. Render the state in the wave's specimen file
   (`examples/snapshots/src/specimen.tsx` for L0,
   `examples/snapshots/src/l1-specimen.tsx` for L1). Use deterministic inputs
   and disable timers or animations that would vary between runs.
3. Run `snapshot.py update --wave <wave>`, review the changed PNGs and role
   files, then commit the goldens, manifest and matrix together.
4. Keep every `.txt` row within its Cell width and keep every role in the
   theme palette; the tool rejects unmapped terminal colors.
