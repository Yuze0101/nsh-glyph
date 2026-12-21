//! A month grid calendar on `nsh/base`'s date selection behavior.

use nsh_base::{
    CalendarEntry, CalendarItemKind, CalendarValue, Date, Matcher, calendar as base_calendar,
};
use nsh_core::prelude::*;

use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

use crate::cn::cn;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

const ROOT: &str = "flex w-fit min-w-0 flex-col gap-3 p-3 \
    font-mono text-foreground";
const HEADER: &str = "flex h-8 w-full items-center justify-center";
const BODY: &str = "relative flex w-full flex-col gap-4";
const MONTH: &str = "flex w-full flex-col -mt-2";
const ROW: &str = "mt-2 w-full";
const NAV: &str = "inline-flex size-8 shrink-0 cursor-pointer select-none items-center \
    justify-center rounded-none p-0 text-foreground \
    hover:bg-accent hover:text-accent-foreground focus-visible:z-10 focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none \
    disabled:bg-muted disabled:text-muted-foreground";
const CAPTION: &str = "px-1 font-mono text-[13px] font-bold";
const WEEKDAY: &str = "min-w-0 flex-1 py-1 text-center font-mono text-[11px] font-normal \
    uppercase tracking-[0.12em] text-muted-foreground select-none";
const DAY: &str = "inline-flex aspect-square w-full min-w-8 shrink-0 items-center \
    justify-center font-mono text-[13px] font-bold leading-none outline-none \
    group-hover:bg-accent group-hover:text-accent-foreground \
    group-selected:bg-primary group-selected:text-primary-foreground \
    group-data-range-start:bg-primary group-data-range-start:text-primary-foreground \
    group-data-range-end:bg-primary group-data-range-end:text-primary-foreground \
    group-data-range-middle:bg-accent group-data-range-middle:text-accent-foreground \
    group-data-range-preview-start:bg-primary group-data-range-preview-start:text-primary-foreground \
    group-data-range-preview-end:bg-primary group-data-range-preview-end:text-primary-foreground \
    group-data-range-preview-middle:bg-accent group-data-range-preview-middle:text-accent-foreground \
    focus-visible:z-10 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const PICKER: &str = "inline-flex h-8 w-full items-center justify-center gap-2 rounded-none \
    px-2 font-mono text-[13px] font-bold text-foreground \
    hover:bg-accent hover:text-accent-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none \
    disabled:bg-muted disabled:text-muted-foreground group-selected:bg-primary \
    group-selected:text-primary-foreground";

/// What a press picks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CalendarMode {
    /// One date.
    #[default]
    Single,
    /// A start and an end.
    Range,
}

/// How the month title is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CalendarCaptionLayout {
    /// Month and year toggles in a single heading.
    #[default]
    Label,
    /// Month and year toggles as separate bracketed controls.
    Dropdown,
}

/// Props for [`Calendar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalendarProps {
    /// Controlled date or range.
    #[prop(default)]
    pub value: Prop<CalendarValue>,
    /// Initial date when uncontrolled.
    #[prop(default)]
    pub default_selected: Prop<Date>,
    /// Single or range selection.
    #[prop(default)]
    pub mode: Prop<CalendarMode>,
    /// Caption presentation.
    #[prop(default)]
    pub caption_layout: Prop<CalendarCaptionLayout>,
    /// Shows days from the adjacent months.
    #[prop(default = true)]
    pub show_outside_days: Prop<bool>,
    /// Number of side-by-side months.
    #[prop(default = 1)]
    pub number_of_months: Prop<u32>,
    /// First weekday, `0` Sunday.
    #[prop(default)]
    pub week_starts_on: Prop<u32>,
    /// Dates that cannot be selected.
    pub disabled_matcher: Prop<Option<Matcher>>,
    /// Spoken label for the previous-month control.
    pub previous_accessibility_label: Prop<Option<SharedString>>,
    /// Spoken label for the next-month control.
    pub next_accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Calendar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CalendarEvent {
    /// A date, or a range's end, was selected.
    #[args(value)]
    Select(Date),
}

