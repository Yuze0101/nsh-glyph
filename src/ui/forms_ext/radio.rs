//! ASCII radio buttons and their group.

use std::rc::Rc;

use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::matrix::{BLOOM_TICKS, LedTone, pixel_well_3x3, radio_well};
use crate::ui::foundation::motion::{TickRun, motion_active};

const RADIO: &str = "flex cursor-pointer flex-row items-center gap-2.5 border-0 bg-transparent p-0 \
    font-mono text-[13px] font-medium text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:text-muted-foreground";
const MARK: &str =
    "flex size-5 shrink-0 items-center justify-center border border-input bg-secondary";
const MARK_LIT: &str =
    "flex size-5 shrink-0 items-center justify-center border border-primary bg-card";
const GROUP_VERTICAL: &str = "flex flex-col gap-2";
const GROUP_HORIZONTAL: &str = "flex flex-row flex-wrap items-center gap-4";

/// The direction of a [`RadioGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum RadioGroupOrientation {
    /// Stacked options.
    #[default]
    Vertical,
    /// Options in a wrapping row.
    Horizontal,
}

impl RadioGroupOrientation {
    fn axis(self) -> Axis {
        match self {
            RadioGroupOrientation::Vertical => Axis::Vertical,
            RadioGroupOrientation::Horizontal => Axis::Horizontal,
        }
    }

    fn classes(self) -> &'static str {
        match self {
            RadioGroupOrientation::Vertical => GROUP_VERTICAL,
            RadioGroupOrientation::Horizontal => GROUP_HORIZONTAL,
        }
    }
}

#[derive(Clone)]
struct RadioGroupContext {
    value: Memo<SharedString>,
    select: Rc<dyn Fn(SharedString)>,
}

/// Props for [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioGroupProps {
    /// Controlled selected value.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Stacked or horizontal layout.
    #[prop(default)]
    pub orientation: Prop<RadioGroupOrientation>,
    /// Spoken name for the set.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The radios.
    pub children: Prop<Children>,
}

/// Events emitted by [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioGroupEvent {
    /// The selected value.
    #[args(value)]
    ValueChange(SharedString),
}

/// A set of radios that reports the selected value.
#[component]
pub fn RadioGroup(props: RadioGroupProps, cx: Scope<RadioGroupEvent>) -> impl IntoElement {
    let own = signal(props.default_value.get_untracked().unwrap_or_default());
    let shown = computed(move || props.value.get().unwrap_or_else(|| own.get()));
    provide_context(RadioGroupContext {
        value: shown,
        select: Rc::new(move |next: SharedString| {
            own.set(next.clone());
            cx.emit(RadioGroupEvent::ValueChange(next));
        }),
    });
    nsh_base::radio_group()
        .axis(Some(props.orientation.get_untracked().axis()))
        .accessibility_label(props.accessibility_label)
        .app_class(move || Some(SharedString::from(props.orientation.get().classes())))
        .child(props.children)
}

/// Props for [`Radio`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadioProps {
    /// The value this option reports.
    pub value: Prop<SharedString>,
    /// The visible label.
    pub label: Prop<Option<SharedString>>,
    /// Standalone checked state when no [`RadioGroup`] surrounds it.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Blocks interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken label, when different from the visible label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Additional content below the label.
    pub children: Prop<Children>,
}

/// Events emitted by [`Radio`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioEvent {
    /// The radio asks to be checked.
    #[args(checked)]
    CheckedChange(bool),
}

/// A single ASCII radio: `(*) SELECTED` or `( ) OPTION`.
#[component]
pub fn Radio(props: RadioProps, cx: Scope<RadioEvent>) -> impl IntoElement {
    let group = use_context::<RadioGroupContext>();
    let selected = {
        let group = group.clone();
        computed(move || {
            group.as_ref().map_or_else(
                || props.checked.get(),
                |group| group.value.get() == props.value.get(),
            )
        })
    };
    let phase = signal(BLOOM_TICKS);
    let run = TickRun::new();
    let last = stored(selected.get_untracked());
    effect(move || {
        let now = selected.get();
        if last.replace(now) != now {
            if now {
                let active = motion_active(true);
                run.play(active, 1, move |elapsed| phase.set(elapsed));
            } else {
                run.stop();
                untracked(|| phase.set(BLOOM_TICKS));
            }
        }
    });
    let label = props.label;
    let select = {
        let group = group.clone();
        move || {
            if let Some(group) = &group {
                (group.select)(props.value.get_untracked());
            }
            cx.emit(RadioEvent::CheckedChange(true));
        }
    };
    let children = props.children;
    nsh_base::radio()
        .checked(move || selected.get())
        .disabled(props.disabled)
        .accessibility_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| label.get())
                .unwrap_or_default()
        })
        .on_change(move |_: &bool| select())
        .app_class(Some(SharedString::from(RADIO)))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(dynamic(move || {
                    if !Dialect::current().has_pixel() {
                        return None;
                    }
                    let selected_value = selected.get();
                    let step = phase.get();
                    Some(
                        view()
                            .app_class(Some(SharedString::from(if selected_value {
                                MARK_LIT
                            } else {
                                MARK
                            })))
                            .child(pixel_well_3x3(
                                radio_well(selected_value, step),
                                if selected_value {
                                    LedTone::Primary
                                } else {
                                    LedTone::Foreground
                                },
                            ))
                            .into_element(),
                    )
                }))
                .child(dynamic(move || {
                    label.get().map(|label| text(label).into_element())
                }))
                .child(children),
        )
}

/// The reference library's name for one radio option.
#[component]
pub fn RadioGroupItem(props: RadioProps, cx: Scope<RadioEvent>) -> impl IntoElement {
    Radio::element(props).on_event(move |event: &RadioEvent| cx.emit(event.clone()))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<RadioGroup>();
    registry.register::<Radio>();
    registry.register::<RadioGroupItem>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!(
            "{RADIO} {MARK} {} {}",
            RadioGroupOrientation::Vertical.classes(),
            RadioGroupOrientation::Horizontal.classes()
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
