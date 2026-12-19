//! A pixel switch on `nsh/base`'s behavior.
//!
//! The track is a 3×7 dot matrix and the thumb is a 3×3 block of those
//! dots. A change steps the thumb through the in-between detents on the
//! lattice clock (on: 1, 2, 4; off: 2, 1, 0) with the accent on the moving
//! cells, then settles on ink. `nsh/base` still owns press, keyboard,
//! disabled and accessibility behavior; its own track and thumb are hidden.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::motion::{TickRun, motion_active};

const ROOT: &str = "flex flex-row cursor-pointer items-center gap-3 border-0 bg-transparent p-0 \
    font-mono text-sm font-bold text-foreground disabled:opacity-40";
const TRACK_MD: &str = "flex h-5 w-10 shrink-0 items-center justify-center border";
const TRACK_SM: &str = "flex h-4 w-8 shrink-0 items-center justify-center border";
const TRACK_OFF: &str = "border-input bg-muted";
const TRACK_ON: &str = "border-primary bg-primary";
const GRID_MD: &str = "flex flex-col gap-0.5";
const ROW_MD: &str = "flex flex-row gap-0.5";
const GRID_SM: &str = "flex flex-col gap-[1px]";
const ROW_SM: &str = "flex flex-row gap-[1px]";
const CELL: &str = "size-0.5 shrink-0";
const CELL_OFF: &str = "bg-border";
const CELL_ON: &str = "bg-primary";
const THUMB_OFF: &str = "bg-foreground";
const THUMB_ON: &str = "bg-primary-foreground";
const THUMB_HOT: &str = "bg-primary";
const HIDDEN: &str = "hidden";
const TRACK_CELLS: usize = 7;
const THUMB_CELLS: usize = 3;
const TRACK_ROWS: usize = 3;
/// Ticks the thumb takes to step between the end detents.
const SWITCH_TICKS: u32 = 2;

/// Where the three-cell thumb starts `phase` ticks into a change. On rests
/// at cell 4, off at cell 0; the in-between detents are 1, 2 and 3.
fn thumb_start(on: bool, phase: u32) -> usize {
    if phase >= SWITCH_TICKS {
        if on { TRACK_CELLS - THUMB_CELLS } else { 0 }
    } else if on {
        if phase == 0 { 1 } else { 2 }
    } else {
        match phase {
            0 => 2,
            1 => 1,
            _ => 0,
        }
    }
}

/// Props for [`Switch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    /// Controlled on/off state.
    pub checked: Prop<Option<bool>>,
    /// Initial state when uncontrolled.
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// The visible label.
    pub label: Prop<Option<SharedString>>,
    /// Blocks interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken label, when different from the visible label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The thumb size.
    #[prop(default)]
    pub size: Prop<SwitchSize>,
}

/// The size of a [`Switch`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SwitchSize {
    /// A 20-point track.
    #[default]
    Md,
    /// A 16-point track.
    Sm,
}

/// Events emitted by [`Switch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwitchEvent {
    /// The requested next value.
    #[args(checked)]
    CheckedChange(bool),
}

/// A pixel switch with a dot-matrix track and a 3×3 thumb.
#[component]
pub fn Switch(props: SwitchProps, cx: Scope<SwitchEvent>) -> impl IntoElement {
    let own = signal(props.default_checked.get_untracked());
    let shown = computed(move || props.checked.get().unwrap_or_else(|| own.get()));
    let phase = signal(SWITCH_TICKS);
    let run = TickRun::new();
    let last = stored(shown.get_untracked());
    effect(move || {
        let value = shown.get();
        if last.replace(value) != value {
            run.play(motion_active(true), SWITCH_TICKS, move |elapsed| {
                phase.set(elapsed);
            });
        }
    });
    let label = props.label;
    let terminal = !crate::ui::foundation::dialect::Dialect::current().has_pixel();
    nsh_base::switch()
        .checked(move || shown.get())
        .disabled(props.disabled)
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| label.get())
                .unwrap_or_default()
        })
        .on_change(move |_: &bool| {
            let next = !shown.get_untracked();
            own.set(next);
            cx.emit(SwitchEvent::CheckedChange(next));
        })
        .app_class(move || {
            Some(SharedString::from(format!(
                "{ROOT} {}",
                if props.size.get() == SwitchSize::Sm {
                    "text-[11px]"
                } else {
                    "text-sm"
                }
            )))
        })
        .track_class(Some(SharedString::from(HIDDEN)))
        .thumb_class(Some(SharedString::from(HIDDEN)))
        .child(dynamic(move || {
            if terminal {
                return None;
            }
            let on = shown.get();
            let step = phase.get();
            let position = thumb_start(on, step);
            let (track, grid, row) = if props.size.get() == SwitchSize::Sm {
                (TRACK_SM, GRID_SM, ROW_SM)
            } else {
                (TRACK_MD, GRID_MD, ROW_MD)
            };
            let track_state = if on { TRACK_ON } else { TRACK_OFF };
            let unlit = if on { CELL_ON } else { CELL_OFF };
            let lit = if step < SWITCH_TICKS && !on {
                THUMB_HOT
            } else if on {
                THUMB_ON
            } else {
                THUMB_OFF
            };
            let mut dots = view()
                .accessibility_elements_hidden(true)
                .app_class(Some(SharedString::from(grid)));
            for _ in 0..TRACK_ROWS {
                let mut line = view().app_class(Some(SharedString::from(row)));
                for column in 0..TRACK_CELLS {
                    let is_thumb = column >= position && column < position + THUMB_CELLS;
                    line = line.child(
                        view().app_class(Some(cn([CELL, if is_thumb { lit } else { unlit }]))),
                    );
                }
                dots = dots.child(line);
            }
            Some(
                view()
                    .accessibility_elements_hidden(true)
                    .app_class(Some(cn([track, track_state])))
                    .child(dots)
                    .into_element(),
            )
        }))
        .child(dynamic(move || {
            label.get().map(|label| text(label).into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Switch>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!(
            "{ROOT} {TRACK_MD} {TRACK_SM} {TRACK_OFF} {TRACK_ON} {GRID_MD} {ROW_MD} {GRID_SM} \
             {ROW_SM} {CELL} {CELL_OFF} {CELL_ON} {THUMB_OFF} {THUMB_ON} {THUMB_HOT} {HIDDEN} \
             text-[11px] text-sm"
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn thumb_steps_through_the_detents() {
        assert_eq!(thumb_start(true, 0), 1);
        assert_eq!(thumb_start(true, 1), 2);
        assert_eq!(thumb_start(true, 2), 4);
        assert_eq!(thumb_start(false, 0), 2);
        assert_eq!(thumb_start(false, 1), 1);
        assert_eq!(thumb_start(false, 2), 0);
    }
}
