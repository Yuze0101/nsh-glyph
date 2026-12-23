# Design contract

This document is the visual and interaction source of truth for the nsh-glyph
library. Update it before changing a shared rule or component convention.

The visual direction is **Brutalist terminal** with the matte-instrument rules
below: monochrome instrument surfaces, one signal-orange accent, sparse ASCII
and dense information. The dot-code design rules live in
[docs/DESIGN.md](docs/DESIGN.md); where that document refines the contract for
dot-code surfaces and the shared components they use, it takes precedence for
those components.

## Thesis

**An ASCII, Unicode and matrix-dot machine UI.**

The library should feel like a precision hardware instrument and terminal:
legible, tactile, slightly low-resolution, and comfortable to use for real work.
It is not a skin that puts decorative glyphs around generic widgets. Three
layers work together with clear roles:

- **Unicode (box drawing, block elements, geometric symbols)** carries
  structure, precision icons, frames, corner brackets and shade textures.
- **Matrix Dot (Braille `U+2800–U+28FF`, LED / flip-dot arrays, 5x7 dot
  digits)** carries visual focus, live waveforms, high-density glyphs,
  segmented pixel meters and stepped frame motion—built on clean matte
  hardware panels inspired by Braun industrial instruments and Nothing
  dot-matrix displays, without heavy black wireframe cages.
- **ASCII** carries machine voice: prompts (`> RUN_`), status codes (`[OK]`,
  `[ERR]`), shortcuts and command-line copy.

## Visual grammar

| Element | Rule |
|---|---|
| Pixel unit | 2 points |
| Layout grid | 4 points |
| Corners | Square by default; optional corner-bracket (`⌜ ⌝ ⌞ ⌟`) or Unicode box frames |
| Surfaces | Matte stepped hardware planes (`background` canvas, `card` panel, `secondary` recessed well) |
| Borders | Quiet 1px hairlines for primary dividers, inputs and dividers; 2px single-edge rules only for live focus or active signal accents. Product workbench panes, status rows, queues and gate areas stay frameless and use surface value plus spacing instead. |
| Type | System monospace first; uppercase for control chrome and micro-labels, sentence case for content |
| Body type | New component body copy is 13px; 12px fallback is rejected because the fallback face clips the uppercase `T` crossbar |
| Meta type | 11 points at the smallest; eyebrows, group labels and shortcuts never shrink below it |
| Contrast | Matte stone-aluminum (light) and matte carbon (dark) with a single restrained signal-orange accent |
| Shadows | None or hard flat surface stepping; no soft blurred elevation |
| Icons | Pixelarticons via `PixelIcon`; Unicode and ASCII remain for structure and data marks, never mixed with smooth line icons |
| Decoration | Braille matrices, LED dot arrays, dither (`░▒▓█`) and rules are first-class expressive surfaces |

Hierarchy comes from matte surface stepping, quiet 1-point hairlines and
dot-matrix focal typography rather than heavy black wireframe cages. A single
signal accent marks active state, primary focus and live telemetry. A ghost
control rests on a dashed quiet frame instead of vanishing, so it still reads
as a control beside neighbouring panels.

## Character & matrix-dot rules

First-party glyphs embrace **Unicode + Matrix Dot + ASCII** together, with an
ASCII fallback where strict 7-bit portability is requested:

- **Unicode structure & chrome**: box drawing (`┌─┐ │ └─┘`, `╔═╗`, `┏━┓`),
  corner brackets (`⌜ ⌝ ⌞ ⌟`), rules (`─`, `═`, `┄`), and shade blocks
  (`░`, `▒`, `▓`, `█`, `▏▎▍▌▋▊▉`).
- **Unicode symbols**: geometric & precision marks (`▸`, `▾`, `◆`, `◇`, `●`,
  `○`, `◉`, `✓`, `✕`, `⚠`, `⌘`, `⏎`, `↗`).
- **Matrix Dot**: Braille 2x4 dot cells (`⠁⠃⠇⠏⠟⠿⡿⣿`, `⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏`) for
  high-density graphics, waveforms and spinners; lit/unlit LED & flip-dot grids
  and 5x7 dot-matrix numerals for focal readouts.
- **ASCII machine voice**: `> RUN_`, `[OK]`, `[ERR]`, `:: SECTION`, `// note`.

