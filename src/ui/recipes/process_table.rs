//! A process table composed from the library's table and status primitives.

use nsh_core::prelude::*;

use crate::ui::badge::{BadgeVariant, badge};
use crate::ui::display::table::{
    table, table_body, table_cell, table_head, table_header, table_row,
};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};
use crate::ui::foundation::style::sx;
use crate::ui::progress::progress;

const ROOT: &str = "flex w-full flex-col gap-2";
const META: &str = sx![
    "flex flex-row items-center justify-between px-1",
    mono,
    meta,
    "font-bold",
    muted_ink
];
const PID: &str = "flex-none w-14";
const NAME: &str = "flex-1 min-w-0 truncate";
const STATE: &str = "flex-none w-28";
const PROGRESS: &str = "flex-none w-28";

/// The runtime state of a process.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ProcessState {
    /// Currently running.
    #[default]
    Running,
    /// Ready to run.
    Ready,
    /// Waiting for a slot.
    Queued,
    /// Waiting for review.
    Review,
    /// Failed.
    Error,
}

impl ProcessState {
    fn icon(self) -> &'static str {
        match self {
            ProcessState::Running => "play",
            ProcessState::Ready => "check",
            ProcessState::Queued => "clock",
            ProcessState::Review => "eye",
            ProcessState::Error => "close",
        }
    }

    fn label(self) -> &'static str {
        match self {
            ProcessState::Running => "RUNNING",
            ProcessState::Ready => "READY",
            ProcessState::Queued => "QUEUED",
            ProcessState::Review => "REVIEW",
            ProcessState::Error => "ERROR",
        }
    }

    fn badge(self) -> BadgeVariant {
        match self {
            ProcessState::Ready => BadgeVariant::Accent,
            ProcessState::Error => BadgeVariant::Destructive,
            _ => BadgeVariant::Outline,
        }
    }
}

/// One process row.
#[derive(Debug, Clone, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ProcessRow {
    /// Process identifier.
    pub id: SharedString,
    /// Process name.
    pub name: SharedString,
    /// Runtime state.
    pub state: ProcessState,
    /// Completion from 0 to 100.
    pub progress: f32,
}

/// Props for [`ProcessTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProcessTableProps {
    /// Process rows.
    #[prop(default)]
    pub rows: Prop<Vec<ProcessRow>>,
    /// Spoken label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// A process table with state badges and progress bars.
#[component]
pub fn ProcessTable(props: ProcessTableProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(ROOT)))
        .child(
            view()
                .app_class(Some(SharedString::from(META)))
                .child(text("Process / table"))
                .child(
                    text(move || format!("{} ROWS", props.rows.get().len()))
                        .app_class(Some(SharedString::from(META))),
                ),
        )
        .child(
            table()
                .accessibility_label(props.accessibility_label)
                .child(
                    table_header().child(
                        table_row()
                            .child(
                                table_head()
                                    .text(Some(SharedString::from("PID")))
                                    .app_class(Some(SharedString::from(PID))),
                            )
                            .child(
                                table_head()
                                    .text(Some(SharedString::from("Name")))
                                    .app_class(Some(SharedString::from(NAME))),
                            )
                            .child(
                                table_head()
                                    .text(Some(SharedString::from("State")))
                                    .app_class(Some(SharedString::from(STATE))),
                            )
                            .child(
                                table_head()
                                    .text(Some(SharedString::from("Progress")))
                                    .app_class(Some(SharedString::from(PROGRESS))),
                            ),
                    ),
                )
                .child(table_body().child(dynamic(move || {
                    let mut body = view().flex_col();
                    for row in props.rows.get() {
                        let state = row.state;
                        body = body.child(
                            table_row()
                                .child(
                                    table_cell()
                                        .text(Some(row.id))
                                        .app_class(Some(SharedString::from(PID))),
                                )
                                .child(
                                    table_cell()
                                        .text(Some(row.name))
                                        .app_class(Some(SharedString::from(NAME))),
                                )
                                .child(
                                    table_cell()
                                        .app_class(Some(SharedString::from(STATE)))
                                        .child(
                                            badge()
                                                .variant(state.badge())
                                                .child(pixel_icon_inline(
                                                    state.icon(),
                                                    PixelIconSize::Xs,
                                                    PixelIconTone::Inherit,
                                                ))
                                                .child(text(state.label()))
                                                .into_element(),
                                        ),
                                )
                                .child(
                                    table_cell()
                                        .app_class(Some(SharedString::from(PROGRESS)))
                                        .child(
                                            progress()
                                                .value(row.progress)
                                                .accessibility_label(Some(SharedString::from(
                                                    "Process progress",
                                                )))
                                                .into_element(),
                                        ),
                                ),
                        );
                    }
                    body.into_element()
                }))),
        )
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ProcessTable>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&format!(
            "{} {} {} {} {} {}",
            super::ROOT,
            super::META,
            super::PID,
            super::NAME,
            super::STATE,
            super::PROGRESS
        ));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
