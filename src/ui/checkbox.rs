//! An ASCII checkbox on `nsh/base`'s behavior.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::matrix::{BLOOM_TICKS, LedTone, checkbox_well, pixel_well_3x3};
use crate::ui::foundation::motion::{TickRun, motion_active};

const ROOT: &str = "flex flex-row cursor-pointer items-center gap-2.5 border-0 bg-transparent p-0 \
    font-mono text-[13px] font-medium text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:text-muted-foreground";
const INDICATOR: &str =
    "flex size-5 shrink-0 items-center justify-center border border-input bg-secondary";
const INDICATOR_LIT: &str =
    "flex size-5 shrink-0 items-center justify-center border border-primary bg-card";

/// Props for [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// Controlled checked state.
    pub checked: Prop<Option<bool>>,
    /// Initial state when uncontrolled.
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// The visible label.
    pub label: Prop<Option<SharedString>>,
    /// Blocks interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Neither checked nor unchecked, shown as `[-]`.
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// The value fails the app's checks.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Spoken label, when different from the visible label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// What checking it does, for screen readers.
    pub accessibility_hint: Prop<Option<SharedString>>,
    /// How far outside its bounds presses still count.
    #[prop(default)]
    pub hit_slop: Prop<EdgeInsets>,
}

/// Events emitted by [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    /// The requested next value.
    #[args(checked)]
    CheckedChange(bool),
}

/// A square ASCII checkbox: `[x] READY`.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    let own = signal(props.default_checked.get_untracked());
    let shown = computed(move || props.checked.get().unwrap_or_else(|| own.get()));
    let phase = signal(BLOOM_TICKS);
    let run = TickRun::new();
    let last = stored(shown.get_untracked());
    effect(move || {
        let value = shown.get();
        if last.replace(value) != value {
            run.play(motion_active(true), BLOOM_TICKS, move |elapsed| {
                phase.set(elapsed);
            });
        }
    });
    let label = props.label;
    view().optional_hint(props.accessibility_hint).child(
        nsh_base::checkbox()
            .checked(move || shown.get())
            .indeterminate(props.indeterminate)
            .disabled(props.disabled)
            .invalid(props.invalid)
            .hit_slop(props.hit_slop)
            .accessibility_label(move || {
                props
                    .accessibility_label
                    .get()
                    .or_else(|| label.get())
                    .unwrap_or_default()
            })
            .on_change(move |_: &bool| {
                let next = props.indeterminate.get_untracked() || !shown.get_untracked();
                own.set(next);
                cx.emit(CheckboxEvent::CheckedChange(next));
            })
            .app_class(Some(SharedString::from(ROOT)))
            .indicator_class(move || {
                let base = if shown.get() || props.indeterminate.get() {
                    INDICATOR_LIT
                } else {
                    INDICATOR
                };
                Some(cn([
                    base,
                    if props.disabled.get() {
                        "border-border bg-muted text-muted-foreground"
                    } else {
                        ""
                    },
                    if props.invalid.get() {
                        "border-destructive"
                    } else {
                        ""
                    },
                ]))
            })
            .indicator(dynamic(move || {
                if !Dialect::current().has_pixel() {
                    return None;
                }
                let checked = shown.get();
                let step = phase.get();
                Some(
                    if props.indeterminate.get() {
                        pixel_well_3x3(
                            [false, false, false, true, true, true, false, false, false],
                            LedTone::Primary,
                        )
                    } else if step < BLOOM_TICKS {
                        pixel_well_3x3(checkbox_well(checked, step), LedTone::Primary)
                    } else {
                        pixel_well_3x3(
                            checkbox_well(checked, BLOOM_TICKS),
                            if checked {
                                LedTone::Primary
                            } else {
                                LedTone::Foreground
                            },
                        )
                    }
                    .into_element(),
                )
            }))
            .child(dynamic(move || {
                label.get().map(|label| text(label).into_element())
            })),
    )
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Checkbox>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!(
            "{} {} {}",
            super::ROOT,
            super::INDICATOR,
            super::INDICATOR_LIT
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