Glyphs cannot be the only label for an interactive control. Every symbol gets a
plain-language accessibility label. Decorative art and dot matrices are hidden
from assistive technology and do not enter the reading order.

## Type and rhythm

- Use a monospace family for all component text.
- Uppercase is chrome, the machine's own voice. It is reserved for control
  labels (buttons, tabs, badges, toggles, keycaps), field labels, micro-labels
  of 12 characters or fewer, `::` frame and panel headers, and ASCII glyph
  chrome such as prompts, meters, cursors and status prefixes.
- Content is sentence case: navigation, headings, titles, table headers, menu
  items, disclosure triggers, chat text and field content. Capitals are not
  emphasis — when everything shouts, nothing is emphasised, and uppercase
  monospace at 11 points is the least readable form of the typeface.
- Form option labels (checkbox, radio, switch) are content and use sentence
  case; toolbar labels (buttons, tabs, toggles, badges, keycaps) stay
  uppercase. A menu trigger and a selected value render the label as written,
  never upper-cased by the component.
- Tracking follows the label. Wide tracking exists only to open up short
  capitals, so it stays with uppercase chrome and never rides on sentence case
  content or paragraphs.
- Meta text — eyebrows, group labels, shortcuts, timestamps and state dots —
  is 11 points at the smallest. Meta text is raised to that floor instead of
  body copy or control labels being enlarged.
- New component body copy is 13px. Do not use a 12px component-body fallback:
  the fallback face clips the uppercase `T` crossbar. Larger product prose may
  still use 14px.
- Glyph art (dot matrices, ASCII diagrams, texture grids) is not meta text and
  keeps the size its cell pitch requires.
- The pixel grid controls insets and gaps, not font rendering. Text remains
  native and selectable; the library does not rasterize labels into images.
- Prefer 4, 8, 12, 16, 24 and 32 point spacing steps.

## Color

The default palette is intentionally narrow:

- `background`: paper or terminal black;
- `foreground`: ink or phosphor white;
- `primary`: one signal orange used sparingly for active work, focus, primary
  actions and the success/warning state family;
- `destructive`: danger and error, never decoration.

Each token has one job, taken from NSH's semantic vocabulary:

- `input` marks text-entry and selection controls: fields, textareas,
  one-time-code cells, pickers and the select, combobox and date triggers. A
  control that accepts input reads differently from a frame that only contains
  it, and focus and invalid states override the border explicitly. `input`
  clears 3:1 against `background` and `card`; a field placed on `muted` or
  `secondary` overrides its border because those surfaces dilute it below 3:1.
- `popover` and `popover-foreground` carry floating surfaces: dropdown, context,
  menubar, navigation, application and submenu content, the select and combobox
  panels, the command palette, tooltips and pickers. Modal page surfaces —
  dialog, alert dialog, sheet and drawer — keep `background`, because they
  replace the page instead of floating above it.
- `secondary` and `secondary-foreground` mark a secondary action, such as the
  secondary button and badge. `muted` is a quiet surface, not an action.
- `accent` and `accent-foreground` mark hover and selected surfaces and carry
  the readable orange text role (design alias `signal-ink`) on neutral
  surfaces. They are not decorative emphasis text.
- `sidebar-*` tokens stay inside a sidebar.

Selection and focus should be unmistakable in grayscale. Color is an
enhancement, not the only state signal.

The accent is a line and a state. A large surface — a frame, a panel, a
header — keeps the paper background and marks itself with a primary rule or
border, so the accent says "this surface is live" instead of painting an area.
At control size the fill is the signal: dots, bars, thumbs, selected cells and
badges may use a primary fill, because a border cannot mark an 8-point state.
Fills stay out of page and panel surfaces, and remain reserved for reverse
video and for destructive states outside those controls.

Bright accent colors are borders, rules and decoration. Text and icons that
must stay readable use `foreground` or `accent-foreground` (alias
`signal-ink`). Use `primary-foreground` (alias `on-signal`) only on top of a
primary fill; a bright accent is not used as small text on the page
background.

Semantic roles stay narrow. Success and warning both use `primary` and are
distinguished by `[OK]` / `[~]` glyphs and status words, not by color alone.
Info uses foreground ink; danger uses destructive red. Warning never uses an
ink-only tone.

