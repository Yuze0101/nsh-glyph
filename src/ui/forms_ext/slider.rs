//! A pixel slider on `nsh/base`'s adjustable behavior.

use nsh_base::{SliderThumbContext, SliderValue};
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{Glow, Rung, motion_active};

const ROOT: &str = "flex w-full items-center select-none disabled:text-muted-foreground";
const ROOT_VERTICAL: &str = "h-full min-h-44 w-auto flex-col";
const ROOT_TERMINAL: &str = "flex w-full flex-col select-none";
const ROOT_VERTICAL_TERMINAL: &str = "flex h-full flex-row select-none";
const ROOT_COLUMN: &str = "flex w-full min-w-0 select-none flex-col gap-1";
const TRACK_WRAP: &str = "relative w-full min-w-0";
const TICKS: &str = "pointer-events-none absolute inset-0";
const TICK: &str = "absolute h-3 w-px -translate-y-1/2 bg-background";
const TICK_ACTIVE: &str = "bg-foreground";
const LABELS: &str = "relative h-5 w-full";
const LABEL: &str = "absolute top-0 max-w-[72px] truncate whitespace-nowrap font-mono text-[10px]";
const LABEL_MUTED: &str = "text-muted-foreground";
const LABEL_ACTIVE: &str = "font-bold text-foreground";
const VALUE_BUBBLE: &str = "pointer-events-none absolute -translate-x-1/2 whitespace-nowrap \
    border border-border bg-card px-1.5 py-0.5 font-mono text-[10px] font-bold text-foreground";
const VALUE_TERMINAL: &str = "font-mono text-[11px] font-bold text-foreground";
const TRACK: &str = "flex flex-1 items-center";
const TRACK_VERTICAL: &str = "flex-col self-stretch";
const RAIL: &str = "relative grow border border-input bg-secondary \
    disabled:border-border disabled:bg-muted disabled:text-muted-foreground";
const RAIL_HORIZONTAL: &str = "h-2.5 w-full";
const RAIL_VERTICAL: &str = "h-full w-2.5";
const RANGE: &str = "absolute bg-primary disabled:bg-muted disabled:text-muted-foreground";
const RANGE_HORIZONTAL: &str = "h-full";
const RANGE_VERTICAL: &str = "w-full";
const THUMB_BASE: &str = "block h-5 w-3 shrink-0 border \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:border-border disabled:bg-muted disabled:text-muted-foreground";
const THUMB: &str = "border-foreground bg-card";
const THUMB_HOT: &str = "border-primary bg-primary";
const THUMB_LIT: &str = "border-foreground bg-foreground";
const THUMB_COOL: &str = "border-muted-foreground bg-muted";

/// The direction of a [`Slider`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SliderOrientation {
    /// Left to right.
    #[default]
    Horizontal,
    /// Bottom to top.
    Vertical,
}

impl SliderOrientation {
    fn axis(self) -> Axis {
        match self {
            SliderOrientation::Horizontal => Axis::Horizontal,
            SliderOrientation::Vertical => Axis::Vertical,
        }
    }
}

fn classes(orientation: SliderOrientation) -> [&'static str; 5] {
    match orientation {
        SliderOrientation::Horizontal => [ROOT, TRACK, RAIL, RANGE, THUMB_BASE],
        SliderOrientation::Vertical => [
            ROOT_VERTICAL,
            TRACK_VERTICAL,
            RAIL_VERTICAL,
            RANGE_VERTICAL,
            THUMB_BASE,
        ],
    }
}

fn effective_marks(
    marks: &[SliderMark],
    step_labels: &[SharedString],
    min: f64,
    max: f64,
    step: f64,
) -> Vec<SliderMark> {
    if !marks.is_empty() {
        return marks.to_vec();
    }
    if step_labels.is_empty() {
        return Vec::new();
    }
    let span = (max - min).max(0.0);
    let step = if step > 0.0 {
        step
    } else if step_labels.len() > 1 {
        span / (step_labels.len() - 1) as f64
    } else {
        span.max(1.0)
    };
    step_labels
        .iter()
        .enumerate()
        .filter_map(|(index, label)| {
            let value = min + index as f64 * step;
            (value <= max + 1e-6).then(|| SliderMark {
                value: value.min(max),
                label: Some(label.clone()),
            })
        })
        .collect()
}

