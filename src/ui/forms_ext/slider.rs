//! A pixel slider on `nsh/base`'s adjustable behavior.

use nsh_base::SliderValue;
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{Glow, Rung, motion_active};

const ROOT: &str = "flex w-full items-center select-none disabled:text-muted-foreground";
const ROOT_VERTICAL: &str = "h-full min-h-44 w-auto flex-col";
const ROOT_TERMINAL: &str = "flex w-full flex-col select-none";
const ROOT_VERTICAL_TERMINAL: &str = "flex h-full flex-row select-none";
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

/// A square-cornered slider.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let orientation = props.orientation.get_untracked();
    let classes = classes(orientation);
    let root_terminal = match orientation {
        SliderOrientation::Horizontal => ROOT_TERMINAL,
        SliderOrientation::Vertical => ROOT_VERTICAL_TERMINAL,
    };
    let glow = Glow::new();
    let slider = nsh_base::slider()
        .default_value(props.default_value)
        .min(props.min)
        .max(props.max)
        .step(props.step)
        .axis(orientation.axis())
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .on_change(move |value: &SliderValue| {
            glow.pulse(motion_active(true));
            cx.emit(SliderEvent::Change(*value));
        })
        .on_change_end(move |value: &SliderValue| cx.emit(SliderEvent::ChangeEnd(*value)))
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
    let controlled = props.value;
    if controlled.get_untracked().is_some() {
        slider.value(move || controlled.get())
    } else {
        slider
    }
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
            "{} {} {ROOT} {TRACK} {RAIL} {RANGE} {THUMB_BASE} {THUMB} {THUMB_HOT} {THUMB_LIT} \
             {THUMB_COOL} {RAIL_HORIZONTAL} {RAIL_VERTICAL} {RANGE_HORIZONTAL} {RANGE_VERTICAL} \
             {ROOT_TERMINAL} {ROOT_VERTICAL_TERMINAL}",
            classes(SliderOrientation::Horizontal).join(" "),
            classes(SliderOrientation::Vertical).join(" ")
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
