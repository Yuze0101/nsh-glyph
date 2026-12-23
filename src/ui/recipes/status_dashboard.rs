//! A compact status dashboard composed from cards, rows and progress.

use nsh_core::prelude::*;

use crate::ui::display::card::card;
use crate::ui::foundation::style::sx;
use crate::ui::progress::progress;
use crate::ui::status::{StatusTone, status_line};

const METRICS: &str = "flex flex-col gap-2";
const FOOTER: &str = sx![
    "flex flex-row items-center justify-between gap-3 border-t",
    line,
    "pt-3"
];

/// The tone of a dashboard metric.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DashboardTone {
    /// Normal.
    #[default]
    Active,
    /// Successful.
    Success,
    /// Warning.
    Warning,
    /// Failure.
    Danger,
    /// Inactive.
    Muted,
}

impl DashboardTone {
    fn status(self) -> StatusTone {
        match self {
            DashboardTone::Active => StatusTone::Active,
            DashboardTone::Success => StatusTone::Success,
            DashboardTone::Warning => StatusTone::Warning,
            DashboardTone::Danger => StatusTone::Danger,
            DashboardTone::Muted => StatusTone::Muted,
        }
    }
}

/// One dashboard metric row.
#[derive(Debug, Clone, PartialEq, JsObject)]
#[non_exhaustive]
pub struct DashboardMetric {
    /// Metric label.
    pub label: SharedString,
    /// Metric value.
    pub value: SharedString,
    /// Metric tone.
    pub tone: DashboardTone,
}

/// Props for [`StatusDashboard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusDashboardProps {
    /// Optional eyebrow.
    pub eyebrow: Prop<Option<SharedString>>,
    /// Dashboard title.
    pub title: Prop<Option<SharedString>>,
    /// Metric rows.
    #[prop(default)]
    pub metrics: Prop<Vec<DashboardMetric>>,
    /// Optional overall progress from 0 to 100.
    pub progress: Prop<Option<f32>>,
    /// Optional footer content.
    pub children: Prop<Children>,
}

/// A compact status dashboard.
#[component]
pub fn StatusDashboard(props: StatusDashboardProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let eyebrow = props.eyebrow;
    let title = props.title;
    card()
        .app_class(Some(SharedString::from("w-full")))
        .eyebrow(eyebrow)
        .title(title)
        .child(
            view()
                .app_class(Some(SharedString::from(METRICS)))
                .child(dynamic(move || {
                    let mut content = view().gap_2();
                    for metric in props.metrics.get() {
                        content = content.child(
                            status_line()
                                .label(Some(metric.label))
                                .value(Some(metric.value))
                                .tone(metric.tone.status()),
                        );
                    }
                    content.into_element()
                }))
                .child(dynamic(move || {
                    props.progress.get().map(|value| {
                        progress()
                            .value(value)
                            .accessibility_label(Some(SharedString::from("Dashboard progress")))
                            .into_element()
                    })
                }))
                .child(when(
                    move || !props.children.get().is_empty(),
                    move || {
                        view()
                            .app_class(Some(SharedString::from(FOOTER)))
                            .child(props.children)
                    },
                )),
        )
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<StatusDashboard>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [super::METRICS, super::FOOTER, "w-full"].join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
