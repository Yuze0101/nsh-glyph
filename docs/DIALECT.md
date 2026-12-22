# Dialect capabilities

`nsh-glyph` renders one Rust component tree on every NSH target. The
presentation differences between the GUI pixel surface and the terminal Cell
grid live in one capability interface:
`src/ui/foundation/dialect.rs`.

Components ask what the surface can draw instead of naming a platform or
calling `nsh_base::terminal::is_terminal` themselves.

## Interface

```rust
let dialect = Dialect::current();
if dialect.has_pixel() {
    // Pixel well, ring, fill, or sub-Cell glyph artwork.
} else {
    // Cell text: box drawing, shade blocks, Braille, or ASCII.
}
```

| Capability | GUI pixel surface | Terminal Cell surface |
|---|---|---|
| `is_terminal()` / `is_gui()` | `false` / `true` | `true` / `false` |
| `has_pixel()` | `true` | `false` |
| `has_pointer()` | `true` on desktop hosts (and web in the desktop idiom) | `false` (keyboard-first) |
| `has_hover()` | `true` on desktop hosts (and web in the desktop idiom) | `false` |
| `columns(width)` | 2-point lattice columns | Cell columns |
| `columns_for_cell(width, cell_width)` | 2-point lattice columns | Cell columns for an explicit Cell width |
| `cell_width()` / `cell_height()` | measured platform text metrics (minimum 1pt) | measured platform text metrics (minimum 1pt) |
| `rule(len)` / `rule_vertical(len)` | `─` / `│` | `─` / `│` |
| `mark(checked)` | `[x]` / `[ ]` | `[x]` / `[ ]` |
| `mark_indeterminate()` | `[-]` | `[-]` |
| `radio(checked)` | `(•)` / `( )` | `(•)` / `( )` |
| `encode_dot(mask)` | 5×5 mask to two rows of three Braille cells | same |
| `ellipsis()` | `...` | `…` |
| `meter(ratio, width)` | block meter with eighth-cell fill | same |
| `truncate_middle(text, columns)` | `...` between head and tail | `…` between head and tail |
| `truncate_tail(text, columns)` | leading `...`, keeps the end | leading `…`, keeps the end |
| `spinner_frames()` | 10-frame Braille busy sequence | same |

`Dialect::gui()` and `Dialect::terminal()` construct the two fixed capability
sets for tests and previews. `Dialect::current()` derives the live set from
NSH's environment: `nsh_base::terminal::is_terminal()` selects the terminal
set; otherwise it reads `is_desktop()` for pointer and hover support. The
components never inspect the platform name.

### Truncation and display columns

`truncate_middle` and `truncate_tail` count **display columns**, not Unicode
scalar values. CJK ideographs, Hangul, full-width forms and emoji occupy two
columns; combining marks occupy none. The ellipsis follows the dialect:
`…` in the terminal and `...` in the GUI. The tail-keeping form is meant for
paths and file names, where the end carries the identity.

### Free helpers

The `dialect` module exports free helpers for call sites that do not need the
full capability struct, and `src/ui/foundation/mod.rs` re-exports them:

`is_terminal()`, `has_pixel()`, `has_pointer()`, `has_hover()`,
`columns(width)`, `mark(checked)`, `encode_dot(mask)`, `char_width(ch)` and
`display_width(text)`.

`dialect.rs` also defines a module-level `rule(len)` free function; it is not
re-exported by `foundation/mod.rs`. Everything else on the surface — `rule`,
`rule_vertical`, `mark_indeterminate`, `radio`, `ellipsis`, `truncate_middle`,
`truncate_tail`, `meter` and `spinner_frames` — is a `Dialect` method.

## Guard

`ui::foundation::dialect::tests::components_query_dialect_capabilities_instead_of_platform_checks`
walks `src/ui/**/*.rs` and fails when any file other than
`foundation/dialect.rs` mentions `is_terminal(`, `nsh_base::terminal`,
`platform_name`, `is_desktop(`, `target_os`, `target_family`,
`target_pointer`, `cfg!(target` or `cfg(target`.

New components should hold `let dialect = Dialect::current();` and branch on
capabilities, not on a platform name.
