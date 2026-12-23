//! The shared style vocabulary.
//!
//! Components compose their Tailwind classes from these named roles, so the
//! visual contract in `DESIGN.md` lives in one place:
//!
//! - type stays on the 13px body size and the 11px meta floor;
//! - surfaces use the matte token steps and square corners;
//! - focus, disabled, hover and selection states use the shared state pairs;
//! - the dot face is the `font-display` token, never a literal family name.
//!
//! Static class lists compose at compile time with `sx!`:
//!
//! ```ignore
//! const PANEL: &str = sx![
//!     "flex flex-col gap-2 border",
//!     line,
//!     card_bg,
//!     mono,
//!     body,
//!     ink,
//!     focus_ring,
//!     square,
//! ];
//! ```
//!
//! Runtime class lists join the same roles with `cn`.

/// Composes a static class list from literals and style-role idents at compile time.
macro_rules! sx {
    (@one $lit:literal) => { $lit };
    (@one mono) => { "font-mono" };
    (@one display) => { "font-display" };
    (@one body) => { "text-[13px]" };
    (@one meta) => { "text-[11px]" };
    (@one display_readout) => { "font-display text-[15px] font-bold leading-none tabular-nums" };
    (@one display_hero) => { "font-display text-2xl font-bold leading-none tabular-nums" };
    (@one ink) => { "text-foreground" };
    (@one muted_ink) => { "text-muted-foreground" };
    (@one signal_ink) => { "text-accent-foreground" };
    (@one danger_ink) => { "text-destructive" };
    (@one on_signal) => { "text-primary-foreground" };
    (@one on_ink) => { "text-background" };
    (@one card_ink) => { "text-card-foreground" };
    (@one popover_ink) => { "text-popover-foreground" };
    (@one secondary_ink) => { "text-secondary-foreground" };
    (@one sidebar_ink) => { "text-sidebar-foreground" };
    (@one sidebar_signal_ink) => { "text-sidebar-accent-foreground" };
    (@one primary_ink) => { "text-primary" };
    (@one canvas_bg) => { "bg-background" };
    (@one card_bg) => { "bg-card" };
    (@one popover_bg) => { "bg-popover" };
    (@one well_bg) => { "bg-secondary" };
    (@one muted_bg) => { "bg-muted" };
    (@one accent_bg) => { "bg-accent" };
    (@one signal_bg) => { "bg-primary" };
    (@one danger_bg) => { "bg-destructive" };
    (@one ink_bg) => { "bg-foreground" };
    (@one clear_bg) => { "bg-transparent" };
    (@one line_bg) => { "bg-border" };
    (@one muted_ink_bg) => { "bg-muted-foreground" };
    (@one on_signal_bg) => { "bg-primary-foreground" };
    (@one sidebar_bg) => { "bg-sidebar" };
    (@one sidebar_well_bg) => { "bg-sidebar-accent" };
    (@one line) => { "border-border" };
    (@one input_line) => { "border-input" };
    (@one signal_line) => { "border-primary" };
    (@one danger_line) => { "border-destructive" };
    (@one ink_line) => { "border-foreground" };
    (@one muted_line) => { "border-muted-foreground" };
    (@one clear_line) => { "border-transparent" };
    (@one sidebar_line) => { "border-sidebar-border" };
    (@one ring_line) => { "border-ring" };
    (@one border_canvas) => { "border-background" };
    (@one ring_canvas) => { "ring-background" };
    (@one left_signal) => { "border-l-primary" };
    (@one left_danger) => { "border-l-destructive" };
    (@one left_ink) => { "border-l-foreground" };
    (@one left_muted) => { "border-l-muted-foreground" };
    (@one left_clear) => { "border-l-transparent" };
    (@one signal_rule) => { "border-l-2 border-l-primary" };
    (@one signal_rule_end) => { "border-l-2 border-primary" };
    (@one reverse_video) => { "bg-foreground text-background" };
    (@one signal_fill) => { "bg-primary text-primary-foreground" };
    (@one danger_fill) => { "bg-destructive text-background" };
    (@one quiet_fill) => { "bg-secondary text-secondary-foreground" };
    (@one accent_fill) => { "bg-accent text-accent-foreground" };
    (@one focus_ring) => { "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring" };
    (@one focus_ring_primary) => { "focus-visible:border-primary focus-visible:ring-2 focus-visible:ring-ring" };
    (@one focus_ring_danger) => { "focus-visible:border-destructive focus-visible:ring-2 focus-visible:ring-destructive" };
    (@one focus_within_ring) => { "focus-within:border-primary focus-within:ring-2 focus-within:ring-ring" };
    (@one focus_within_ring_accent) => { "focus-within:border-ring focus-within:ring-2 focus-within:ring-ring" };
    (@one focus_outline_none) => { "focus-visible:outline-none" };
    (@one focus_ring_2) => { "focus-visible:ring-2" };
    (@one focus_ring_none) => { "focus-visible:ring-0" };
    (@one focus_ring_ring) => { "focus-visible:ring-ring" };
    (@one focus_ring_danger_ink) => { "focus-visible:ring-destructive" };
    (@one focus_border_signal) => { "focus-visible:border-primary" };
    (@one focus_border_danger) => { "focus-visible:border-destructive" };
    (@one focus_border_ink) => { "focus-visible:border-foreground" };
    (@one focus_bg_accent) => { "focus-visible:bg-accent" };
    (@one focus_text_signal) => { "focus-visible:text-accent-foreground" };
    (@one focus_within_border_signal) => { "focus-within:border-primary" };
    (@one focus_within_border_danger) => { "focus-within:border-destructive" };
    (@one focus_within_border_ring) => { "focus-within:border-ring" };
    (@one focus_within_ring_2) => { "focus-within:ring-2" };
    (@one focus_within_ring_ring) => { "focus-within:ring-ring" };
    (@one focus_within_ring_danger_ink) => { "focus-within:ring-destructive" };
    (@one focus_within_left_signal) => { "focus-within:border-l-primary" };
    (@one focus_only_border_signal) => { "focus:border-primary" };
    (@one focus_border_ring) => { "focus-visible:border-ring" };
    (@one focus_ring_primary_ink) => { "focus-visible:ring-primary" };
    (@one focus_ring_sidebar) => { "focus-visible:ring-sidebar-ring" };
    (@one focus_sidebar_border) => { "focus-visible:border-sidebar-ring" };
    (@one focus_signal_fill) => { "focus-visible:bg-primary focus-visible:text-primary-foreground" };
    (@one disabled_none) => { "disabled:pointer-events-none" };
    (@one disabled_line) => { "disabled:border-border" };
    (@one disabled_bg) => { "disabled:bg-muted" };
    (@one disabled_ink) => { "disabled:text-muted-foreground" };
    (@one disabled_clear) => { "disabled:bg-transparent" };
    (@one focus_danger) => { "focus:bg-destructive focus:text-background" };
    (@one focus_visible_accent) => { "focus-visible:bg-accent focus-visible:text-accent-foreground" };
    (@one hover_accent) => { "hover:bg-accent hover:text-accent-foreground" };
    (@one focus_accent) => { "focus:bg-accent focus:text-accent-foreground" };
    (@one hover_surface) => { "hover:border-foreground hover:bg-secondary hover:text-foreground" };
    (@one hover_well) => { "hover:bg-secondary hover:text-foreground" };
    (@one hover_destructive) => { "hover:bg-destructive hover:text-background" };
    (@one hover_signal) => { "hover:border-primary hover:bg-primary hover:text-primary-foreground" };
    (@one hover_ink) => { "hover:text-foreground" };
    (@one hover_signal_ink) => { "hover:text-accent-foreground" };
    (@one hover_danger_ink) => { "hover:text-destructive" };
    (@one hover_bg_well) => { "hover:bg-secondary" };
    (@one hover_bg_muted) => { "hover:bg-muted" };
    (@one hover_bg_card) => { "hover:bg-card" };
    (@one hover_bg_signal) => { "hover:bg-primary" };
    (@one hover_bg_danger) => { "hover:bg-destructive" };
    (@one hover_clear_bg) => { "hover:bg-transparent" };
    (@one hover_border_ink) => { "hover:border-foreground" };
    (@one hover_border_signal) => { "hover:border-primary" };
    (@one hover_border_danger) => { "hover:border-destructive" };
    (@one hover_border_line) => { "hover:border-border" };
    (@one hover_on_signal) => { "hover:text-primary-foreground" };
    (@one hover_on_ink) => { "hover:text-background" };
    (@one hover_left_ink) => { "hover:border-l-foreground" };
    (@one hover_left_2_ink) => { "hover:border-l-2 hover:border-l-foreground" };
    (@one hover_sidebar_well_bg) => { "hover:bg-sidebar-accent" };
    (@one hover_sidebar_signal_ink) => { "hover:text-sidebar-accent-foreground" };
    (@one focus_signal_bg) => { "focus:bg-primary" };
    (@one focus_on_signal) => { "focus:text-primary-foreground" };
    (@one focus_bg_well) => { "focus:bg-accent" };
    (@one focus_ink_signal) => { "focus:text-accent-foreground" };
    (@one placeholder_muted) => { "placeholder:text-muted-foreground" };
    (@one square) => { "rounded-none" };
    ($a:literal, $($rest:tt)+) => { concat!(sx!(@one $a), " ", sx!($($rest)+)) };
    ($a:ident, $($rest:tt)+) => { concat!(sx!(@one $a), " ", sx!($($rest)+)) };
    ($a:literal,) => { sx!(@one $a) };
    ($a:ident,) => { sx!(@one $a) };
    ($a:literal) => { sx!(@one $a) };
    ($a:ident) => { sx!(@one $a) };
}
pub(crate) use sx;

