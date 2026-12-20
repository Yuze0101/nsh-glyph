# Dot-code UI design baseline — v1.1

**Status:** definitive baseline for dot-code and for the nsh-glyph components
used to build its agent surfaces. Confirmed on 2026-12-20.

**Scope:** dot-code on TUI and desktop, with mobile as a later target, and the
shared nsh-glyph components and tokens those surfaces consume.

This baseline records the owner-confirmed v1.1 execution rules. It merges the
final design decisions with the v0.4 interaction prototype and calls out every
later correction so older drafts cannot be mistaken for live requirements.
The general component-library contract remains [DESIGN.md](../DESIGN.md). Where
an explicit v1.1 rule below refines that contract, the v1.1 rule wins for
dot-code surfaces and for the shared components they use.

## Source references

- [`dot-code · UI 设计定稿（DESIGN）`](http://127.0.0.1:3425/a/3taz4a6qmkkysowfhanr3m7ii4/):
  the v1.0 decision record plus the v1.1/v1.2 owner revisions.
- [`dot-code · 交互原型 v0.4`](http://127.0.0.1:3425/a/kwksumsuqmkkbxnvisxc6gzg5q/):
  the interaction, responsive-layout and settings-window reference.
- [`《归属》 component ownership study`](http://127.0.0.1:3425/a/xiwyyd4juqkrhrw72zfap7u2aq/):
  the three-question library/project boundary and the 106-item allocation.
- [`《零件清单》 component-gap study`](http://127.0.0.1:3425/a/tm5kgjzbvwdhjh5uw2zy7tipz4/):
  the component gaps and interaction reference.
- [`《工作台解剖》 workbench study`](http://127.0.0.1:3425/a/2lzvvy53vab5z6vxdsd5tmlfga/):
  the five-column workbench and state-machine reference.

The `127.0.0.1:3425` pages are temporary local artifacts published while the
baseline was reviewed. They are provenance links, not runtime or build
dependencies, and may be unavailable on another machine.

## 1. Non-negotiable principles

| # | Principle | Review test |
|---|---|---|
| P1 | **Matte instrument.** Square corners, no shadows, glass or glow; three surface steps (`background` → `card` → `secondary`); 1px lines only where they divide real structure. | A rounded card or soft shadow fails review. |
| P2 | **One signal orange.** `primary` is the single signal hue for active work, focus and primary action, the current session, the user-message edge, and success or warning state indication. | Orange used as decoration or ordinary text fails review. |
| P3 | **Dot matrix is for readings.** Doto and `DotDigits` are limited to numerals and English display headings at 15px or larger. | Doto in body copy, buttons or menus fails review. |
| P4 | **Machine voice.** Use `>` prompts, `[OK]`, `[ERR]`, `[~]`, `[i]`, `:: SECTION`, and dividers such as `─ TURN CANCELLED ─` for status and grouping. | Decorative ASCII art in the workspace fails review. |
| P5 | **Glyph is the only source of visual truth.** Color, corners, spacing, icons and dot type come from nsh-glyph theme tokens and components. | Bare hex values or product-side `if terminal` branches fail review. |
| P6 | **TUI targets modern Ghostty.** True color and the `ascii-light`, `ascii-dark` and `monochrome` themes are all first-class. | A missing TUI dark theme or a skipped color role fails review. |
| P7 | **Keyboard first.** Every action has a key path. Inside a text field, intercept only Enter, Ctrl+Enter, Shift+Enter, Esc and Up when empty. | A pointer-only action fails review. |
| P8 | **Readable by default.** Meta text is at least 11px; new component body copy is 13px; Chinese text uses 1.7 line height and falls back to Noto Sans SC. Contrast is measured, not assumed. | A 12px component-body fallback or unreadable contrast fails review. |
| P9 | **Hard cuts on a 45ms lattice.** No CSS transitions or interpolation: changes hit at once on the 45ms lattice tick, then cool for 5 ticks through accent → ink → shade → rest; the accent marks only the wavefront (a settled surface never wears it), and dot density (quarter, half, three-quarter or full), never opacity, carries scrims, placeholders and reveals. Nothing slides, scales or reflows: a thumb steps through its detents and only the `Slider` thumb or a dragged surface follows the pointer; Bloom grows Checkbox NONE→SEED→CROSS→FULL, Radio NONE→SEED→CROSS and Switch 3×7 + 3×3 (on 1→2→4, off 2→1→0); Tabs ink a 6-cell rule two cells per tick. Stepped busy frames advance every 90ms (2 ticks), blink is 540ms, at most one looping indicator sits per region, and reduced motion renders a static resting frame. | Hover fade or tweened indicator fails review. |
| P10 | **Narrow screens collapse; they do not get a second skeleton.** At 768–1200px the inspection pane becomes an overlay. Below 768px the left and right panes become mutually exclusive full-height drawers. | A separate mobile information architecture fails review. |

The 13px component-body rule in P8 supersedes the earlier broad 14px target
for nsh-glyph components. Larger product prose may still use 14px.

## 2. Token contract

The light (`paper`) and dark (`carbon`) values come from
`src/theme/themes/ascii/theme.json`. The monochrome theme maps the same roles
to its black-and-white palette. Components name these theme tokens, never
literal colors.

The parenthetical names are design aliases used in prose, not extra Tailwind
classes or theme keys.

| Theme token (design alias) | Light | Dark | Job |
|---|---|---|---|
| `background` (`bg`) | `#f1f0ec` | `#0c0c0d` | Paper or carbon canvas |
| `card` | `#fafaf8` | `#141416` | Raised panel or card surface |
| `secondary` (`recessed`) | `#e6e5e0` | `#1e1e22` | Wells and selected backgrounds |
| `foreground` (`ink`) | `#161615` | `#f1f0ec` | Primary text and neutral information |
| `muted-foreground` | `#696863` | `#8e8e93` | Secondary text and metadata |
| `border` (`line`) | `#d4d3cd` | `#2a2a2f` | 1px structural dividers |
| `input` (`line-strong`) | `#c2c1ba` | `#38383f` | Text-entry and selection control borders |
| `primary` (`signal`) | `#d95d16` | `#ff7a1a` | The single signal orange |
| `ring` | `#d95d16` | `#ff7a1a` | Focus ring |
| `accent-foreground` (`signal-ink`) | `#9e3f08` | `#ff9f5a` | Readable orange text role |
| `primary-foreground` (`on-signal`) | `#ffffff` | `#120900` | Text placed on a primary fill |
| `destructive` (`danger`) | `#c82323` | `#ff453a` | Failure and dangerous actions |

### Semantic mapping

| Semantic role | Visual mapping | Required non-color cue |
|---|---|---|
| running / active | `primary` | State dot, live label or progress mark |
| focus / primary action | `primary` | Focus ring or explicit action label |
| success | `primary` | `[OK]` plus a status word |
| warning | `primary` | `[~]` plus a status word |
| info | `foreground` | `[i]` plus a status word |
| danger / error | `destructive` | `[!]` or `[ERR]` plus a status word |

Success and warning intentionally share the one signal orange. The v1.1 rule
supersedes the earlier separate green `ok` mapping and the earlier ink-only
warning treatment: warning must not use an ink-only tone, and success must not
introduce a second success hue. Symbols and words keep the states distinct in
grayscale.

No component writes hex values, platform checks or one-off icon sets. Use
semantic tokens and named library roles so the ascii-light, ascii-dark and
monochrome themes stay consistent.

## 3. Type and density

- New nsh-glyph component body copy is **13px**. Do not fall back to 12px:
  the fallback face clips the crossbar of an uppercase `T`.
- Meta text, eyebrows, shortcuts and timestamps have an **11px** floor.
- The `font-mono` stack is
  `"JetBrains Mono", "JetBrainsMono Nerd Font", Menlo, Consolas, "SF Mono", "Noto Sans Mono CJK SC", "PingFang SC", "Microsoft YaHei", "Liberation Mono", monospace`.
  The `font-display` stack is
  `"Doto", "JetBrains Mono", "JetBrainsMono Nerd Font", Menlo, Consolas, "SF Mono", "Noto Sans Mono CJK SC", "PingFang SC", "Microsoft YaHei", monospace`.
  On Linux, JetBrains Mono carries Latin glyphs and Noto Sans Mono CJK SC
  carries monospaced CJK; macOS prefers Menlo and PingFang SC, and Windows
  prefers Consolas and Microsoft YaHei.
- Chinese text uses **1.7** line height and prefers Noto Sans Mono CJK SC, the
  monospaced CJK face, before any system sans fallback. Linux must not fall
  back to Liberation Mono (which has no Chinese glyphs) followed by a
  proportional CJK face.
- Use bundled Doto or `DotDigits` only for dot-matrix numerals and English
  display headings at 15px or larger. JetBrains Mono carries data and labels.
  Body copy, buttons and menus never use the dot face.
- Square corners, 1px keycap and input hairlines, and flat surfaces are the
  default. Density comes from spacing and surface stepping, not from adding
  boxes.

## 4. Ownership: thin library, thick project

Every component gap passes three questions in order:

1. **Data:** Do the props contain product nouns such as `model`, `session`,
   `checkpoint`, `approval` or `risk_flag`? If yes, it is a project component.
2. **State:** Does it own product state, or only present state and local
   interaction such as open, focus, selection and scrolling? Presentation and
   local interaction belong in the library.
3. **Noun test:** Would the component still make sense in a notes app, mail
   client or database tool? If yes, it belongs in the library.

If all three questions pass, it enters nsh-glyph. A new mode of an existing
component is merged into that component rather than exported as a new name.
Otherwise it stays in dot-code's project layer.

The ownership study allocates 106 items:

- 38 new nsh-glyph exports: 14 P0, 16 P1 and 8 P2;
- 25 nsh-glyph enhancements or in-place merges: 12 P0, 10 P1 and 3 P2;
- 43 dot-code project components: 13 P0, 21 P1 and 9 P2.

### Boundary guardrails

- Library props never contain dot-code business nouns.
- Project components import library components; they never flow back into the
  library. The same composition must occur at least three times and still make
  sense without business nouns before it can be nominated for promotion.
  `ApprovalCard` → `DecisionCard` is the approved example.
- Typography, dialect and keyboard behavior belong to the library. A project
  component decides when something appears, which data it receives and what an
  action does; it does not write platform branches or literal colors.
- A library component keeps a complete meaning in both GUI and TUI dialects.
  Project-level flow behavior is verified in its own flow tests rather than
  claiming visual coverage from the library.

## 5. Five-column workbench

Each region answers one question, and an object lives in only one region.
References are chips or links, never duplicated content.

| Region | Question | Content and behavior |
|---|---|---|
| ① RAIL navigation | Which thing am I working on? | New conversation, search, pinned items, project → session tree with branch/state dots, and activity row. Left side; collapsible and resizable; activity stays at the bottom. |
| ② STAGE | How is this task progressing? | One chronological stream: user messages, work turns, output, answers, cancel/error dividers and empty state. Center; the only main scroll focus. |
| ③ PANEL inspection | What changed, and can I accept it? | Changes (files, viewed state, diffs, undo turn), Files and Git sections. Right side; collapsible/resizable; count appears only when there are changes. |
| ④ DOCK composer | What do I say next? | Composer, queue chips above the input, send/stop/retry, branch and model chips, and only the key hints useful in the current state. Anchored to the bottom. |
| ⑤ TERMINAL | How do I run something myself? | Independent PTY and tabs, pulled up from the stage with Ctrl+J. Output is never fed back into the model automatically. Collapsed by default. |

Settings, model/connection dialogs, session and project details, and
confirmation dialogs are global modal layers, not a sixth region. The status
bar contains read-only title, context, cost and state; a model reading can
open the shared model dialog.

### Regional discipline

- **A1 — one home per object.** Diffs live only in inspection. A stage tool
  step keeps a one-line summary and a “view” entry that opens the right pane.
  The inspection pane never contains transcript prose.
- **A2 — dialogs are global layers.** Closing a dialog returns to the region
  that opened it.
- **A3 — readings in the status bar, actions in the composer.** Do not turn a
  readout into an unrelated action button.
- **A4 — orange marks what is happening now.** Only the running-state dot may
  pulse; every other state is static.
- **A5 — narrow layouts collapse the same skeleton.** At 768–1200px the right
  pane overlays and the left pane yields. Below 768px the left and right panes
  become mutually exclusive full-height drawers.

## 6. Conversation and visual revisions

The v1.1 revision is authoritative where it differs from older drafts:

- **Single-column transcript.** User messages align right in a bubble with a
  maximum width of 72%, a quiet surface and a very light border. Assistant work
  turns and answers align left, including steps, output, answer and feedback
  icons. The v0.2 two-column “left user / right work” layout is obsolete.
- **Remove outer frames.** The status bar, navigation rail, queue, checklist
  and approval/question areas do not get outer cards or nested frames.
  Structural 1px dividers and the composer outline/focus ring are the
  exceptions. Hierarchy comes from surface value and whitespace.
- **Icons before words.** Use Pixelarticons 24×24 through `PixelIcon` wherever
  an icon is unambiguous: search, model, branch, terminal, file, viewed, undo,
  retry, settings and jump-to-bottom. Every icon has an accessible label.
  Text is reserved for necessary key hints and status words.
- **Readings and controls replace prose.** Context and cost use dot-matrix
  readouts; state uses a dot plus a short word; selection uses `[✓]` / `[ ]`;
  queue actions use `↑` retrieve and `×`; progress uses `1/3`.
- **No persistent jump-to-bottom control.** It appears only after the user has
  left the bottom of the transcript.

## 7. State machine and main flow

At most one state is active for a session. The status bar, rail state dot and
composer action all derive from that same state.

| State | Meaning | UI |
|---|---|---|
| `DRAFT` | A project is selected but the session has not started. | Composer is enabled; no running state. |
| `RUNNING` | The model or tools are working. | Orange live dot, CANCEL available, work turn visible. |
| `WAITING` | A run is blocked on an approval or question from the user. | Neutral `WAITING`; the composer yields to a project gate such as `DecisionCard` or `QuestionForm`; Enter must not accidentally submit a new task. |
| `CANCELLING` | Stop was requested and the host is confirming it. | Action reads `CANCELLING` and is disabled until acknowledged. |
| `IDLE` | The previous turn has ended. | A new message can be written and inspection remains available. |
| `ERROR` | The turn ended with an error. | Error color, RETRY available, expandable error details. |
| `PAUSED` | A background session is running while the user is elsewhere. | Rail dot and activity count show background work; returning restores `RUNNING`. |

```
DRAFT —send→ RUNNING
RUNNING —approval/question request→ WAITING
WAITING —allow/deny/answer→ RUNNING
WAITING —cancel/expire→ IDLE or ERROR
RUNNING —Esc/CANCEL→ CANCELLING → IDLE
RUNNING —Enter during work→ RUNNING (append to current turn)
RUNNING —Ctrl+Enter→ queue chip → sent when this turn ends
RUNNING —nonzero exit/stream loss→ ERROR
ERROR —RETRY or new message→ RUNNING
RUNNING —leave session→ PAUSED → RUNNING on return
```

Constraints:

- Only one `RUNNING` session is allowed per project. Dots and counts describe
  sessions that changed while away; the open session is not counted as an
  activity inbox item.
- `WAITING` is shown only after the run loop really emits an approval or
  question event and waits for its result. Do not expose a convincing but
  unwired approval surface.
- Unavailable actions stay visible, disabled, and explain why. Examples include
  unavailable manual compaction, retry and partial-turn revert.

The primary path is: select a project and open a draft; send a task; watch the
work turn while using correction, queue and cancel; inspect the changes and
mark files viewed; then commit from Git or leave the session archived. A
session title is generated from the first message after it is sent and remains
editable. Archiving or deleting a session never touches project files.

## 8. Keyboard contract

| Key | Idle | Working |
|---|---|---|
| Enter | Send | Append a correction to the current turn |
| Ctrl+Enter | Queue the next turn | Queue the next turn; it sends automatically when the current turn ends and can be retrieved |
| Esc | Return focus to the composer without closing dialogs | Stop/cancel the run → `CANCELLING` |
| Shift+Enter | New line | New line |
| Up when input is empty | Retrieve the newest queued message, otherwise the previous sent message | Same |

Until the host supports in-stream correction, Enter during work uses the queue
path and the queue chip states that the message will be sent after this turn.
When the host is ready, Enter switches to correction without shipping two
different interfaces.

Navigation shortcuts:

- `Ctrl+K` command/search palette; `/` filters the rail when input is not
  focused; `Ctrl+N` new conversation.
- `Ctrl+1–9` switches projects; `Ctrl+Shift+[` / `]` moves between sessions;
  `Ctrl+Alt+A` jumps to the next session needing attention.
- `Ctrl+B` toggles the rail; `Ctrl+Shift+E` opens inspection on Changes;
  `Ctrl+J` toggles the terminal drawer and ``Ctrl+` `` opens a terminal tab.
- `Ctrl+,` opens settings; `Ctrl+/` opens the full key list; `End` returns to
  the bottom; `Ctrl+I` opens session information.

Interaction rules: **K1**, typing in an input never loses ordinary keys.
**K2**, only queued work that can be retrieved is shown as queued. **K3**, the
dock shows only hints useful in the current state.

## 9. Component baseline

### Owner-confirmed component rules

| Area | v1.1 rule |
|---|---|
| `Kbd` | A thin flat cap: **1px border**, **18px height**, square corners and no shadow. The earlier “no outer frame” note was a typo; a keycap must keep its 1px border. |
| Body text | New component body copy is **13px**. A 12px fallback is rejected because it clips the uppercase `T` crossbar. |
| Reduced motion | An L1 static frame is accepted as the resting-frame artifact. Determinism comes first; motion behavior is covered by the gallery Motion page and motion tests. |
| `Resizable` | The collapsed rail shows only `▸` and exposes `Expand Files` as its accessible label. No extra caret label or text is required. |
| Semantic colors | Success and warning share `primary`; `[OK]` and `[~]` plus words distinguish them. Info uses foreground ink; danger uses destructive red; warning never uses ink as its tone. |
| Settings alignment | `Switch` uses a 3×7 dot-matrix track with a 3×3 pixel thumb stepping through two detent Bloom frames (on 1→2→4, off 2→1→0). `ToggleGroup` uses ink-filled active segments and exposes disabled reasons. `Input` and `ListPicker` keep hairlines, square corners and explicit disabled reasons. |

### P0 agent-surface behavior

- `QueueList`: waiting rows show `○`; retrieve is `↑` and remove is `×`; the
  footer states that queued work sends after the current turn. Retrieving keeps
  order. GUI drag and TUI Alt+↑/↓ edit the same array.
- `Checklist`: `[x]`, `[~]` and `[ ]` prefixes; `3/7` progress; blocked items
  show a reason and danger tone; more than five items collapse and a completed
  list collapses automatically.
- `DecisionCard`: state dot, title and tone; body or preview; two to four
  options with the primary action last; optional note; 1–9 key hints. Initial
  focus rests on the safe option. Danger uses both `!` and words.
- `QuestionForm`: radio uses `( )` / `(•)`, multi-select uses `[ ]` / `[x]`;
  supports yes/no, text, multiple steps and Other; skip and cancel are
  explicit; submit always returns an answers array.
- `NoticeBanner`: every tone combines a symbol and color: `[!]`, `[~]`, `[i]`
  and `[OK]`. It remains readable without color and wraps actions on narrow
  widths.
- `ReconnectBar`: maps disconnected, reconnecting, recovered, failed and
  cancelled truthfully. When retry is unavailable, it is disabled with a
  reason.
- `ReviewFileList`, `Composer`, `Command`, `ToolCall`, `Tree`, `ToggleGroup`
  and `DiffView` keep the state, keyboard and TUI mappings recorded in
  [TUI.md](TUI.md).

### TUI expectations

TUI may fold content, open a picker or present a compact list, but it must not
lose an action or a meaning. Every component remains keyboard-operable and
readable, and every color role resolves in ascii-light, ascii-dark and
monochrome. Do not treat TUI dark support as not applicable.

## 10. Acceptance and CI

1. Check the component's acceptance notes for state coverage, light/dark
   behavior, TUI adaptation and interaction.
2. **The gallery is the primary UI acceptance surface.** Run
   `examples/gallery/tools/serve-web.sh`, inspect live component pages at
   `http://127.0.0.1:4173/`, and review state matrices, theme switching and
   interaction. Component pages are `/c/<name>`, family pages are
   `/components/<family>`, and full compositions are under `/blocks/`.
   Do not collect a separate screenshot packet for each component.
3. **Keep CI small.** The required gate is Rust formatting, clippy, tests and
   package verification plus `nsh check` for the gallery and blocks examples.
   Do not add L0/L1 snapshot matrices or large suites of UI tests to CI.
4. Keep the existing L0/L1 goldens in the repository for local regression
   checks, but do not make them a CI gate or require a new snapshot matrix for
   every component. Visual acceptance is performed by the design owner.
   Inconsistent focus or state across themes, fake controls and color-only
   meaning are rejection conditions.

Local snapshot checks remain available through
`python3 examples/snapshots/tools/snapshot.py check`; they are optional review
tools, not part of the v1.1 CI contract.

### Settings window baseline

Settings is a global layer opened by `Ctrl+,` or the command palette. Its
168px left navigation lists eight pages: General, Appearance, Models, Context,
Shortcuts, Tools, Data and About. The right side shows the page title and
purpose, then grouped rows with name and description on the left and controls
on the right; changes apply immediately with no Save button, unavailable
controls stay disabled with a reason, narrow layouts wrap the navigation
horizontally, and Shortcuts filters rows live.

`SettingsList` (with `SettingsGroup` and `SettingsRow`) and `ThemeSwatches`
are delivered in the nsh-glyph P1 wave. dot-code's `SettingsWindow` remains a
P1 project component and assembles those primitives. The settings-window
section of the final design artifact cited above is the reference.

## 11. Reference routes and review notes

- Web gallery: `examples/gallery/tools/serve-web.sh` →
  `http://127.0.0.1:4173/`.
- Component page: `/c/<component-name>`.
- Chat family: `/components/chat`.
- Agent composition: `/blocks/ai-agent`.
- Terminal view: `examples/gallery/tools/preview-tui.sh` or
  `nsh run examples/gallery --target tui`.
- Full component contracts and dialect mappings: [TUI.md](TUI.md) and
  [../DESIGN.md](../DESIGN.md).
