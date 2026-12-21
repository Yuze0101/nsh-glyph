//! Two or three ASCII-edged columns on `nsh/base`'s native split view.

use nsh_base::{ColumnVisibility, split_view as base_split_view};
use nsh_core::prelude::*;

const ROOT: &str = "h-full w-full overflow-hidden";

/// Props for [`SplitView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SplitViewProps {
    /// Controlled visibility of the columns.
    pub column_visibility: Prop<Option<ColumnVisibility>>,
    /// The navigation stack in the sidebar column.
    pub sidebar: Prop<Option<Slot>>,
    /// The optional middle column's navigation stack.
    pub content: Prop<Option<Slot>>,
    /// The navigation stack in the detail column.
    pub detail: Prop<Option<Slot>>,
}

/// Events emitted by [`SplitView`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SplitViewEvent {
    /// The user or system changed which columns show.
    #[args(column_visibility)]
    ColumnVisibilityChange(ColumnVisibility),
}

/// A square, three-column shell whose columns are native navigation stacks.
#[component]
pub fn SplitView(props: SplitViewProps, cx: Scope<SplitViewEvent>) -> impl IntoElement {
    let mut split = base_split_view()
        .column_visibility(props.column_visibility)
        .sidebar(props.sidebar.place(|slot| slot))
        .detail(props.detail.place(|slot| slot))
        .on_column_visibility_change(move |visibility: &ColumnVisibility| {
            cx.emit(SplitViewEvent::ColumnVisibilityChange(*visibility));
        })
        .app_class(Some(SharedString::from(ROOT)));
    if props.content.get_untracked().is_some() {
        split = split.content(props.content.place(|slot| slot));
    }
    split
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<SplitView>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(super::ROOT);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
