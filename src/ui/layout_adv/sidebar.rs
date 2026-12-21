//! A dense terminal sidebar family.

use nsh_core::prelude::*;

const ROOT: &str = "flex h-full w-60 shrink-0 flex-col border-r border-sidebar-border \
    bg-sidebar font-mono text-sidebar-foreground";
const HEADER: &str = "flex flex-col gap-1 border-b border-sidebar-border p-4";
const CONTENT: &str = "flex-1 overflow-hidden";
const GROUP: &str = "flex flex-col gap-1 p-2";
const GROUP_LABEL: &str = "px-2 py-1 font-mono text-[11px] font-bold uppercase \
    tracking-[0.12em] text-muted-foreground";
const MENU: &str = "flex flex-col gap-1";
const MENU_ITEM: &str = "flex";
const BUTTON: &str = "flex h-8 w-full cursor-pointer flex-row items-center gap-2 border-l-2 \
    border-l-transparent px-2 font-mono text-[13px] font-bold text-sidebar-foreground \
    hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-sidebar-ring disabled:pointer-events-none disabled:bg-muted \
    disabled:text-muted-foreground";
const BUTTON_SELECTED: &str = "bg-sidebar-accent text-sidebar-accent-foreground \
    border-l-2 border-l-primary";
const TRIGGER: &str = "flex size-8 shrink-0 cursor-pointer items-center justify-center gap-2 \
    font-mono text-[13px] font-bold text-sidebar-foreground \
    hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-sidebar-ring disabled:pointer-events-none \
    disabled:bg-muted disabled:text-muted-foreground";
const FOOTER: &str = "border-t border-sidebar-border p-3";
const GROUP_CONTENT: &str = "flex flex-col gap-2";
const SEPARATOR: &str = "h-px w-full bg-sidebar-border";
const INSET: &str = "flex min-w-0 flex-1 flex-col";

/// Props shared by sidebar containers.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarPartProps {
    /// Nested content.
    pub children: Prop<Children>,
}

/// The sidebar root.
#[component]
pub fn Sidebar(props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Navigation)
        .app_class(Some(SharedString::from(ROOT)))
        .child(props.children)
}

/// Sidebar brand or heading area.
#[component]
pub fn SidebarHeader(props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(HEADER)))
        .child(props.children)
}

/// Scrollable sidebar content.
#[component]
pub fn SidebarContent(props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(CONTENT)))
        .child(scroll().child(props.children))
}

/// A labeled sidebar group.
#[component]
pub fn SidebarGroup(props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(GROUP)))
        .child(props.children)
}

/// Props for `SidebarGroupLabel`.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarGroupLabelProps {
    /// Visible label.
    pub label: Prop<Option<SharedString>>,
}

/// A sidebar group heading.
#[component]
pub fn SidebarGroupLabel(props: SidebarGroupLabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(GROUP_LABEL)))
        .child(dynamic(move || {
            props.label.get().map(|label| text(label).into_element())
        }))
}

/// A sidebar menu.
#[component]
pub fn SidebarMenu(props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Menu)
        .app_class(Some(SharedString::from(MENU)))
        .child(props.children)
}

/// One sidebar menu row.
#[component]
pub fn SidebarMenuItem(props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Menuitem)
        .app_class(Some(SharedString::from(MENU_ITEM)))
        .child(props.children)
}

/// Props for `SidebarMenuButton`.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SidebarMenuButtonProps {
    /// Visible and spoken label.
    pub label: Prop<Option<SharedString>>,
    /// Selected state.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Blocks presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken label when different from visible text.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Content before the label.
    pub children: Prop<Children>,
}

/// Events emitted by `SidebarMenuButton`.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SidebarMenuButtonEvent {
    /// The row was pressed.
    Press,
}

/// One sidebar navigation action.
#[component]
pub fn SidebarMenuButton(
    props: SidebarMenuButtonProps,
    cx: Scope<SidebarMenuButtonEvent>,
) -> impl IntoElement {
    let label = props.label;
    view()
        .role(AccessibilityRole::Button)
        .disabled(props.disabled)
        .label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| label.get())
                .unwrap_or_default()
        })
        .app_class(move || {
            let mut classes = BUTTON.to_string();
            if props.selected.get() {
                classes.push(' ');
                classes.push_str(BUTTON_SELECTED);
            }
            Some(SharedString::from(classes))
        })
        .on_press(move || cx.emit(SidebarMenuButtonEvent::Press))
        .child(props.children)
        .child(dynamic(move || {
            label.get().map(|label| text(label).into_element())
        }))
}

/// The sidebar footer.
#[component]
pub fn SidebarFooter(props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(FOOTER)))
        .child(props.children)
}

/// The content column inside a sidebar group.
#[component]
pub fn SidebarGroupContent(props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(GROUP_CONTENT)))
        .child(props.children)
}

/// A divider between sidebar groups.
#[component]
pub fn SidebarSeparator(_props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from(SEPARATOR)))
}

/// The main content area beside a sidebar.
#[component]
pub fn SidebarInset(props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(INSET)))
        .child(props.children)
}

/// A context wrapper for the sidebar.
#[component]
pub fn SidebarProvider(props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(
            "flex h-full min-h-0 w-full flex-row",
        )))
        .child(props.children)
}

/// The control that shows or hides the sidebar.
#[component]
pub fn SidebarTrigger(props: SidebarPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Button)
        .app_class(Some(SharedString::from(TRIGGER)))
        .child(props.children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<Sidebar>()
        .register::<SidebarHeader>()
        .register::<SidebarContent>()
        .register::<SidebarGroup>()
        .register::<SidebarGroupLabel>()
        .register::<SidebarMenu>()
        .register::<SidebarMenuItem>()
        .register::<SidebarMenuButton>()
        .register::<SidebarFooter>();
    registry
        .register::<SidebarGroupContent>()
        .register::<SidebarSeparator>()
        .register::<SidebarInset>()
        .register::<SidebarProvider>()
        .register::<SidebarTrigger>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            super::ROOT,
            super::HEADER,
            super::CONTENT,
            super::GROUP,
            super::GROUP_LABEL,
            super::MENU,
            super::MENU_ITEM,
            super::BUTTON,
            super::BUTTON_SELECTED,
            super::TRIGGER,
            super::FOOTER,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
