//! Context menu on `nsh/base`'s secondary-click, press-and-hold behavior.

use nsh_base::ContextMenuEvents;
use nsh_core::prelude::*;

use super::common::{self, MenuItemVariant};

const TRIGGER: &str = "flex min-h-20 items-center justify-center border border-dashed \
    border-border bg-background p-4 font-mono text-[11px] text-muted-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const CHECKABLE: &str = "flex w-full cursor-default flex-row items-center gap-2 px-2 py-1.5 \
    font-mono text-[13px] font-bold hover:bg-accent hover:text-accent-foreground \
    focus:bg-accent focus:text-accent-foreground disabled:pointer-events-none \
    disabled:text-muted-foreground";

/// Props for [`ContextMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Disables opening.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Classes added to the popup.
    pub content_class: Prop<Option<SharedString>>,
    /// The surface that receives the context action.
    pub trigger: Prop<Option<Slot>>,
    /// Menu rows.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The props of a nested context menu.
pub use super::submenu::SubmenuProps as ContextMenuSubProps;

/// A nested menu row inside a context menu.
#[component]
pub fn ContextMenuSub(
    props: ContextMenuSubProps,
    cx: Scope<super::submenu::SubmenuEvent>,
) -> impl IntoElement {
    super::submenu::submenu_element(props, move |open, reason| {
        cx.emit(super::submenu::SubmenuEvent::OpenChange(open, reason));
    })
}

/// Events emitted by [`ContextMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContextMenuEvent {
    /// The menu opened or closed.
    #[args(open)]
    OpenChange(bool),
}

/// A menu opened by secondary click or press-and-hold.
#[component]
pub fn ContextMenu(props: ContextMenuProps, cx: Scope<ContextMenuEvent>) -> impl IntoElement {
    let extra = props.content_class;
    nsh_base::context_menu()
        .open(props.open)
        .disabled(props.disabled)
        .offset(px(2.0))
        .popup_class(move || Some(common::content_class(extra.get().as_deref())))
        .on_open_change(move |event: &ContextMenuEvents| {
            if let ContextMenuEvents::OpenChange(open, _) = event {
                cx.emit(ContextMenuEvent::OpenChange(*open));
            }
        })
        .trigger(props.trigger.place(|trigger| trigger))
        .child(common::items_view(props.children))
}

/// Props for [`ContextMenuTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuTriggerProps {
    /// Visible hint.
    pub label: Prop<Option<SharedString>>,
    /// Surface content.
    pub children: Prop<Children>,
}

/// The default target surface for a context menu.
#[component]
pub fn ContextMenuTrigger(props: ContextMenuTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    view()
        .app_class(Some(SharedString::from(TRIGGER)))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// Props for [`ContextMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuItemProps {
    /// Visible label.
    pub label: Prop<Option<SharedString>>,
    /// A destructive action.
    #[prop(default)]
    pub destructive: Prop<bool>,
    /// Not selectable.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Leaves room for a selection mark.
    #[prop(default)]
    pub inset: Prop<bool>,
    /// Trailing shortcut text.
    pub shortcut: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// Events emitted by [`ContextMenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContextMenuItemEvent {
    /// The row was chosen.
    Select,
}

/// One context menu action.
#[component]
pub fn ContextMenuItem(
    props: ContextMenuItemProps,
    cx: Scope<ContextMenuItemEvent>,
) -> impl IntoElement {
    let ContextMenuItemProps {
        label,
        destructive,
        disabled,
        inset,
        shortcut,
        children,
    } = props;
    let variant = if destructive.get_untracked() {
        MenuItemVariant::Destructive
    } else {
        MenuItemVariant::Default
    };
    common::menu_item_row(disabled, inset, variant)
        .on_select(move || cx.emit(ContextMenuItemEvent::Select))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(dynamic(move || {
            shortcut
                .get()
                .map(|keys| common::menu_shortcut(keys).into_element())
        }))
        .child(children)
}

/// Props for [`ContextMenuCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuCheckboxItemProps {
    /// Visible label.
    pub label: Prop<Option<SharedString>>,
    /// Checked state owned by the app.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Not selectable.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// Events emitted by [`ContextMenuCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContextMenuCheckboxItemEvent {
    /// The requested next value.
    #[args(checked)]
    CheckedChange(bool),
}

