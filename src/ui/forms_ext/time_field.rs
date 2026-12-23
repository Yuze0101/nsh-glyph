//! A square terminal time-of-day field on `nsh/base`'s segment editing.

use nsh_core::prelude::*;

pub use nsh_base::{HourCycle, TimeFieldSegmentEntry, TimeOfDay, TimePrecision, TimeSegment};

use crate::cn::cn;
use crate::ui::foundation::style::sx;

const ROOT: &str = sx![
    "flex h-9 w-fit items-center gap-2",
    square,
    "border",
    input_line,
    card_bg,
    "px-3",
    mono,
    body,
    ink,
    focus_within_ring_accent,
    disabled_line,
    disabled_bg,
    disabled_ink,
];
const LABEL: &str = sx!["shrink-0", mono, meta, "font-bold", muted_ink];
const FIELD: &str = sx!["flex flex-row items-center", mono, body, ink];
const SEGMENT: &str = sx![
    "flex h-6 items-center justify-center",
    square,
    "border",
    input_line,
    canvas_bg,
    "px-1",
    mono,
    body,
    "font-bold",
    ink,
    focus_only_border_signal,
    focus_signal_bg,
    focus_on_signal,
    disabled_line,
    disabled_bg,
    disabled_ink,
];
const SEPARATOR: &str = sx!["px-1", mono, body, "font-bold", muted_ink];
const DEFAULT_LABEL: &str = "Time";
const DEFAULT_ACCESSIBILITY_LABEL: &str = "Time";

fn clean_label(label: Option<&SharedString>) -> Option<&str> {
    label
        .map(SharedString::as_ref)
        .map(str::trim)
        .filter(|label| !label.is_empty())
}

fn visible_label(label: Option<&SharedString>) -> SharedString {
    let label = clean_label(label).unwrap_or(DEFAULT_LABEL);
    SharedString::from(format!("{label} ::"))
}

fn accessible_name(
    accessibility_label: Option<&SharedString>,
    label: Option<&SharedString>,
) -> SharedString {
    let name = clean_label(accessibility_label)
        .or_else(|| clean_label(label))
        .unwrap_or(DEFAULT_ACCESSIBILITY_LABEL);
    SharedString::from(name.to_owned())
}

mod control {
    use super::*;

    /// Props for [`TimeField`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct TimeFieldProps {
        /// Controlled time; when unset, the field keeps its own.
        pub value: Prop<Option<TimeOfDay>>,
        /// Initial time when uncontrolled.
        #[prop(default)]
        pub default_value: Prop<TimeOfDay>,
        /// Earliest allowed time.
        pub min: Prop<Option<TimeOfDay>>,
        /// Latest allowed time.
        pub max: Prop<Option<TimeOfDay>>,
        /// Smallest unit the field edits.
        #[prop(default)]
        pub precision: Prop<TimePrecision>,
        /// Whether hours use a 24-hour or 12-hour clock.
        #[prop(default)]
        pub hour_cycle: Prop<HourCycle>,
        /// Blocks focus and editing.
        #[prop(default)]
        pub disabled: Prop<bool>,
        /// Spoken field name when no visible label is associated.
        pub accessibility_label: Prop<Option<SharedString>>,
        /// Visible terminal label; defaults to `TIME`.
        pub label: Prop<Option<SharedString>>,
    }

    /// Events emitted by [`TimeField`].
    #[derive(Debug, Clone, PartialEq, Event)]
    pub enum TimeFieldEvent {
        /// The user changed the time.
        #[args(value)]
        Change(TimeOfDay),
    }

    /// A bordered terminal row with an ASCII label and segment time editing.
    #[component]
    pub fn TimeField(props: TimeFieldProps, cx: Scope<TimeFieldEvent>) -> impl IntoElement {
        let label = props.label;
        view()
            .disabled(props.disabled)
            .app_class(Some(cn([ROOT])))
            .child(
                text(move || visible_label(label.get().as_ref()))
                    .accessibility_elements_hidden(true)
                    .app_class(Some(cn([LABEL]))),
            )
            .child(
                nsh_base::time_field()
                    .value(props.value)
                    .default_value(props.default_value)
                    .min(props.min)
                    .max(props.max)
                    .precision(props.precision)
                    .hour_cycle(props.hour_cycle)
                    .disabled(props.disabled)
                    .accessibility_label(move || {
                        Some(accessible_name(
                            props.accessibility_label.get().as_ref(),
                            label.get().as_ref(),
                        ))
                    })
                    .app_class(Some(cn([FIELD])))
                    .segment_class(Some(cn([SEGMENT])))
                    .separator_class(Some(cn([SEPARATOR])))
                    .on_change(move |value: &TimeOfDay| cx.emit(TimeFieldEvent::Change(*value))),
            )
    }
}

pub use control::{TimeField, TimeFieldElement, TimeFieldEvent, TimeFieldProps};

/// A time field starting at `default_value`.
pub fn time_field(default_value: TimeOfDay) -> TimeFieldElement {
    control::time_field().default_value(default_value)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<TimeField>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([ROOT, LABEL, FIELD, SEGMENT, SEPARATOR]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn labels_default_to_terminal_text_with_a_spoken_name() {
        assert_eq!(visible_label(None).as_ref(), "Time ::");
        assert_eq!(accessible_name(None, None).as_ref(), "Time");

        let label = SharedString::from("START");
        let accessibility_label = SharedString::from("Start time");
        assert_eq!(visible_label(Some(&label)).as_ref(), "START ::");
        assert_eq!(
            accessible_name(Some(&accessibility_label), Some(&label)).as_ref(),
            "Start time"
        );
        assert_eq!(
            accessible_name(None, Some(&label)).as_ref(),
            "START",
            "a visible label remains a fallback accessible name"
        );
    }
}
