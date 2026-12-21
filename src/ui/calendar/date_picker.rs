//! An ASCII date picker on `nsh/base`'s calendar, popup and time behavior.

use nsh_base::{
    DatePickerEvent as BaseDatePickerEvent, DatePickerValue, DateRangePreset, DateTime, HourCycle,
    Matcher, OpenChangeReason, PickedDate, TimeOfDay, TimePrecision,
    date_picker as base_date_picker,
};
use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

use super::view::{CalendarCaptionLayout, item_classes, render_entry};

const ROOT: &str = "flex w-fit flex-row items-stretch font-mono text-foreground";
const TRIGGER: &str = "inline-flex h-9 min-w-44 cursor-pointer items-center justify-between gap-3 \
    border border-input bg-card px-3 font-mono text-[13px] font-bold \
    text-foreground hover:border-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground \
    disabled:border-border";
const TRIGGER_META: &str = "text-[11px] text-muted-foreground";
const POPUP: &str = "border border-border bg-popover p-2 font-mono text-popover-foreground";
const CONTENT: &str = "flex flex-col gap-2";
const PRESETS: &str = "flex flex-col";
const PRESET: &str = "flex min-h-8 items-center border-b border-border px-2 py-1 \
    text-left font-mono text-[13px] font-bold text-foreground last:border-b-0 \
    hover:bg-accent hover:text-accent-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const PRESET_DESCRIPTION: &str = "font-mono text-[11px] text-muted-foreground";
const CALENDAR: &str = "border-t border-border pt-2";
const MONTH: &str = "flex min-w-0 flex-1 flex-col gap-1";

const TIME: &str = "flex flex-row items-center justify-between gap-3 border-t border-border pt-2";
const TIME_LABEL: &str = "font-mono text-[11px] font-bold \
    text-muted-foreground";
const TIME_FIELD: &str = "flex flex-row items-center border border-input bg-background px-2 py-1";
const SEGMENT: &str = "font-mono text-[13px] text-foreground focus:bg-primary \
    focus:text-primary-foreground disabled:bg-muted disabled:text-muted-foreground";
const SEPARATOR: &str = "px-0.5 font-mono text-[13px] text-muted-foreground";
const CLEAR: &str = "inline-flex h-9 w-9 items-center justify-center border border-l-0 \
    border-input bg-card font-mono text-[13px] font-bold text-foreground \
    hover:border-destructive hover:bg-destructive hover:text-background \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

/// The visible value on a date picker's trigger.
fn value_label(value: DateTime, with_time: bool) -> SharedString {
    let format = if with_time {
        "%Y-%m-%d %H:%M"
    } else {
        "%Y-%m-%d"
    };
    value
        .format(format)
        .unwrap_or_else(|| SharedString::from("Not set"))
}

/// Props for [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DatePickerProps {
    /// Controlled date, range or date and time.
    #[prop(default)]
    pub value: Prop<DatePickerValue>,
    /// The value before the user picks one.
    #[prop(default)]
    pub default_value: Prop<DateTime>,
    /// Picks a start and an end.
    #[prop(default)]
    pub range: Prop<bool>,
    /// Controlled popup state.
    pub open: Prop<Option<bool>>,
    /// Opens at first when `open` is not set.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Makes the trigger inert.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Visible prefix, `DATE` by default.
    pub label: Prop<Option<SharedString>>,
    /// Spoken name for the trigger.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// How screen readers read the value.
    pub date_format: Prop<Option<SharedString>>,
    /// Adds an editable time and chooses its precision.
    pub time_precision: Prop<Option<TimePrecision>>,
    /// Twelve- or twenty-four-hour editing.
    #[prop(default)]
    pub hour_cycle: Prop<HourCycle>,
    /// Time applied before the user edits one.
    pub default_time: Prop<Option<TimeOfDay>>,
    /// Shows a clear control while there is a value.
    #[prop(default)]
    pub cleanable: Prop<bool>,
    /// Shortcuts shown before the calendar.
    #[prop(default)]
    pub presets: Prop<Vec<DateRangePreset>>,
    /// Side-by-side months.
    #[prop(default = 1)]
    pub number_of_months: Prop<u32>,
    /// First weekday, `0` Sunday.
    #[prop(default)]
    pub first_day_of_week: Prop<u32>,
    /// Dates that cannot be chosen.
    pub disabled_matcher: Prop<Option<Matcher>>,
    /// Popup side on desktop.
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Popup alignment on desktop.
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Gap between trigger and popup.
    #[prop(default)]
    pub offset: Prop<Points>,
    /// The app's trigger, when the built-in ASCII trigger is not enough.
    pub trigger: Prop<Option<Slot>>,
    /// Content above the presets and calendar.
    pub header: Prop<Option<Slot>>,
    /// Content below the calendar, such as Cancel and Apply.
    pub footer: Prop<Option<Slot>>,
}

