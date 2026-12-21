//! A compact ASCII process stepper.

use nsh_core::prelude::*;

use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

use crate::cn::cn;

/// The direction of a [`Stepper`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum StepperOrientation {
    /// Left to right.
    #[default]
    Horizontal,
    /// Top to bottom.
    Vertical,
}

/// Props for [`Stepper`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepperProps {
    /// Step labels.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// Zero-based active step.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Layout direction.
    #[prop(default)]
    pub orientation: Prop<StepperOrientation>,
}

fn root_classes(orientation: StepperOrientation) -> &'static str {
    match orientation {
        StepperOrientation::Horizontal => "flex flex-row flex-wrap items-center gap-2",
        StepperOrientation::Vertical => "flex flex-col gap-2",
    }
}

/// A sequence of completed, active and pending steps.
#[component]
pub fn Stepper(props: StepperProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let orientation = props.orientation.get_untracked();
    view()
        .role(AccessibilityRole::Group)
        .label("Steps")
        .child(dynamic(move || {
            let steps = props.steps.get();
            let current = props.current.get() as usize;
            let last = steps.len().saturating_sub(1);
            let mut content = view().app_class(Some(SharedString::from(root_classes(orientation))));
            for (index, label) in steps.into_iter().enumerate() {
                let active = index <= current;
                let icon_name = if index < current {
                    "check"
                } else if index == current {
                    "arrow-right"
                } else {
                    "circle"
                };
                let icon_tone = if active {
                    PixelIconTone::Inherit
                } else {
                    PixelIconTone::Muted
                };
                let color = if active {
                    "text-foreground"
                } else {
                    "text-muted-foreground"
                };
                let step_label = format!("Step {}: {label}", index + 1);
                let icon = view()
                    .when(active, |view| {
                        view.app_class(Some(SharedString::from("text-accent-foreground")))
                    })
                    .child(pixel_icon_inline(icon_name, PixelIconSize::Sm, icon_tone));
                let label_el =
                    text(label).app_class(Some(cn(["font-mono text-[13px] font-bold", color])));
                if orientation == StepperOrientation::Vertical {
                    let mut column = view()
                        .app_class(Some(SharedString::from(
                            "flex w-4 shrink-0 flex-col items-center",
                        )))
                        .child(icon);
                    if index < last {
                        column = column.child(
                            text("│").text_color(move || nsh_base::theme().muted_foreground),
                        );
                    }
                    content = content.child(
                        view()
                            .app_class(Some(SharedString::from("flex flex-row items-start gap-2")))
                            .label(step_label)
                            .child(column)
                            .child(label_el),
                    );
                } else {
                    content = content.child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .label(step_label)
                            .child(icon)
                            .child(label_el),
                    );
                    if index < last {
                        content = content.child(
                            text("───").text_color(move || nsh_base::theme().muted_foreground),
                        );
                    }
                }
            }
            content.into_element()
        }))
}

impl StepperElement {
    /// `.orientation(StepperOrientation::Vertical)`.
    pub fn vertical(self) -> Self {
        self.orientation(StepperOrientation::Vertical)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            root_classes(StepperOrientation::Horizontal),
            root_classes(StepperOrientation::Vertical),
            "text-foreground",
            "text-muted-foreground",
            "text-accent-foreground",
            "font-mono text-[13px] font-bold",
            "flex w-4 shrink-0 flex-col items-center",
            "flex flex-row items-start gap-2",
        ]);
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