fn fraction_of(value: f64, min: f64, max: f64) -> f32 {
    let span = max - min;
    if span.abs() < f64::EPSILON {
        return 0.0;
    }
    ((value - min) / span).clamp(0.0, 1.0) as f32
}

fn format_value(value: f64) -> SharedString {
    if !value.is_finite() {
        return SharedString::from("");
    }
    let rounded = value.round();
    if (value - rounded).abs() < 1e-6 {
        return SharedString::from(format!("{}", rounded as i64));
    }
    let text = format!("{value:.2}");
    SharedString::from(text.trim_end_matches('0').trim_end_matches('.').to_owned())
}

fn value_text(value: f64, explicit: Option<&SharedString>, marks: &[SliderMark]) -> SharedString {
    if let Some(label) = explicit {
        return label.clone();
    }
    if let Some(mark) = marks.iter().find(|mark| (mark.value - value).abs() <= 1e-6)
        && let Some(label) = &mark.label
    {
        return label.clone();
    }
    format_value(value)
}

fn bubble_visible(
    show: Option<bool>,
    marks: &[SliderMark],
    step_labels: &[SharedString],
    value_label: Option<&SharedString>,
) -> bool {
    show.unwrap_or(!marks.is_empty() || !step_labels.is_empty() || value_label.is_some())
}

fn is_active_mark(mark: f64, value: SliderValue) -> bool {
    match value {
        SliderValue::Single(v) => (mark - v).abs() <= 1e-6,
        SliderValue::Range(start, end) => mark >= start - 1e-6 && mark <= end + 1e-6,
    }
}

/// One tick mark along a [`Slider`].
#[derive(Debug, Clone, PartialEq, JsObject)]
#[non_exhaustive]
pub struct SliderMark {
    /// Position in the slider's value space.
    pub value: f64,
    /// Optional text under the tick and in the current-value bubble.
    #[prop(skip_none)]
    pub label: Option<SharedString>,
}

impl SliderMark {
    /// A tick mark at `value`, with an optional label.
    pub fn new(value: f64, label: Option<SharedString>) -> Self {
        Self { value, label }
    }
}

/// Props for [`Slider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    /// Controlled value or range.
    pub value: Prop<Option<SliderValue>>,
    /// Initial value or range.
    #[prop(default)]
    pub default_value: Prop<SliderValue>,
    /// Smallest value.
    #[prop(default)]
    pub min: Prop<f64>,
    /// Largest value.
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// Snap step.
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// Layout direction.
    #[prop(default)]
    pub orientation: Prop<SliderOrientation>,
    /// Blocks changes.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Labelled tick marks along the track. Horizontal sliders draw ticks
    /// on the rail and labels beneath; vertical sliders ignore marks.
    #[prop(default)]
    pub marks: Prop<Vec<SliderMark>>,
    /// Shorthand labels for each step from `min` to `max`; ignored when
    /// `marks` is non-empty.
    #[prop(default)]
    pub step_labels: Prop<Vec<SharedString>>,
    /// Explicit text for the current-value bubble; overrides matching
    /// mark or step labels.
    #[prop(default)]
    pub value_label: Prop<Option<SharedString>>,
    /// Shows the current-value bubble. Defaults to on when marks, step
    /// labels or `value_label` are present.
    #[prop(default)]
    pub show_value: Prop<Option<bool>>,
}

/// Events emitted by [`Slider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    /// The value changed.
    #[args(value)]
    Change(SliderValue),
    /// The interaction ended.
    #[args(value)]
    ChangeEnd(SliderValue),
}