// Typography
// ----------

/// `font-mono`
pub const MONO: &str = sx!(@one mono);

/// `font-display`
pub const DISPLAY: &str = sx!(@one display);

/// `text-[13px]`
pub const BODY: &str = sx!(@one body);

/// `text-[11px]`
pub const META: &str = sx!(@one meta);

/// `font-display text-[15px] font-bold leading-none tabular-nums`
pub const DISPLAY_READOUT: &str = sx!(@one display_readout);

/// `font-display text-2xl font-bold leading-none tabular-nums`
pub const DISPLAY_HERO: &str = sx!(@one display_hero);

// Text colors
// -----------

/// `text-foreground`
pub const INK: &str = sx!(@one ink);

/// `text-muted-foreground`
pub const MUTED_INK: &str = sx!(@one muted_ink);

/// `text-accent-foreground`
pub const SIGNAL_INK: &str = sx!(@one signal_ink);

/// `text-destructive`
pub const DANGER_INK: &str = sx!(@one danger_ink);

/// `text-primary-foreground`
pub const ON_SIGNAL: &str = sx!(@one on_signal);

/// `text-background`
pub const ON_INK: &str = sx!(@one on_ink);

/// `text-card-foreground`
pub const CARD_INK: &str = sx!(@one card_ink);

/// `text-popover-foreground`
pub const POPOVER_INK: &str = sx!(@one popover_ink);

/// `text-secondary-foreground`
pub const SECONDARY_INK: &str = sx!(@one secondary_ink);

/// `text-sidebar-foreground`
pub const SIDEBAR_INK: &str = sx!(@one sidebar_ink);

/// `text-sidebar-accent-foreground`
pub const SIDEBAR_SIGNAL_INK: &str = sx!(@one sidebar_signal_ink);

/// `text-primary`
pub const PRIMARY_INK: &str = sx!(@one primary_ink);

