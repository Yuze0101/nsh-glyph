//! A dense toolbar on `nsh_base`'s keyboard behavior.

use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

/// The direction of a [`Toolbar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ToolbarOrientation {
    /// A row.
    #[default]
    Horizontal,
    /// A column.
    Vertical,
}

/// Props for [`Toolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarProps {
    /// Layout and arrow-key direction.
    #[prop(default)]
    pub orientation: Prop<ToolbarOrientation>,
    /// Disables every item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken toolbar name.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Toolbar items and groups.
    pub children: Prop<Children>,
}

/// A toolbar of related controls.
#[component]
pub fn Toolbar(props: ToolbarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let orientation = props.orientation.get_untracked();
    nsh_base::toolbar()
        .axis(match orientation {
            ToolbarOrientation::Horizontal => Axis::Horizontal,
            ToolbarOrientation::Vertical => Axis::Vertical,
        })
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from(match orientation {
            ToolbarOrientation::Horizontal => "flex flex-row items-center gap-2",
            ToolbarOrientation::Vertical => "flex flex-col items-stretch gap-2",
        })))
        .child(props.children)
}

/// Props for [`ToolbarGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarGroupProps {
    /// Disables the group.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken group name.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Grouped controls.
    pub children: Prop<Children>,
}

/// A related run of toolbar controls.
#[component]
pub fn ToolbarGroup(props: ToolbarGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::toolbar_group()
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from("flex items-center gap-2")))
        .child(props.children)
}

/// Props for [`ToolbarSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarSeparatorProps {
    /// Direction of the toolbar it separates.
    #[prop(default)]
    pub orientation: Prop<ToolbarOrientation>,
}

/// An ASCII dividing mark between toolbar groups.
#[component]
pub fn ToolbarSeparator(props: ToolbarSeparatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view().accessibility_elements_hidden(true).child(
        text(match props.orientation.get() {
            ToolbarOrientation::Horizontal => "│",
            ToolbarOrientation::Vertical => "───",
        })
        .app_class(Some(SharedString::from(
            "font-mono text-[11px] text-muted-foreground",
        ))),
    )
}

impl ToolbarElement {
    /// `.orientation(ToolbarOrientation::Vertical)`.
    pub fn vertical(self) -> Self {
        self.orientation(ToolbarOrientation::Vertical)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = "flex items-center gap-2 flex flex-row items-center gap-2 \
                   flex flex-col items-stretch gap-2 font-mono text-[11px] text-muted-foreground";
        let unknown = crate::cn::unknown_classes(all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