/// Events emitted by [`DatePicker`].
#[derive(Debug, Clone, PartialEq, Event)]
#[non_exhaustive]
pub enum DatePickerEvent {
    /// The user changed the value.
    #[args(value)]
    Change(PickedDate),
    /// The user picked a range's start.
    #[args(value)]
    ChangeStart(PickedDate),
    /// The popup opened or closed.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
    /// The popup became visible.
    Open,
    /// The popup is gone.
    Close,
    /// The user dismissed the popup without choosing.
    Cancel,
}

/// A square date field that opens `nsh/base`'s calendar popup.
#[component]
pub fn DatePicker(props: DatePickerProps, cx: Scope<DatePickerEvent>) -> impl IntoElement {
    let own = signal(props.default_value.get_untracked());
    let shown = move || match props.value.get() {
        DatePickerValue::Controlled(value) => value,
        DatePickerValue::Uncontrolled => own.get(),
    };
    let trigger = props
        .trigger
        .get()
        .is_some()
        .then(|| props.trigger.place(|slot| slot).into_element());
    let trigger = trigger.unwrap_or_else(|| {
        let label = props.label;
        let time_precision = props.time_precision;
        view()
            .app_class(Some(SharedString::from(TRIGGER)))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(dynamic(move || {
                        text(label.get().unwrap_or_else(|| SharedString::from("DATE")))
                            .app_class(Some(SharedString::from(TRIGGER_META)))
                    }))
                    .child(text(move || {
                        value_label(shown(), time_precision.get().is_some())
                    })),
            )
            .when(Dialect::current().has_pixel(), |v| {
                v.child(pixel_icon_inline(
                    "calendar",
                    PixelIconSize::Sm,
                    PixelIconTone::Muted,
                ))
            })
            .into_element()
    });
    let header = props.header.place(|slot| slot);
    let footer = props.footer.place(|slot| slot);
    base_date_picker()
        .value(props.value)
        .default_value(props.default_value)
        .range(props.range)
        .open(props.open)
        .default_open(props.default_open)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .date_format(props.date_format)
        .time_precision(props.time_precision)
        .hour_cycle(props.hour_cycle)
        .default_time(props.default_time)
        .cleanable(props.cleanable)
        .presets(props.presets)
        .number_of_months(props.number_of_months)
        .first_day_of_week(props.first_day_of_week)
        .disabled_matcher(props.disabled_matcher)
        .placement(props.placement)
        .align(props.align)
        .offset(props.offset)
        .popup_class(Some(SharedString::from(POPUP)))
        .content_class(Some(SharedString::from(CONTENT)))
        .presets_class(Some(SharedString::from(PRESETS)))
        .preset_class(Some(SharedString::from(PRESET)))
        .preset_description_class(Some(SharedString::from(PRESET_DESCRIPTION)))
        .calendar_class(Some(SharedString::from(CALENDAR)))
        .month_class(Some(SharedString::from(MONTH)))
        .item_class(Some(item_classes(true)))
        .render_item(move |entry: &nsh_base::CalendarEntry| {
            render_entry(entry, CalendarCaptionLayout::Label)
        })
        .time_class(Some(SharedString::from(TIME)))
        .time_label(
            text(String::from("TIME"))
                .app_class(Some(SharedString::from(TIME_LABEL)))
                .accessibility_elements_hidden(true),
        )
        .time_field_class(Some(SharedString::from(TIME_FIELD)))
        .segment_class(Some(SharedString::from(SEGMENT)))
        .separator_class(Some(SharedString::from(SEPARATOR)))
        .time_accessibility_label(Some(SharedString::from("Time")))
        .clear_button_class(Some(SharedString::from(CLEAR)))
        .clear_button(pixel_icon_inline(
            "close",
            PixelIconSize::Xs,
            PixelIconTone::Muted,
        ))
        .clear_button_accessibility_label(Some(SharedString::from("Clear date")))
        .trigger(trigger)
        .header(header)
        .footer(footer)
        .on_change(move |picked: &PickedDate| {
            own.set(picked.value);
            cx.emit(DatePickerEvent::Change(*picked));
        })
        .on_change_start(move |picked: &PickedDate| {
            cx.emit(DatePickerEvent::ChangeStart(*picked));
        })
        .on_open_change(move |event: &BaseDatePickerEvent| {
            if let BaseDatePickerEvent::OpenChange(open, reason) = event {
                cx.emit(DatePickerEvent::OpenChange(*open, *reason));
            }
        })
        .on_open(move || cx.emit(DatePickerEvent::Open))
        .on_close(move || cx.emit(DatePickerEvent::Close))
        .on_cancel(move || cx.emit(DatePickerEvent::Cancel))
        .app_class(Some(SharedString::from(ROOT)))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<DatePicker>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            TRIGGER,
            TRIGGER_META,
            POPUP,
            CONTENT,
            PRESETS,
            PRESET,
            PRESET_DESCRIPTION,
            CALENDAR,
            MONTH,
            TIME,
            TIME_LABEL,
            TIME_FIELD,
            SEGMENT,
            SEPARATOR,
            CLEAR,
        ]
        .join(" ");
        let all = format!("{all} {}", item_classes(true));
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn value_label_distinguishes_empty_dates() {
        assert_eq!(value_label(DateTime::default(), false).as_ref(), "Not set");
    }
}