// Surfaces
// --------

/// `bg-background`
pub const CANVAS_BG: &str = sx!(@one canvas_bg);

/// `bg-card`
pub const CARD_BG: &str = sx!(@one card_bg);

/// `bg-popover`
pub const POPOVER_BG: &str = sx!(@one popover_bg);

/// `bg-secondary`
pub const WELL_BG: &str = sx!(@one well_bg);

/// `bg-muted`
pub const MUTED_BG: &str = sx!(@one muted_bg);

/// `bg-accent`
pub const ACCENT_BG: &str = sx!(@one accent_bg);

/// `bg-primary`
pub const SIGNAL_BG: &str = sx!(@one signal_bg);

/// `bg-destructive`
pub const DANGER_BG: &str = sx!(@one danger_bg);

/// `bg-foreground`
pub const INK_BG: &str = sx!(@one ink_bg);

/// `bg-transparent`
pub const CLEAR_BG: &str = sx!(@one clear_bg);

/// `bg-border`
pub const LINE_BG: &str = sx!(@one line_bg);

/// `bg-muted-foreground`
pub const MUTED_INK_BG: &str = sx!(@one muted_ink_bg);

/// `bg-primary-foreground`
pub const ON_SIGNAL_BG: &str = sx!(@one on_signal_bg);

/// `bg-sidebar`
pub const SIDEBAR_BG: &str = sx!(@one sidebar_bg);

/// `bg-sidebar-accent`
pub const SIDEBAR_WELL_BG: &str = sx!(@one sidebar_well_bg);

// Border colors
// -------------

/// `border-border`
pub const HAIRLINE: &str = sx!(@one line);

/// `border-input`
pub const INPUT_BORDER: &str = sx!(@one input_line);

/// `border-primary`
pub const SIGNAL_BORDER: &str = sx!(@one signal_line);

/// `border-destructive`
pub const DANGER_BORDER: &str = sx!(@one danger_line);

/// `border-foreground`
pub const INK_BORDER: &str = sx!(@one ink_line);

/// `border-muted-foreground`
pub const MUTED_BORDER: &str = sx!(@one muted_line);

/// `border-transparent`
pub const CLEAR_BORDER: &str = sx!(@one clear_line);

/// `border-sidebar-border`
pub const SIDEBAR_BORDER: &str = sx!(@one sidebar_line);

/// `border-ring`
pub const RING_BORDER: &str = sx!(@one ring_line);

/// `border-background`
pub const BORDER_CANVAS: &str = sx!(@one border_canvas);

/// `ring-background`
pub const RING_CANVAS: &str = sx!(@one ring_canvas);

/// `border-l-primary`
pub const LEFT_SIGNAL: &str = sx!(@one left_signal);

/// `border-l-destructive`
pub const LEFT_DANGER: &str = sx!(@one left_danger);

/// `border-l-foreground`
pub const LEFT_INK: &str = sx!(@one left_ink);

/// `border-l-muted-foreground`
pub const LEFT_MUTED: &str = sx!(@one left_muted);

/// `border-l-transparent`
pub const LEFT_CLEAR: &str = sx!(@one left_clear);

/// `border-l-2 border-l-primary`
pub const SIGNAL_RULE: &str = sx!(@one signal_rule);

/// `border-l-2 border-primary`
pub const SIGNAL_RULE_END: &str = sx!(@one signal_rule_end);

// Paired fills
// ------------

/// `bg-foreground text-background`
pub const REVERSE_VIDEO: &str = sx!(@one reverse_video);

/// `bg-primary text-primary-foreground`
pub const SIGNAL_FILL: &str = sx!(@one signal_fill);

/// `bg-destructive text-background`
pub const DANGER_FILL: &str = sx!(@one danger_fill);

/// `bg-secondary text-secondary-foreground`
pub const QUIET_FILL: &str = sx!(@one quiet_fill);

/// `bg-accent text-accent-foreground`
pub const ACCENT_FILL: &str = sx!(@one accent_fill);

// Focus rings
// -----------

/// `focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring`
pub const FOCUS_RING: &str = sx!(@one focus_ring);

/// `focus-visible:border-primary focus-visible:ring-2 focus-visible:ring-ring`
pub const FOCUS_RING_PRIMARY: &str = sx!(@one focus_ring_primary);

/// `focus-visible:border-destructive focus-visible:ring-2 focus-visible:ring-destructive`
pub const FOCUS_RING_DANGER: &str = sx!(@one focus_ring_danger);

/// `focus-within:border-primary focus-within:ring-2 focus-within:ring-ring`
pub const FOCUS_WITHIN_RING: &str = sx!(@one focus_within_ring);

/// `focus-within:border-ring focus-within:ring-2 focus-within:ring-ring`
pub const FOCUS_WITHIN_RING_ACCENT: &str = sx!(@one focus_within_ring_accent);

// Focus atoms
// -----------

/// `focus-visible:outline-none`
pub const FOCUS_OUTLINE_NONE: &str = sx!(@one focus_outline_none);

/// `focus-visible:ring-2`
pub const FOCUS_RING_2: &str = sx!(@one focus_ring_2);

/// `focus-visible:ring-0`
pub const FOCUS_RING_NONE: &str = sx!(@one focus_ring_none);

/// `focus-visible:ring-ring`
pub const FOCUS_RING_RING: &str = sx!(@one focus_ring_ring);

/// `focus-visible:ring-destructive`
pub const FOCUS_RING_DANGER_INK: &str = sx!(@one focus_ring_danger_ink);

/// `focus-visible:border-primary`
pub const FOCUS_BORDER_SIGNAL: &str = sx!(@one focus_border_signal);

/// `focus-visible:border-destructive`
pub const FOCUS_BORDER_DANGER: &str = sx!(@one focus_border_danger);