/// A checkable context-menu row.
#[component]
pub fn ContextMenuCheckboxItem(
    props: ContextMenuCheckboxItemProps,
    cx: Scope<ContextMenuCheckboxItemEvent>,
) -> impl IntoElement {
    let checked = props.checked;
    common::menu_item_row(props.disabled, Prop::new(false), MenuItemVariant::Default)
        .checked(move || Some(checked.get()))
        .app_class(Some(SharedString::from(CHECKABLE)))
        .on_select(move || {
            cx.emit(ContextMenuCheckboxItemEvent::CheckedChange(
                !checked.get_untracked(),
            ))
        })
        .indicator(dynamic(move || common::check_indicator(checked.get())))
        .child(dynamic(move || {
            props.label.get().map(|label| text(label).into_element())
        }))
        .child(props.children)
}

/// Props for [`ContextMenuRadioItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuRadioItemProps {
    /// Visible label.
    pub label: Prop<Option<SharedString>>,
    /// Selected state.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Not selectable.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// Events emitted by [`ContextMenuRadioItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContextMenuRadioItemEvent {
    /// This row was chosen.
    Select,
}

/// A radio-like context-menu row.
#[component]
pub fn ContextMenuRadioItem(
    props: ContextMenuRadioItemProps,
    cx: Scope<ContextMenuRadioItemEvent>,
) -> impl IntoElement {
    let checked = props.checked;
    common::menu_item_row(props.disabled, Prop::new(false), MenuItemVariant::Default)
        .role(Some(AccessibilityRole::MenuItemRadio))
        .checked(move || Some(checked.get()))
        .app_class(Some(SharedString::from(CHECKABLE)))
        .on_select(move || cx.emit(ContextMenuRadioItemEvent::Select))
        .indicator(dynamic(move || common::radio_indicator(checked.get())))
        .child(dynamic(move || {
            props.label.get().map(|label| text(label).into_element())
        }))
        .child(props.children)
}

/// Props for [`ContextMenuLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuLabelProps {
    /// Label text.
    pub label: Prop<SharedString>,
}

/// A context menu section heading.
#[component]
pub fn ContextMenuLabel(props: ContextMenuLabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    text(props.label).app_class(Some(SharedString::from(
        "px-2 py-1.5 font-mono text-[11px] font-bold text-muted-foreground",
    )))
}

/// Props for [`ContextMenuSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuSeparatorProps {}

/// A line between groups.
#[component]
pub fn ContextMenuSeparator(
    _props: ContextMenuSeparatorProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    common::menu_separator_line()
}

/// Props for [`ContextMenuShortcut`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuShortcutProps {
    /// Keystroke text.
    pub keys: Prop<SharedString>,
}

/// Trailing shortcut text.
#[component]
pub fn ContextMenuShortcut(
    props: ContextMenuShortcutProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    common::menu_shortcut(props.keys)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ContextMenu>();
    registry.register::<ContextMenuSub>();
    registry.register::<ContextMenuTrigger>();
    registry.register::<ContextMenuItem>();
    registry.register::<ContextMenuCheckboxItem>();
    registry.register::<ContextMenuRadioItem>();
    registry.register::<ContextMenuLabel>();
    registry.register::<ContextMenuSeparator>();
    registry.register::<ContextMenuShortcut>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;
    use nsh_core::element::Registry;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            common::all_classes().as_ref(),
            TRIGGER,
            CHECKABLE,
            "px-2 py-1.5 font-mono text-[11px] font-bold text-muted-foreground",
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn the_native_set_exports_checkbox_and_radio_rows() {
        let mut registry = Registry::ui_set("nsh-glyph");
        register(&mut registry);
        let names: Vec<_> = registry
            .specs()
            .into_iter()
            .map(|spec| spec.export.clone())
            .collect();
        assert!(names.contains(&"ContextMenuCheckboxItem".to_owned()));
        assert!(names.contains(&"ContextMenuRadioItem".to_owned()));
    }
}