## Interaction

- State changes are hard cuts. Hover, press, focus, selection and open or
  closed chrome snap to their next matte surface or reverse video; do not add
  CSS transitions to controls. Hover may invert foreground and background, but
  must not depend on subtle color shifts.
- Press feedback is immediate: a one-pixel sink, a hard inversion or a glyph
  change. No springy scaling.
- Focus uses a visible rectangular ring or a reverse-video outline.
- Disabled controls remain readable and lose interaction without becoming
  nearly invisible.
- Dialogs fade in with NSH's default fade; popovers, menus and tooltips
  appear at once at their final size instead of sliding or scaling. Native
  sheets, drawers, toasts and platform-modelled reveals keep their platform
  motion, which already honors reduced motion. Content never cross-fades.

## Motion

Motion is a hardware instrument, not a web page: stepped frames, hard cuts and
physical metaphors. State keys land at once, busy and live surfaces advance on
a frame clock, cursors blink on a slower clock and idle indicators breathe on
a slow heartbeat. Nothing interpolates: no easing, no opacity pulse, no
springs or bounce, no blurred elevation, no smooth rotation or morphing, and
no looping decoration on content.

### Clocks

| Clock | Interval | Used for |
|---|---|---|
| Lattice | 45 ms (1 tick) | Cell state, afterglow release (5 ticks), waves (cells/tick) |
| Frame | 90 ms (2 ticks) | Braille spinners, 5×5 LED orbit/flip/dither, refresh indicator, stepped timers and labels |
| Scan | 90 ms (2 ticks) | Indeterminate LED meter passes and scan patterns |
| Wave | 135 ms (3 ticks) | 5×5 LED wave frames |
| Blink | 540 ms (12 ticks) | Hard-cut cursor, running trace rows, `Skeleton` density steps, copy receipt hold (three blink periods) |
| Standby | 1.395 s on / 2.115 s off (31 / 47 ticks) | A slow idle heartbeat, at most one per page |

Every clock is a whole number of lattice ticks; a unit test checks the
divisibility and stepped cadence. The clocks live in the motion foundation
(`src/ui/foundation/motion/`), not in component strings. Components must not
use Tailwind animation or transition utilities; a unit test in
`src/ui/foundation/motion/mod.rs` rejects a forbidden list including
`animate-pulse`, `animate-spin`, `transition-colors` and `duration-*` across
`src/ui` (toast's platform transition and swipe `transition-none` are the
documented exception). Each component also keeps an
`every_class_is_known_to_nsh` test for its classes.

### Vocabulary

- **Hard-cut cursor**: toggle a terminal block (`█`, `▄`, `⣿`, `_`, `▏`, `#`)
  on the blink clock; never fade it.
- **Stepped busy indicators**: 10-frame Braille (`⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏`), 5×5 LED
  frames (orbit, scan, wave, flip, dither, blink), ASCII fallback, segmented
  LED scan and the stepped loading placeholder.
- **Mechanical detents**: tabs, toggles, checkboxes, radios and switches
  change state in one frame or step through fixed bloom and detent frames, then
  settle immediately.
- **Finite reveals**: scanline row-by-row refresh, type-on labels, flip-dot
  wave, dither reveal and printed receipts are triggered by an event, run on
  a frame clock and settle. They belong to terminal, boot, log and status
  surfaces.
- **Live data**: LED dot readouts, segmented LED bars with an afterglow ghost,
  the afterglow ladder (`hot` / `ink` / `shade` / `rest`) and standby
  heartbeats.
- **Loops**: at most one looping indicator per region; busy and live loops
  keep a stable lit-cell density from frame to frame.

### Reduced motion

Reduced motion freezes every indicator on its resting frame and creates no
timer. Frame schedulers consult the platform setting directly, not only CSS
classes, and no state depends on an animation completing. The gallery Motion
page follows the same rule: every lab settles immediately and renders its
resting frame. An L1 static frame is accepted as the resting-frame artifact;
motion behavior itself is covered by the gallery Motion page and motion tests.

## Style foundation

`src/ui/foundation/style.rs` is the single home for design-token classes.
Components do not write raw color, typography, focus, disabled, hover or
radius classes; they compose the named roles from that module.