/// `focus-visible:border-foreground`
pub const FOCUS_BORDER_INK: &str = sx!(@one focus_border_ink);

/// `focus-visible:bg-accent`
pub const FOCUS_BG_ACCENT: &str = sx!(@one focus_bg_accent);

/// `focus-visible:text-accent-foreground`
pub const FOCUS_TEXT_SIGNAL: &str = sx!(@one focus_text_signal);

/// `focus-within:border-primary`
pub const FOCUS_WITHIN_BORDER_SIGNAL: &str = sx!(@one focus_within_border_signal);

/// `focus-within:border-destructive`
pub const FOCUS_WITHIN_BORDER_DANGER: &str = sx!(@one focus_within_border_danger);

/// `focus-within:border-ring`
pub const FOCUS_WITHIN_BORDER_RING: &str = sx!(@one focus_within_border_ring);

/// `focus-within:ring-2`
pub const FOCUS_WITHIN_RING_2: &str = sx!(@one focus_within_ring_2);

/// `focus-within:ring-ring`
pub const FOCUS_WITHIN_RING_RING: &str = sx!(@one focus_within_ring_ring);

/// `focus-within:ring-destructive`
pub const FOCUS_WITHIN_RING_DANGER_INK: &str = sx!(@one focus_within_ring_danger_ink);

/// `focus-within:border-l-primary`
pub const FOCUS_WITHIN_LEFT_SIGNAL: &str = sx!(@one focus_within_left_signal);

/// `focus:border-primary`
pub const FOCUS_ONLY_BORDER_SIGNAL: &str = sx!(@one focus_only_border_signal);

/// `focus-visible:border-ring`
pub const FOCUS_BORDER_RING: &str = sx!(@one focus_border_ring);

/// `focus-visible:ring-primary`
pub const FOCUS_RING_PRIMARY_INK: &str = sx!(@one focus_ring_primary_ink);

/// `focus-visible:ring-sidebar-ring`
pub const FOCUS_RING_SIDEBAR: &str = sx!(@one focus_ring_sidebar);

/// `focus-visible:border-sidebar-ring`
pub const FOCUS_SIDEBAR_BORDER: &str = sx!(@one focus_sidebar_border);

/// `focus-visible:bg-primary focus-visible:text-primary-foreground`
pub const FOCUS_SIGNAL_FILL: &str = sx!(@one focus_signal_fill);

// Disabled
// --------

/// `disabled:pointer-events-none`
pub const DISABLED_NONE: &str = sx!(@one disabled_none);

/// `disabled:border-border`
pub const DISABLED_LINE: &str = sx!(@one disabled_line);

/// `disabled:bg-muted`
pub const DISABLED_BG: &str = sx!(@one disabled_bg);

/// `disabled:text-muted-foreground`
pub const DISABLED_INK: &str = sx!(@one disabled_ink);

/// `disabled:bg-transparent`
pub const DISABLED_CLEAR: &str = sx!(@one disabled_clear);

// Hover and focus
// ---------------

/// `focus:bg-destructive focus:text-background`
pub const FOCUS_DANGER: &str = sx!(@one focus_danger);

/// `focus-visible:bg-accent focus-visible:text-accent-foreground`
pub const FOCUS_VISIBLE_ACCENT: &str = sx!(@one focus_visible_accent);

/// `hover:bg-accent hover:text-accent-foreground`
pub const HOVER_ACCENT: &str = sx!(@one hover_accent);

/// `focus:bg-accent focus:text-accent-foreground`
pub const FOCUS_ACCENT: &str = sx!(@one focus_accent);

/// `hover:border-foreground hover:bg-secondary hover:text-foreground`
pub const HOVER_SURFACE: &str = sx!(@one hover_surface);

/// `hover:bg-secondary hover:text-foreground`
pub const HOVER_WELL: &str = sx!(@one hover_well);

/// `hover:bg-destructive hover:text-background`
pub const HOVER_DESTRUCTIVE: &str = sx!(@one hover_destructive);

/// `hover:border-primary hover:bg-primary hover:text-primary-foreground`
pub const HOVER_SIGNAL: &str = sx!(@one hover_signal);

/// `hover:text-foreground`
pub const HOVER_INK: &str = sx!(@one hover_ink);

/// `hover:text-accent-foreground`
pub const HOVER_SIGNAL_INK: &str = sx!(@one hover_signal_ink);

/// `hover:text-destructive`
pub const HOVER_DANGER_INK: &str = sx!(@one hover_danger_ink);

/// `hover:bg-secondary`
pub const HOVER_BG_WELL: &str = sx!(@one hover_bg_well);

/// `hover:bg-muted`
pub const HOVER_BG_MUTED: &str = sx!(@one hover_bg_muted);

/// `hover:bg-card`
pub const HOVER_BG_CARD: &str = sx!(@one hover_bg_card);

/// `hover:bg-primary`
pub const HOVER_BG_SIGNAL: &str = sx!(@one hover_bg_signal);

/// `hover:bg-destructive`
pub const HOVER_BG_DANGER: &str = sx!(@one hover_bg_danger);

/// `hover:bg-transparent`
pub const HOVER_CLEAR_BG: &str = sx!(@one hover_clear_bg);

/// `hover:border-foreground`
pub const HOVER_BORDER_INK: &str = sx!(@one hover_border_ink);

/// `hover:border-primary`
pub const HOVER_BORDER_SIGNAL: &str = sx!(@one hover_border_signal);

/// `hover:border-destructive`
pub const HOVER_BORDER_DANGER: &str = sx!(@one hover_border_danger);

/// `hover:border-border`
pub const HOVER_BORDER_LINE: &str = sx!(@one hover_border_line);

/// `hover:text-primary-foreground`
pub const HOVER_ON_SIGNAL: &str = sx!(@one hover_on_signal);