/// A square-cornered slider with optional tick marks, step labels and a
/// current-value bubble.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let orientation = props.orientation.get_untracked();
    let classes = classes(orientation);
    let root_terminal = match orientation {
        SliderOrientation::Horizontal => ROOT_TERMINAL,
        SliderOrientation::Vertical => ROOT_VERTICAL_TERMINAL,
    };
    let glow = Glow::new();
    let controlled = props.value;
    let current = signal(props.default_value.get_untracked());
    let current_value = move || controlled.get().unwrap_or_else(|| current.get());
    let min = props.min;
    let max = props.max;
    let step = props.step;
    let marks_prop = props.marks;
    let step_labels_prop = props.step_labels;
    let value_label_prop = props.value_label;
    let show_value_prop = props.show_value;
    let bubble_visible_now = move || {
        bubble_visible(
            show_value_prop.get(),
            &marks_prop.get(),
            &step_labels_prop.get(),
            value_label_prop.get().as_ref(),
        )
    };
    let slider = nsh_base::slider()
        .default_value(props.default_value)
        .min(min)
        .max(max)
        .step(step)
        .axis(orientation.axis())
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .on_change(move |value: &SliderValue| {
            current.set(*value);
            glow.pulse(motion_active(true));
            cx.emit(SliderEvent::Change(*value));
        })
        .on_change_end(move |value: &SliderValue| cx.emit(SliderEvent::ChangeEnd(*value)))
        .render_thumb(move |context: &SliderThumbContext| {
            let start = context.start;
            view()
                .app_class(Some(SharedString::from(VALUE_BUBBLE)))
                .style_with(|s| s.bottom(px(24.0)).left(relative(0.5)))
                .style_when(move || !bubble_visible_now(), |style| style.hidden())
                .child(text(move || {
                    let value = if start {
                        current_value().start()
                    } else {
                        current_value().end()
                    };
                    let marks = effective_marks(
                        &marks_prop.get(),
                        &step_labels_prop.get(),
                        min.get(),
                        max.get(),
                        step.get(),
                    );
                    let explicit = value_label_prop.get();
                    value_text(value, explicit.as_ref(), &marks)
                }))
        })
        .app_class(Some(SharedString::from(
            if !Dialect::current().has_pixel() {
                root_terminal
            } else {
                classes[0]
            },
        )))
        .track_class(Some(SharedString::from(classes[1])))
        .indicator_class(Some(SharedString::from(format!(
            "{RAIL} {}",
            if orientation == SliderOrientation::Horizontal {
                RAIL_HORIZONTAL
            } else {
                RAIL_VERTICAL
            }
        ))))
        .range_class(Some(SharedString::from(format!(
            "{RANGE} {}",
            if orientation == SliderOrientation::Horizontal {
                RANGE_HORIZONTAL
            } else {
                RANGE_VERTICAL
            }
        ))))
        .thumb_class(move || {
            let state = match glow.rung() {
                Rung::Hot => THUMB_HOT,
                Rung::Lit => THUMB_LIT,
                Rung::Cool => THUMB_COOL,
                Rung::Rest => THUMB,
            };
            Some(cn([THUMB_BASE, state]))
        });
    let slider = if controlled.get_untracked().is_some() {
        slider.value(move || controlled.get())
    } else {
        slider
    };
    if orientation == SliderOrientation::Vertical {
        return slider.into_element();
    }
    view()
        .app_class(move || {
            let bubble = bubble_visible_now() && Dialect::current().has_pixel();
            Some(cn([ROOT_COLUMN, if bubble { "pt-6" } else { "" }]))
        })
        .child(dynamic(move || {
            if Dialect::current().has_pixel() || !bubble_visible_now() {
                return None;
            }
            let value = current_value().end();
            let marks = effective_marks(
                &marks_prop.get(),
                &step_labels_prop.get(),
                min.get(),
                max.get(),
                step.get(),
            );
            let explicit = value_label_prop.get();
            Some(
                text(value_text(value, explicit.as_ref(), &marks))
                    .app_class(Some(SharedString::from(VALUE_TERMINAL))),
            )
        }))
        .child(
            view()
                .app_class(Some(SharedString::from(TRACK_WRAP)))
                .child(slider)
                .child(dynamic(move || {
                    if !Dialect::current().has_pixel() {
                        return None;
                    }
                    let marks = effective_marks(
                        &marks_prop.get(),
                        &step_labels_prop.get(),
                        min.get(),
                        max.get(),
                        step.get(),
                    );
                    if marks.is_empty() {
                        return None;
                    }
                    let value = current_value();
                    let mut overlay = view().app_class(Some(SharedString::from(TICKS)));
                    for mark in marks {
                        let fraction =
                            fraction_of(mark.value, min.get_untracked(), max.get_untracked());
                        let active = is_active_mark(mark.value, value);
                        overlay = overlay.child(
                            view()
                                .app_class(Some(cn([TICK, if active { TICK_ACTIVE } else { "" }])))
                                .style_with(move |s| s.left(relative(fraction)).top(relative(0.5))),
                        );
                    }
                    Some(overlay)
                })),
        )
        .child(dynamic(move || {
            let marks = effective_marks(
                &marks_prop.get(),
                &step_labels_prop.get(),
                min.get(),
                max.get(),
                step.get(),
            );
            if marks.is_empty() || marks.iter().all(|mark| mark.label.is_none()) {
                return None;
            }
            let value = current_value();
            let low = min.get_untracked();
            let high = max.get_untracked();
            let mut row = view().app_class(Some(SharedString::from(LABELS)));
            for mark in marks {
                let Some(label) = mark.label.clone() else {
                    continue;
                };
                let fraction = fraction_of(mark.value, low, high);
                let align = if fraction <= 0.0 {
                    ""
                } else if fraction >= 1.0 {
                    "right-0"
                } else {
                    "-translate-x-1/2"
                };
                let active = is_active_mark(mark.value, value);
                row = row.child(
                    view()
                        .app_class(Some(cn([
                            LABEL,
                            align,
                            if active { LABEL_ACTIVE } else { LABEL_MUTED },
                        ])))
                        .style_with(move |s| {
                            if fraction <= 0.0 {
                                s.left(px(0.0))
                            } else if fraction >= 1.0 {
                                s.right(px(0.0))
                            } else {
                                s.left(relative(fraction))
                            }
                        })
                        .child(text(label)),
                );
            }
            Some(row)
        }))
        .into_element()
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Slider>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!(
            "{} {} {ROOT} {ROOT_COLUMN} {TRACK} {TRACK_WRAP} {TICKS} {TICK} {TICK_ACTIVE} \
             {LABELS} {LABEL} {LABEL_MUTED} {LABEL_ACTIVE} {VALUE_BUBBLE} {VALUE_TERMINAL} \
             {RAIL} {RANGE} {THUMB_BASE} {THUMB} {THUMB_HOT} {THUMB_LIT} \
             {THUMB_COOL} {RAIL_HORIZONTAL} {RAIL_VERTICAL} {RANGE_HORIZONTAL} {RANGE_VERTICAL} \
             {ROOT_TERMINAL} {ROOT_VERTICAL_TERMINAL}",
            classes(SliderOrientation::Horizontal).join(" "),
            classes(SliderOrientation::Vertical).join(" ")
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn step_labels_become_marks_and_marks_win() {
        let labels = vec![
            SharedString::from("AUTO"),
            SharedString::from("LOW"),
            SharedString::from("HIGH"),
        ];
        let marks = effective_marks(&[], &labels, 0.0, 2.0, 1.0);
        assert_eq!(marks.len(), 3);
        assert_eq!(marks[2].value, 2.0);
        assert_eq!(marks[2].label.as_deref(), Some("HIGH"));
        let explicit = vec![SliderMark::new(5.0, Some(SharedString::from("ONLY")))];
        let marks = effective_marks(&explicit, &labels, 0.0, 2.0, 1.0);
        assert_eq!(marks.len(), 1);
        assert_eq!(marks[0].value, 5.0);
    }

    #[test]
    fn value_text_uses_explicit_then_mark_label_then_number() {
        let marks = vec![
            SliderMark::new(0.0, Some(SharedString::from("AUTO"))),
            SliderMark::new(1.0, Some(SharedString::from("HIGH"))),
        ];
        assert_eq!(
            value_text(1.0, Some(&SharedString::from("CUSTOM")), &marks).as_ref(),
            "CUSTOM"
        );
        assert_eq!(value_text(1.0, None, &marks).as_ref(), "HIGH");
        assert_eq!(value_text(1.5, None, &marks).as_ref(), "1.5");
    }

    #[test]
    fn value_bubble_defaults_on_with_labels_and_can_be_overridden() {
        let marks = vec![SliderMark::new(0.0, Some(SharedString::from("AUTO")))];
        assert!(bubble_visible(None, &marks, &[], None));
        assert!(!bubble_visible(Some(false), &marks, &[], None));
        assert!(bubble_visible(Some(true), &[], &[], None));
        assert!(!bubble_visible(None, &[], &[], None));
    }
}