- **Static class lists** use the compile-time `sx!` composer, which expands
  role idents (`mono`, `body`, `meta`, `ink`, `card_bg`, `line`, `focus_ring`,
  `disabled_none`, `square` and the rest of the vocabulary) together with
  layout literals into one `&'static str`. Runtime lists join the exported
  role constants with `cn`.
- **One role per decision.** Typography roles hold the 13px body size and the
  11px meta floor; surface roles hold the matte token steps; state roles pair
  hover, focus, disabled and selection backgrounds with their readable text
  color; `square` holds `rounded-none`; `display` holds the `font-display`
  token so the dot face is never named as a literal family.
- **Tests enforce the boundary.** `style.rs` checks every role against NSH's
  Tailwind parser with the library's default theme. Source tests reject raw
  design tokens, sub-11px and 12px text (glyph-pitch classes stay exempt),
  non-square radii, elevation, literal colors and literal font families
  outside `style.rs`, and the contrast test expands `sx!` groups before
  checking state background/text pairs.
- **Adding a role.** Define its classes once in `style.rs` and add it to the
  role table; then use the role ident in components. A new shared visual
  decision never starts as an inline component string.

## Component layers

1. **Foundation**: tokens, the shared style vocabulary (`style.rs`), spacing,
   typography, ASCII glyphs, focus and press behavior, motion guards.
2. **Primitives**: `AsciiFrame`, `AsciiRule`, `PixelGrid`, `DitherSurface`,
   `Cursor`, `PixelIcon`, `FileIcon`, `StatusLine`.
3. **Controls**: Button (including its icon-only `icon_button` form), Badge,
   Checkbox, Radio, Switch, Input, Textarea, Select, Slider, Tabs.
4. **Surfaces**: Card, Table, Dialog, Menu, Tooltip, Toast, Command palette.
5. **Recipes**: terminal window, boot sequence, log viewer, process table,
   status dashboard; built only from primitives and controls, not one-off
   visual hacks.

## Media contract (GUI pixel / terminal Cell)

One Rust implementation renders on every NSH target. Components choose their
presentation dialect through `Dialect::current()` capabilities
(`src/ui/foundation/dialect.rs`), never by naming a platform or checking the
environment directly. TSX app screens may read `platform.idiom === "terminal"`
for screen-level layout, as the gallery does.

Guaranteed on every medium: `nsh/base` behavior and keyboard/pointer parity,
roles and labels, accessible state and reading order, semantic theme tokens,
a complete resting frame under reduced motion.

GUI-only decoration the terminal painter may drop: fills, rings, outlines,
shadows, opacity, soft gradients, blur, non-translation transforms and
sub-Cell pixel sizes. Pixel LED views are therefore never the only carrier:
in the terminal, `DotMatrix`/`DotDigits` LED modes become 2×4 Braille text,
`PixelMotion` and `Spinner` become Braille frames, `Skeleton` fills rows from
the Cell grid, and controls that `nsh/base` has terminal forms for use its
glyphs (`[✓]`, `[●]`, `━─`, `│`) instead of app-drawn pixel parts. The full
mapping and preview/test commands are in [docs/TUI.md](docs/TUI.md).

## API principles

- Preserve NSH's names and behavior where `nsh/base` already provides them.
- Rust and TSX share one implementation through `nshm`.
- Props describe state and modes; visual choices are tokens or classes.
- Every public prop, event and variant is documented.
- Components accept app-level classes/styles last, as NSH elements do.
- Unknown Tailwind classes are test failures, not silent runtime drops.

## Acceptance and CI

- The gallery is the primary UI acceptance surface. Review live component
  pages, state matrices, theme switching and interaction instead of collecting
  a per-component screenshot packet.
- CI keeps Rust formatting (`cargo fmt --all --check`), clippy, tests and
  `cargo package --locked --no-verify` plus `nsh check` for the gallery and
  blocks examples. Do not add L0/L1 snapshot matrices or large UI test suites
  to CI.
- L0/L1 goldens live under `examples/snapshots/` for optional local checks
  (`python3 examples/snapshots/tools/snapshot.py check`). They are not a CI
  gate, and new components do not require a new L0/L1 matrix.
- Theme inconsistency, fake controls and states carried by color alone are
  rejection conditions. The complete dot-code rule set is in
  [docs/DESIGN.md](docs/DESIGN.md).