/// `hover:text-background`
pub const HOVER_ON_INK: &str = sx!(@one hover_on_ink);

/// `hover:border-l-foreground`
pub const HOVER_LEFT_INK: &str = sx!(@one hover_left_ink);

/// `hover:border-l-2 hover:border-l-foreground`
pub const HOVER_LEFT_2_INK: &str = sx!(@one hover_left_2_ink);

/// `hover:bg-sidebar-accent`
pub const HOVER_SIDEBAR_WELL_BG: &str = sx!(@one hover_sidebar_well_bg);

/// `hover:text-sidebar-accent-foreground`
pub const HOVER_SIDEBAR_SIGNAL_INK: &str = sx!(@one hover_sidebar_signal_ink);

/// `focus:bg-primary`
pub const FOCUS_SIGNAL_BG: &str = sx!(@one focus_signal_bg);

/// `focus:text-primary-foreground`
pub const FOCUS_ON_SIGNAL: &str = sx!(@one focus_on_signal);

/// `focus:bg-accent`
pub const FOCUS_BG_WELL: &str = sx!(@one focus_bg_well);

/// `focus:text-accent-foreground`
pub const FOCUS_INK_SIGNAL: &str = sx!(@one focus_ink_signal);

// Misc
// ----

/// `placeholder:text-muted-foreground`
pub const PLACEHOLDER_MUTED: &str = sx!(@one placeholder_muted);

/// `rounded-none`
pub const SQUARE: &str = sx!(@one square);

/// Every role name with the classes it expands to. Tests use this table to
/// check role usage across the component sources.
#[cfg(test)]
pub(crate) const ROLE_CLASSES: &[(&str, &str)] = &[
    ("mono", MONO),
    ("display", DISPLAY),
    ("body", BODY),
    ("meta", META),
    ("display_readout", DISPLAY_READOUT),
    ("display_hero", DISPLAY_HERO),
    ("ink", INK),
    ("muted_ink", MUTED_INK),
    ("signal_ink", SIGNAL_INK),
    ("danger_ink", DANGER_INK),
    ("on_signal", ON_SIGNAL),
    ("on_ink", ON_INK),
    ("card_ink", CARD_INK),
    ("popover_ink", POPOVER_INK),
    ("secondary_ink", SECONDARY_INK),
    ("sidebar_ink", SIDEBAR_INK),
    ("sidebar_signal_ink", SIDEBAR_SIGNAL_INK),
    ("primary_ink", PRIMARY_INK),
    ("canvas_bg", CANVAS_BG),
    ("card_bg", CARD_BG),
    ("popover_bg", POPOVER_BG),
    ("well_bg", WELL_BG),
    ("muted_bg", MUTED_BG),
    ("accent_bg", ACCENT_BG),
    ("signal_bg", SIGNAL_BG),
    ("danger_bg", DANGER_BG),
    ("ink_bg", INK_BG),
    ("clear_bg", CLEAR_BG),
    ("line_bg", LINE_BG),
    ("muted_ink_bg", MUTED_INK_BG),
    ("on_signal_bg", ON_SIGNAL_BG),
    ("sidebar_bg", SIDEBAR_BG),
    ("sidebar_well_bg", SIDEBAR_WELL_BG),
    ("line", HAIRLINE),
    ("input_line", INPUT_BORDER),
    ("signal_line", SIGNAL_BORDER),
    ("danger_line", DANGER_BORDER),
    ("ink_line", INK_BORDER),
    ("muted_line", MUTED_BORDER),
    ("clear_line", CLEAR_BORDER),
    ("sidebar_line", SIDEBAR_BORDER),
    ("ring_line", RING_BORDER),
    ("border_canvas", BORDER_CANVAS),
    ("ring_canvas", RING_CANVAS),
    ("left_signal", LEFT_SIGNAL),
    ("left_danger", LEFT_DANGER),
    ("left_ink", LEFT_INK),
    ("left_muted", LEFT_MUTED),
    ("left_clear", LEFT_CLEAR),
    ("signal_rule", SIGNAL_RULE),
    ("signal_rule_end", SIGNAL_RULE_END),
    ("reverse_video", REVERSE_VIDEO),
    ("signal_fill", SIGNAL_FILL),
    ("danger_fill", DANGER_FILL),
    ("quiet_fill", QUIET_FILL),
    ("accent_fill", ACCENT_FILL),
    ("focus_ring", FOCUS_RING),
    ("focus_ring_primary", FOCUS_RING_PRIMARY),
    ("focus_ring_danger", FOCUS_RING_DANGER),
    ("focus_within_ring", FOCUS_WITHIN_RING),
    ("focus_within_ring_accent", FOCUS_WITHIN_RING_ACCENT),
    ("focus_outline_none", FOCUS_OUTLINE_NONE),
    ("focus_ring_2", FOCUS_RING_2),
    ("focus_ring_none", FOCUS_RING_NONE),
    ("focus_ring_ring", FOCUS_RING_RING),
    ("focus_ring_danger_ink", FOCUS_RING_DANGER_INK),
    ("focus_border_signal", FOCUS_BORDER_SIGNAL),
    ("focus_border_danger", FOCUS_BORDER_DANGER),
    ("focus_border_ink", FOCUS_BORDER_INK),
    ("focus_bg_accent", FOCUS_BG_ACCENT),
    ("focus_text_signal", FOCUS_TEXT_SIGNAL),
    ("focus_within_border_signal", FOCUS_WITHIN_BORDER_SIGNAL),
    ("focus_within_border_danger", FOCUS_WITHIN_BORDER_DANGER),
    ("focus_within_border_ring", FOCUS_WITHIN_BORDER_RING),
    ("focus_within_ring_2", FOCUS_WITHIN_RING_2),
    ("focus_within_ring_ring", FOCUS_WITHIN_RING_RING),
    ("focus_within_ring_danger_ink", FOCUS_WITHIN_RING_DANGER_INK),
    ("focus_within_left_signal", FOCUS_WITHIN_LEFT_SIGNAL),
    ("focus_only_border_signal", FOCUS_ONLY_BORDER_SIGNAL),
    ("focus_border_ring", FOCUS_BORDER_RING),
    ("focus_ring_primary_ink", FOCUS_RING_PRIMARY_INK),
    ("focus_ring_sidebar", FOCUS_RING_SIDEBAR),
    ("focus_sidebar_border", FOCUS_SIDEBAR_BORDER),
    ("focus_signal_fill", FOCUS_SIGNAL_FILL),
    ("disabled_none", DISABLED_NONE),
    ("disabled_line", DISABLED_LINE),
    ("disabled_bg", DISABLED_BG),
    ("disabled_ink", DISABLED_INK),
    ("disabled_clear", DISABLED_CLEAR),
    ("focus_danger", FOCUS_DANGER),
    ("focus_visible_accent", FOCUS_VISIBLE_ACCENT),
    ("hover_accent", HOVER_ACCENT),
    ("focus_accent", FOCUS_ACCENT),
    ("hover_surface", HOVER_SURFACE),
    ("hover_well", HOVER_WELL),
    ("hover_destructive", HOVER_DESTRUCTIVE),
    ("hover_signal", HOVER_SIGNAL),
    ("hover_ink", HOVER_INK),
    ("hover_signal_ink", HOVER_SIGNAL_INK),
    ("hover_danger_ink", HOVER_DANGER_INK),
    ("hover_bg_well", HOVER_BG_WELL),
    ("hover_bg_muted", HOVER_BG_MUTED),
    ("hover_bg_card", HOVER_BG_CARD),
    ("hover_bg_signal", HOVER_BG_SIGNAL),
    ("hover_bg_danger", HOVER_BG_DANGER),
    ("hover_clear_bg", HOVER_CLEAR_BG),
    ("hover_border_ink", HOVER_BORDER_INK),
    ("hover_border_signal", HOVER_BORDER_SIGNAL),
    ("hover_border_danger", HOVER_BORDER_DANGER),
    ("hover_border_line", HOVER_BORDER_LINE),
    ("hover_on_signal", HOVER_ON_SIGNAL),
    ("hover_on_ink", HOVER_ON_INK),
    ("hover_left_ink", HOVER_LEFT_INK),
    ("hover_left_2_ink", HOVER_LEFT_2_INK),
    ("hover_sidebar_well_bg", HOVER_SIDEBAR_WELL_BG),
    ("hover_sidebar_signal_ink", HOVER_SIDEBAR_SIGNAL_INK),
    ("focus_signal_bg", FOCUS_SIGNAL_BG),
    ("focus_on_signal", FOCUS_ON_SIGNAL),
    ("focus_bg_well", FOCUS_BG_WELL),
    ("focus_ink_signal", FOCUS_INK_SIGNAL),
    ("placeholder_muted", PLACEHOLDER_MUTED),
    ("square", SQUARE),
];