pub(crate) fn item_classes(show_outside_days: bool) -> SharedString {
    cn([
        "group relative flex items-center justify-center p-0 text-center select-none \
         first:mr-auto last:ml-auto \
         disabled:text-muted-foreground \
         data-range-start:bg-accent data-range-start:text-accent-foreground \
         data-range-middle:bg-accent data-range-middle:text-accent-foreground \
         data-range-end:bg-accent data-range-end:text-accent-foreground \
         data-range-preview-start:bg-accent data-range-preview-start:text-accent-foreground \
         data-range-preview-middle:bg-accent data-range-preview-middle:text-accent-foreground \
         data-range-preview-end:bg-accent data-range-preview-end:text-accent-foreground \
         focus-visible:z-10 focus-visible:outline-none focus-visible:ring-2 \
         focus-visible:ring-ring",
        if show_outside_days {
            "data-outside:text-muted-foreground"
        } else {
            "data-outside:invisible"
        },
    ])
}

pub(crate) fn render_entry(entry: &CalendarEntry, layout: CalendarCaptionLayout) -> AnyElement {
    let class = |value: &str| Some(SharedString::from(value.to_owned()));
    match entry.kind {
        CalendarItemKind::Previous => view()
            .app_class(class(NAV))
            .child(pixel_icon_inline(
                "chevron-left",
                PixelIconSize::Sm,
                PixelIconTone::Inherit,
            ))
            .into_element(),
        CalendarItemKind::Next => view()
            .app_class(class(NAV))
            .child(pixel_icon_inline(
                "chevron-right",
                PixelIconSize::Sm,
                PixelIconTone::Inherit,
            ))
            .into_element(),
        CalendarItemKind::MonthToggle | CalendarItemKind::YearToggle => {
            let value = if entry.kind == CalendarItemKind::MonthToggle {
                MONTHS[(entry.value.clamp(1, 12) - 1) as usize].to_owned()
            } else {
                entry.value.to_string()
            };
            let value = match layout {
                CalendarCaptionLayout::Label => value,
                CalendarCaptionLayout::Dropdown => format!("[{value}]"),
            };
            text(value).app_class(class(CAPTION)).into_element()
        }
        CalendarItemKind::Weekday => text(WEEKDAYS[(entry.value.clamp(0, 6)) as usize])
            .app_class(class(WEEKDAY))
            .into_element(),
        CalendarItemKind::Day => view()
            .app_class(class(DAY))
            .child(text(entry.value.to_string()))
            .into_element(),
        CalendarItemKind::Month => view()
            .app_class(class(PICKER))
            .child(text(&MONTHS[(entry.value.clamp(1, 12) - 1) as usize][..3]))
            .into_element(),
        CalendarItemKind::Year => view()
            .app_class(class(PICKER))
            .child(text(entry.value.to_string()))
            .into_element(),
    }
}

/// A month grid to select one date or a range.
#[component]
pub fn Calendar(props: CalendarProps, cx: Scope<CalendarEvent>) -> impl IntoElement {
    let layout = props.caption_layout;
    let outside = props.show_outside_days;
    base_calendar()
        .value(props.value)
        .default_value(props.default_selected)
        .range(move || props.mode.get() == CalendarMode::Range)
        .number_of_months(props.number_of_months)
        .first_day_of_week(props.week_starts_on)
        .disabled_matcher(props.disabled_matcher)
        .previous_accessibility_label(move || {
            Some(
                props
                    .previous_accessibility_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Previous month")),
            )
        })
        .next_accessibility_label(move || {
            Some(
                props
                    .next_accessibility_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Next month")),
            )
        })
        .header_class(Some(SharedString::from(HEADER)))
        .body_class(Some(SharedString::from(BODY)))
        .month_class(Some(SharedString::from(MONTH)))
        .row_class(Some(SharedString::from(ROW)))
        .item_class(move || Some(item_classes(outside.get())))
        .render_item(move |entry: &CalendarEntry| render_entry(entry, layout.get()))
        .on_change(move |date: &Date| cx.emit(CalendarEvent::Select(*date)))
        .app_class(Some(SharedString::from(ROOT)))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Calendar>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            ROOT,
            HEADER,
            BODY,
            MONTH,
            ROW,
            NAV,
            CAPTION,
            WEEKDAY,
            DAY,
            PICKER,
            item_classes(true).as_ref(),
            item_classes(false).as_ref(),
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
