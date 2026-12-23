//! Shared Braun / Nothing precision matrix-dot micro-primitives.
//!
//! These internal helpers unify the 3×3 physical pixel-well indicators across
//! checkboxes, radios, toggles, comboboxes and menus, alongside segmented LED
//! bars and stepped Braille frames.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::style::sx;

/// Standard 10-frame Braille stepped spinner sequence.
pub(crate) const BRAILLE_FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

const LIT_DEFAULT: &str = sx![ink_bg];
const LIT_PRIMARY: &str = sx![signal_bg];
const LIT_DANGER: &str = sx![danger_bg];
const LIT_INVERSE: &str = sx![canvas_bg];

const SEG_TRACK: &str = "flex h-full w-full flex-row items-center gap-0.5";
const SEG_CELL: &str = "h-full min-w-0 flex-1";
const SEG_DIM: &str = sx![line_bg];
const SEG_GHOST: &str = sx![muted_ink_bg];

const WELL_BOX_IDLE: &str = sx![
    "flex size-4 shrink-0 items-center justify-center border",
    input_line,
    well_bg
];
const WELL_BOX_LIT: &str = sx![
    "flex size-4 shrink-0 items-center justify-center border",
    signal_line,
    card_bg
];
const WELL_3X3: &str = "inline-flex shrink-0 flex-col items-center justify-center gap-0.5";
const WELL_ROW: &str = "flex flex-row gap-0.5";
const WELL_PX: &str = "size-0.5 shrink-0";
const WELL_DIM: &str = sx![line_bg];

/// Ticks a control's 3×3 well takes to bloom to its new state.
pub(crate) const BLOOM_TICKS: u32 = 2;

/// No lit pixels.
pub(crate) const WELL_NONE: [bool; 9] = [false; 9];
/// The center pixel: the first frame of a bloom.
pub(crate) const WELL_SEED: [bool; 9] =
    [false, false, false, false, true, false, false, false, false];
/// The cross well: a radio's settled mark and a checkbox's mid frame.
pub(crate) const WELL_CROSS: [bool; 9] = [false, true, false, true, true, true, false, true, false];
/// Every pixel lit.
pub(crate) const WELL_FULL: [bool; 9] = [true; 9];

/// The 3×3 frame of a checkbox `phase` ticks into a change.
pub(crate) fn checkbox_well(checked: bool, phase: u32) -> [bool; 9] {
    match (checked, phase) {
        (true, 0) => WELL_SEED,
        (true, 1) => WELL_CROSS,
        (true, _) => WELL_FULL,
        (false, 0) => WELL_CROSS,
        (false, 1) => WELL_SEED,
        (false, _) => WELL_NONE,
    }
}

/// The 3×3 frame of a radio `phase` ticks into selection.
pub(crate) fn radio_well(selected: bool, phase: u32) -> [bool; 9] {
    if !selected {
        WELL_NONE
    } else if phase == 0 {
        WELL_SEED
    } else {
        WELL_CROSS
    }
}

/// Tone for a physical LED pixel or segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) enum LedTone {
    Foreground,
    Primary,
    Danger,
    Inverse,
}

impl LedTone {
    fn lit_class(self) -> &'static str {
        match self {
            LedTone::Foreground => LIT_DEFAULT,
            LedTone::Primary => LIT_PRIMARY,
            LedTone::Danger => LIT_DANGER,
            LedTone::Inverse => LIT_INVERSE,
        }
    }
}

/// Renders a 3×3 micro-pixel matrix inside a control well (checkbox / radio / toggle / menu).
pub(crate) fn pixel_well_3x3(pattern: [bool; 9], tone: LedTone) -> AnyElement {
    let lit = tone.lit_class();
    let px = |on: bool| {
        view()
            .app_class(Some(cn([WELL_PX, if on { lit } else { WELL_DIM }])))
            .into_element()
    };
    let row = |start: usize| {
        view()
            .app_class(Some(SharedString::from(WELL_ROW)))
            .child(px(pattern[start]))
            .child(px(pattern[start + 1]))
            .child(px(pattern[start + 2]))
    };
    view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from(WELL_3X3)))
        .child(row(0))
        .child(row(3))
        .child(row(6))
        .into_element()
}

/// Renders a compact framed 3×3 pixel-well checkbox indicator for menus, comboboxes and toggles.
pub(crate) fn matrix_check_well(checked: bool, indeterminate: bool) -> AnyElement {
    let pattern = if indeterminate {
        [false, false, false, true, true, true, false, false, false]
    } else if checked {
        [true, true, true, true, true, true, true, true, true]
    } else {
        [false; 9]
    };
    let active = checked || indeterminate;
    view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from(if active {
            WELL_BOX_LIT
        } else {
            WELL_BOX_IDLE
        })))
        .child(pixel_well_3x3(
            pattern,
            if active {
                LedTone::Primary
            } else {
                LedTone::Foreground
            },
        ))
        .into_element()
}

/// Renders a compact framed 3×3 pixel-well radio indicator (5-dot cross when selected).
pub(crate) fn matrix_radio_well(selected: bool) -> AnyElement {
    let pattern = if selected {
        [false, true, false, true, true, true, false, true, false]
    } else {
        [false; 9]
    };
    view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from(if selected {
            WELL_BOX_LIT
        } else {
            WELL_BOX_IDLE
        })))
        .child(pixel_well_3x3(
            pattern,
            if selected {
                LedTone::Primary
            } else {
                LedTone::Foreground
            },
        ))
        .into_element()
}

/// Renders a segmented physical LED bar (`segments` cells, lit up to `value` 0..=100).
pub(crate) fn segmented_led_bar(
    value: f32,
    segments: usize,
    indeterminate_head: Option<usize>,
    tone: LedTone,
    previous: Option<f32>,
) -> AnyElement {
    let count = segments.clamp(4, 32);
    let lit_count = ((value.clamp(0.0, 100.0) / 100.0) * count as f32).round() as usize;
    let ghost_count = previous
        .map(|prev| ((prev.clamp(0.0, 100.0) / 100.0) * count as f32).round() as usize)
        .unwrap_or(0);
    let lit = tone.lit_class();
    let mut row = view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from(SEG_TRACK)));
    for idx in 0..count {
        let on = match indeterminate_head {
            Some(head) => {
                let h = head % count;
                idx == h || idx == (h + 1) % count || idx == (h + 2) % count
            }
            None => idx < lit_count,
        };
        let fill = if on {
            lit
        } else if indeterminate_head.is_none() && idx < ghost_count {
            SEG_GHOST
        } else {
            SEG_DIM
        };
        row = row.child(view().app_class(Some(cn([SEG_CELL, fill]))));
    }
    row.into_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            LIT_DEFAULT,
            LIT_PRIMARY,
            LIT_DANGER,
            LIT_INVERSE,
            SEG_TRACK,
            SEG_CELL,
            SEG_DIM,
            SEG_GHOST,
            WELL_BOX_IDLE,
            WELL_BOX_LIT,
            WELL_3X3,
            WELL_ROW,
            WELL_PX,
            WELL_DIM,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