/// The classes a role ident expands to.
#[cfg(test)]
pub(crate) fn role_classes(role: &str) -> Option<&'static str> {
    ROLE_CLASSES
        .iter()
        .find_map(|(name, classes)| (*name == role).then_some(*classes))
}

/// Test-only source scanner shared by the style-contract and contrast tests.
#[cfg(test)]
pub(crate) mod test_support {
    use super::role_classes;

    /// The production part of a source file: stops before the test module
    /// and its test-only helpers, while keeping `#[cfg(test)] use` imports
    /// that sit among the normal imports.
    pub(crate) fn production_source(raw: &str) -> &str {
        const MARKER: &str = "#[cfg(test)]";
        let mut from = 0usize;
        while let Some(rel) = raw[from..].find(MARKER) {
            let at = from + rel;
            let mut rest = raw[at + MARKER.len()..].trim_start();
            while rest.starts_with("#[") {
                let Some(close) = rest.find(']') else { break };
                rest = rest[close + 1..].trim_start();
            }
            let rest = rest
                .strip_prefix("pub(crate) ")
                .or_else(|| rest.strip_prefix("pub "))
                .unwrap_or(rest);
            if rest.starts_with("mod tests")
                || rest.starts_with("mod test")
                || rest.starts_with("fn all_classes")
                || rest.starts_with("fn register")
            {
                return &raw[..at];
            }
            from = at + MARKER.len();
        }
        raw
    }

    /// One `sx![...]` composition found in a component source.
    pub(crate) struct Group {
        /// Byte offset where the invocation starts.
        pub(crate) start: usize,
        /// Byte offset just after the closing bracket.
        pub(crate) end: usize,
        /// The classes the invocation expands to.
        pub(crate) tokens: Vec<String>,
        /// The raw tokens written in literal chunks inside the invocation.
        pub(crate) raw: Vec<String>,
        /// Role names the table does not know, and stray tokens.
        pub(crate) unknown: Vec<String>,
    }

    /// The source findings the style tests inspect.
    pub(crate) struct Scan {
        /// Every string literal: byte offsets and decoded text.
        pub(crate) strings: Vec<(usize, usize, String)>,
        /// Every `sx!` composition.
        pub(crate) groups: Vec<Group>,
    }

