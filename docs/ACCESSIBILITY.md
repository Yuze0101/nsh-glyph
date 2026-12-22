# Accessibility contract

`nsh-glyph` is a visual layer over NSH's native semantics. A component may
change its glyphs, borders and density, but it must not replace the platform's
roles, focus movement, dismissal or value reporting.

## Component rules

- Every interactive control has a plain-language accessible name. ASCII
  prefixes such as `>`, `[x]`, `[!]` and `[v]` never replace that name.
- Decorative rules, grids, dither and cursor glyphs are hidden from assistive
  technology.
- Disabled, invalid, busy, selected, pressed and expanded states are exposed
  through `AccessibilityState`, not color alone.
- Focus is visible in grayscale. Controls use a rectangular focus ring or
  reverse video, and custom controls must be keyboard reachable.
- Overlays delegate focus containment, Escape dismissal and focus restoration
  to `nsh/base`.
- `NavigationMenu` and `Menubar` use toolbar roving: one tab stop, arrow-key
  movement between triggers, expanded state on the active trigger, and Escape
  returning focus to it.
- `Toaster` keeps every toast's title and description on the native toast root;
  the close control and action are named buttons, and the stack cancels the
  newest toast with Escape.
- `Chart` exposes the `nsh_base::Plot` image role and label; its legend has a
  list role and the tooltip content mirrors the hovered row as text.
- `Stat` renders its label, value, unit and note as plain readable text in one
  figure; a decorative tone is never the only signal.
- `Select`, `Popover` and the modal families put the expanded state and
  has-popup state on their `Trigger` parts, and keep focus containment and
  dismissal in `nsh/base`. Dialogs are named by their `DialogTitle` (or
  `AlertDialogTitle`).
- `Trace` marks a failed step with the destructive role and `[!]`; a running
  step streams its title with a blinking cursor. The chevron that opens its
  detail is decorative.
- `DataTable`, `Terminal` and the native application menu bar preserve the
  focus, selection, keyboard and ref semantics of their `nsh/base`
  counterparts.
- Motion is optional and frame-based. Stepped indicators, hard-cut cursors,
  type-on titles and gallery labs consult the reduced-motion setting in their
  schedulers, freeze on a resting frame and create no timer; no state depends
  on an animation completing.
- Small visual controls may keep a compact appearance, but interactive hit
  areas must meet the target platform's touch guidance where touch is used.

## Showcase rules

- Each component page has Preview, Usage and API views.
- API tables are generated from `examples/gallery/.nsh/types/nsh-glyph.d.ts`;
  the Rust declarations remain the source of truth.
- Component and section titles expose header roles and levels.
- The mobile navigation opens in a dialog, closes after choosing a
  destination and returns focus to its trigger.
- Navigation links and destinations are addressable so browser history,
  reload and assistive technology all see the same route.

## NSH integration notes

- `DataTable` sorting indicators provided by `nsh/base` use Unicode chevrons.
- Plot marks and axes use native NSH semantics; first-party chrome around them
  remains printable ASCII.
- Feature-gated document editors inherit the accessibility contract of their
  `nsh/base` implementation.