    fn skip_string(bytes: &[u8], start: usize) -> (usize, String) {
        let mut i = start + 1;
        let mut out = String::new();
        while i < bytes.len() {
            match bytes[i] {
                b'\\' if i + 1 < bytes.len() => match bytes[i + 1] {
                    b'\n' => {
                        i += 2;
                        while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\r') {
                            i += 1;
                        }
                        out.push(' ');
                    }
                    b'n' => {
                        out.push('\n');
                        i += 2;
                    }
                    b'r' => {
                        out.push('\r');
                        i += 2;
                    }
                    b't' => {
                        out.push('\t');
                        i += 2;
                    }
                    b'"' => {
                        out.push('"');
                        i += 2;
                    }
                    b'\\' => {
                        out.push('\\');
                        i += 2;
                    }
                    other => {
                        out.push(other as char);
                        i += 2;
                    }
                },
                b'"' => {
                    i += 1;
                    break;
                }
                other => {
                    out.push(other as char);
                    i += 1;
                }
            }
        }
        (i, out)
    }

    fn skip_comment(bytes: &[u8], start: usize) -> usize {
        let mut i = start + 2;
        let mut depth = 1usize;
        while i < bytes.len() && depth > 0 {
            if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                depth += 1;
                i += 2;
            } else if bytes[i] == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                depth -= 1;
                i += 2;
            } else {
                i += 1;
            }
        }
        i
    }

    fn skip_char_or_lifetime(bytes: &[u8], start: usize) -> usize {
        let mut i = start + 1;
        if i < bytes.len() && bytes[i] == b'\\' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\'' {
                i += 1;
            }
            return (i + 1).min(bytes.len());
        }
        if i + 1 < bytes.len() && bytes[i + 1] == b'\'' {
            return i + 2;
        }
        start + 1
    }

    fn parse_group(src: &str, open: usize) -> (usize, Group) {
        let bytes = src.as_bytes();
        let mut i = open + 1;
        let mut depth = 1usize;
        let mut tokens = Vec::new();
        let mut raw = Vec::new();
        let mut unknown = Vec::new();
        while i < bytes.len() {
            match bytes[i] {
                b'[' => {
                    depth += 1;
                    i += 1;
                }
                b']' => {
                    depth -= 1;
                    i += 1;
                    if depth == 0 {
                        return (
                            i,
                            Group {
                                start: 0,
                                end: i,
                                tokens,
                                raw,
                                unknown,
                            },
                        );
                    }
                }
                b',' | b' ' | b'\t' | b'\n' | b'\r' => i += 1,
                b'"' => {
                    let (end, text) = skip_string(bytes, i);
                    let words: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
                    raw.extend(words.iter().cloned());
                    tokens.extend(words);
                    i = end;
                }
                c if c.is_ascii_alphabetic() || c == b'_' => {
                    let start = i;
                    while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_')
                    {
                        i += 1;
                    }
                    let ident = &src[start..i];
                    if let Some(classes) = role_classes(ident) {
                        tokens.extend(classes.split_whitespace().map(str::to_owned));
                    } else {
                        unknown.push(ident.to_owned());
                    }
                }
                c => {
                    unknown.push(format!("unexpected `{}`", c as char));
                    i += 1;
                }
            }
        }
        (
            i,
            Group {
                start: 0,
                end: i,
                tokens,
                raw,
                unknown,
            },
        )
    }

    /// Scans Rust source for string literals and `sx!` compositions.
    pub(crate) fn scan(src: &str) -> Scan {
        let bytes = src.as_bytes();
        let mut i = 0usize;
        let mut strings = Vec::new();
        let mut groups = Vec::new();
        while i < bytes.len() {
            if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            } else if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                i = skip_comment(bytes, i);
            } else if bytes[i] == b'"' {
                let start = i;
                let (end, text) = skip_string(bytes, i);
                strings.push((start, end, text));
                i = end;
            } else if bytes[i] == b'r'
                && i + 1 < bytes.len()
                && (bytes[i + 1] == b'"' || bytes[i + 1] == b'#')
            {
                let mut hashes = 0usize;
                let mut j = i + 1;
                while j < bytes.len() && bytes[j] == b'#' {
                    hashes += 1;
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'"' {
                    let end_mark = format!("\"{}", "#".repeat(hashes));
                    let content_start = j + 1;
                    if let Some(rel) = src[content_start..].find(&end_mark) {
                        let content_end = content_start + rel;
                        let end = content_end + end_mark.len();
                        strings.push((i, end, src[content_start..content_end].to_owned()));
                        i = end;
                        continue;
                    }
                }
                i += 1;
            } else if bytes[i] == b'\'' {
                i = skip_char_or_lifetime(bytes, i);
            } else if bytes[i..].starts_with(b"sx!")
                && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
            {
                let mut j = i + 3;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'[' {
                    let (end, mut group) = parse_group(src, j);
                    group.start = i;
                    groups.push(group);
                    i = end;
                    continue;
                }
                i += 1;
            } else {
                i += 1;
            }
        }
        Scan { strings, groups }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::foundation::style::test_support;
    use std::collections::HashSet;
    use std::fs;
    use std::path::{Path, PathBuf};

    /// Glyph-art sizes that keep the cell pitch DESIGN.md reserves for
    /// matrices and texture grids, not body or meta text.
    const GLYPH_PITCH: &[&str] = &["text-[8px]"];

    fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).expect("read src/ui dir") {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                collect_rs(&path, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push(path);
            }
        }
    }

    fn component_files() -> Vec<PathBuf> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui");
        let mut files = Vec::new();
        collect_rs(&root, &mut files);
        files.retain(|path| !path.ends_with("foundation/style.rs"));
        files
    }

    fn is_palette_color(token: &str) -> bool {
        const FAMILIES: &[&str] = &[
            "red", "orange", "amber", "yellow", "green", "blue", "indigo", "violet", "purple",
            "pink", "slate", "gray", "zinc", "neutral", "stone", "white", "black",
        ];
        let utility = token.rsplit_once(':').map_or(token, |(_, rest)| rest);
        let Some(color) = utility
            .strip_prefix("bg-")
            .or_else(|| utility.strip_prefix("text-"))
            .or_else(|| utility.strip_prefix("border-"))
            .or_else(|| utility.strip_prefix("ring-"))
            .or_else(|| utility.strip_prefix("fill-"))
            .or_else(|| utility.strip_prefix("stroke-"))
        else {
            return false;
        };
        FAMILIES
            .iter()
            .any(|family| color == *family || color.starts_with(&format!("{family}-")))
    }

    #[test]
    fn every_style_role_is_known_to_nsh() {
        let classes: String = ROLE_CLASSES
            .iter()
            .map(|(_, classes)| *classes)
            .collect::<Vec<_>>()
            .join(" ");
        let unknown = crate::cn::unknown_classes(&classes);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn every_role_is_exported_as_a_constant() {
        for (name, classes) in ROLE_CLASSES {
            assert!(!classes.trim().is_empty(), "role {name} is empty");
            assert!(
                role_classes(name).is_some(),
                "role {name} is not reachable through role_classes"
            );
        }
    }

    #[test]
    fn the_macro_and_the_table_stay_in_sync() {
        let source = include_str!("style.rs");
        let body = source.split("macro_rules! sx {").nth(1).expect("sx macro");
        let arms = body
            .split("\n}\npub(crate) use sx;")
            .next()
            .expect("sx macro end");
        let macro_roles: Vec<&str> = arms
            .lines()
            .filter_map(|line| line.trim().strip_prefix("(@one "))
            .filter_map(|rest| rest.split(')').next())
            .filter(|role| !role.starts_with('$'))
            .collect();
        let table_roles: Vec<&str> = ROLE_CLASSES.iter().map(|(name, _)| *name).collect();
        assert_eq!(macro_roles, table_roles);
    }

    #[test]
    fn component_role_compositions_use_known_roles() {
        let mut violations = Vec::new();
        let mut group_count = 0usize;
        for path in component_files() {
            let raw = fs::read_to_string(&path).expect("read ui source");
            let src = test_support::production_source(&raw);
            let scan = test_support::scan(src);
            group_count += scan.groups.len();
            for group in scan.groups {
                for unknown in group.unknown {
                    violations.push(format!("{}: unknown role `{unknown}`", path.display()));
                }
                assert!(
                    group.tokens.iter().all(|token| !token.is_empty()),
                    "{}: empty class token in sx!",
                    path.display()
                );
            }
        }
        assert!(
            group_count > 1000,
            "expected the scanner to find the component role compositions, found {group_count}"
        );
        assert!(
            violations.is_empty(),
            "unknown style roles:\n{}",
            violations.join("\n")
        );
    }

    fn check_raw_token(
        token: &str,
        path: &Path,
        forbidden: &HashSet<&str>,
        violations: &mut Vec<String>,
    ) {
        if forbidden.contains(token) {
            violations.push(format!(
                "{}: raw design token `{token}`; use the style role from foundation/style.rs",
                path.display()
            ));
        }
        if let Some(px) = token
            .strip_prefix("text-[")
            .and_then(|rest| rest.strip_suffix("px]"))
            .and_then(|n| n.parse::<u32>().ok())
            && (px < 11 || px == 12)
            && !GLYPH_PITCH.contains(&token)
        {
            violations.push(format!(
                "{}: `{token}` breaks the 11px meta floor and 13px body size",
                path.display()
            ));
        }
        if token.starts_with("rounded-") {
            violations.push(format!(
                "{}: `{token}` bypasses the square-corner role",
                path.display()
            ));
        }
        if token.starts_with("shadow-") && token != "shadow-none" {
            violations.push(format!(
                "{}: `{token}` adds elevation; the surface contract is flat",
                path.display()
            ));
        }
        if token.starts_with("font-[") && token.contains("family-name") {
            violations.push(format!(
                "{}: `{token}` names a literal font family; use a theme font token",
                path.display()
            ));
        }
        if token.contains("[#") || token.contains("rgb(") || token.contains("hsl(") {
            violations.push(format!(
                "{}: `{token}` writes a literal color",
                path.display()
            ));
        }
        if is_palette_color(token) {
            violations.push(format!(
                "{}: `{token}` names a raw palette color",
                path.display()
            ));
        }
    }

    #[test]
    fn components_keep_design_tokens_inside_the_style_foundation() {
        // Standard utility classes that may stay raw in components: font
        // weight, line height, display sizes and rule widths. Every other
        // class named by a role must be composed as a role.
        const RAW_UTILITIES: &[&str] = &[
            "border-l-2",
            "font-bold",
            "leading-none",
            "tabular-nums",
            "text-[15px]",
            "text-2xl",
        ];
        let forbidden: HashSet<&str> = ROLE_CLASSES
            .iter()
            .flat_map(|(_, classes)| classes.split_whitespace())
            .filter(|token| !RAW_UTILITIES.contains(token))
            .collect();
        let mut violations = Vec::new();
        for path in component_files() {
            let raw = fs::read_to_string(&path).expect("read ui source");
            let src = test_support::production_source(&raw);
            let scan = test_support::scan(src);
            for (_, _, text) in scan.strings {
                for token in text.split_whitespace() {
                    check_raw_token(token, &path, &forbidden, &mut violations);
                }
            }
            for group in scan.groups {
                for token in group.raw {
                    check_raw_token(&token, &path, &forbidden, &mut violations);
                }
            }
        }
        assert!(
            violations.is_empty(),
            "style contract violations:\n{}",
            violations.join("\n")
        );
    }

    #[test]
    fn the_source_scanner_reads_sx_groups() {
        let scan = test_support::scan(r#"const A: &str = sx!["flex", mono, focus_ring];"#);
        assert_eq!(scan.groups.len(), 1);
        let group = &scan.groups[0];
        assert_eq!(group.raw, ["flex"]);
        assert!(group.unknown.is_empty());
        assert!(group.tokens.contains(&"font-mono".to_owned()));
        assert!(group.tokens.contains(&"focus-visible:ring-2".to_owned()));
    }
}
