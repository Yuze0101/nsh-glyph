//! Dropdown menu on `nsh/base`'s native menu behavior.

use nsh_base::MenuEvent;
use nsh_core::prelude::*;

use super::common::{self, MenuItemVariant};
use crate::cn::cn;

const TRIGGER: &str = "inline-flex h-9 cursor-pointer items-center justify-center gap-2 \
    border border-border bg-card px-3 font-mono text-[13px] font-bold \
    text-foreground hover:border-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const CHECKABLE: &str = "flex w-full cursor-default flex-row items-center gap-2 px-2 py-1.5 \
    font-mono text-[13px] font-bold hover:bg-accent hover:text-accent-foreground \
    focus:bg-accent focus:text-accent-foreground disabled:pointer-events-none \
    disabled:text-muted-foreground";

/// Props for [`DropdownMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Open initially.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Side of the trigger.
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along that side.
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Space between trigger and popup.
    #[prop(default)]
    pub offset: Prop<Points>,
    /// Classes added to the popup.
    pub content_class: Prop<Option<SharedString>>,
    /// The trigger slot.
    pub trigger: Prop<Option<Slot>>,
    /// Menu rows.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`DropdownMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuEvent {
    /// The popup opened or closed.
    #[args(open)]
    OpenChange(bool),
}

/// A menu opened from an anchored trigger.
#[component]
pub fn DropdownMenu(props: DropdownMenuProps, cx: Scope<DropdownMenuEvent>) -> impl IntoElement {
    let extra = props.content_class;
    nsh_base::menu()
        .open(props.open)
        .default_open(props.default_open)
        .placement(props.placement)
        .align(props.align)
        .offset(props.offset)
        .popup_class(move || Some(common::content_class(extra.get().as_deref())))
        .on_open_change(move |event: &MenuEvent| {
            if let MenuEvent::OpenChange(open, _) = event {
                cx.emit(DropdownMenuEvent::OpenChange(*open));
            }
        })
        .trigger(props.trigger.place(|trigger| trigger))
        .child(common::items_view(props.children))
}

/// The props of a nested dropdown menu.
pub use super::submenu::SubmenuProps as DropdownMenuSubProps;

/// A nested menu row inside a dropdown.
#[component]
pub fn DropdownMenuSub(
    props: DropdownMenuSubProps,
    cx: Scope<super::submenu::SubmenuEvent>,
) -> impl IntoElement {
    super::submenu::submenu_element(props, move |open, reason| {
        cx.emit(super::submenu::SubmenuEvent::OpenChange(open, reason));
    })
}

/// Props for [`DropdownMenuTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuTriggerProps {
    /// Visible label.
    pub label: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// A button-shaped menu trigger.
#[component]
pub fn DropdownMenuTrigger(
    props: DropdownMenuTriggerProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let label = props.label;
    view()
        .role(AccessibilityRole::Button)
        .optional_label(move || label.get())
        .app_class(Some(SharedString::from(TRIGGER)))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// Props for [`DropdownMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuItemProps {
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
    /// Additional content after the label.
    pub children: Prop<Children>,
}

/// Events emitted by [`DropdownMenuItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuItemEvent {
    /// The row was chosen.
    Select,
}

/// One action row.
#[component]
pub fn DropdownMenuItem(
    props: DropdownMenuItemProps,
    cx: Scope<DropdownMenuItemEvent>,
) -> impl IntoElement {
    let DropdownMenuItemProps {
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
        .on_select(move || cx.emit(DropdownMenuItemEvent::Select))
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

/// Props for [`DropdownMenuCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuCheckboxItemProps {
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

/// Events emitted by [`DropdownMenuCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuCheckboxItemEvent {
    /// The requested next value.
    #[args(checked)]
    CheckedChange(bool),
}

/// A checkable menu row.
#[component]
pub fn DropdownMenuCheckboxItem(
    props: DropdownMenuCheckboxItemProps,
    cx: Scope<DropdownMenuCheckboxItemEvent>,
) -> impl IntoElement {
    let checked = props.checked;
    let next = move || !checked.get_untracked();
    common::menu_item_row(props.disabled, Prop::new(false), MenuItemVariant::Default)
        .checked(move || Some(checked.get()))
        .app_class(Some(SharedString::from(CHECKABLE)))
        .on_select(move || cx.emit(DropdownMenuCheckboxItemEvent::CheckedChange(next())))
        .indicator(dynamic(move || common::check_indicator(checked.get())))
        .child(dynamic(move || {
            props.label.get().map(|label| text(label).into_element())
        }))
        .child(props.children)
}

/// Props for [`DropdownMenuRadioItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuRadioItemProps {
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

/// Events emitted by [`DropdownMenuRadioItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuRadioItemEvent {
    /// This row was chosen.
    Select,
}

/// A radio-like menu row.
#[component]
pub fn DropdownMenuRadioItem(
    props: DropdownMenuRadioItemProps,
    cx: Scope<DropdownMenuRadioItemEvent>,
) -> impl IntoElement {
    let checked = props.checked;
    common::menu_item_row(props.disabled, Prop::new(false), MenuItemVariant::Default)
        .role(Some(AccessibilityRole::MenuItemRadio))
        .checked(move || Some(checked.get()))
        .app_class(Some(SharedString::from(CHECKABLE)))
        .on_select(move || cx.emit(DropdownMenuRadioItemEvent::Select))
        .indicator(dynamic(move || common::radio_indicator(checked.get())))
        .child(dynamic(move || {
            props.label.get().map(|label| text(label).into_element())
        }))
        .child(props.children)
}

/// Props for [`DropdownMenuLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuLabelProps {
    /// Label text.
    pub label: Prop<SharedString>,
}

/// A menu section heading.
#[component]
pub fn DropdownMenuLabel(props: DropdownMenuLabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    text(props.label).app_class(Some(SharedString::from(
        "px-2 py-1.5 font-mono text-[11px] font-bold text-muted-foreground",
    )))
}

/// Props for [`DropdownMenuSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSeparatorProps {}

/// A line between groups.
#[component]
pub fn DropdownMenuSeparator(
    _props: DropdownMenuSeparatorProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    common::menu_separator_line()
}

/// Props for [`DropdownMenuShortcut`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuShortcutProps {
    /// Keystroke text.
    pub keys: Prop<SharedString>,
}

/// Trailing shortcut text.
#[component]
pub fn DropdownMenuShortcut(
    props: DropdownMenuShortcutProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    common::menu_shortcut(props.keys)
}

/// Props for [`DropdownMenuGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuGroupProps {
    /// Grouped rows.
    pub children: Prop<Children>,
}

/// A group of menu rows.
#[component]
pub fn DropdownMenuGroup(props: DropdownMenuGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view().flex_col().child(props.children)
}

/// Props for [`DropdownMenuContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuContentProps {
    /// Additional classes.
    pub content_class: Prop<Option<SharedString>>,
    /// Content rows.
    pub children: Prop<Children>,
}

/// A content wrapper for apps that compose rows separately.
#[component]
pub fn DropdownMenuContent(
    props: DropdownMenuContentProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let extra = props.content_class;
    view()
        .app_class(move || Some(cn([common::CONTENT, extra.get().as_deref().unwrap_or("")])))
        .child(common::items_view(props.children))
}

impl DropdownMenuItemElement {
    /// Leave room for a check mark.
    pub fn inset_label(self) -> Self {
        self.inset(true)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<DropdownMenu>();
    registry.register::<DropdownMenuSub>();
    registry.register::<DropdownMenuTrigger>();
    registry.register::<DropdownMenuItem>();
    registry.register::<DropdownMenuCheckboxItem>();
    registry.register::<DropdownMenuRadioItem>();
    registry.register::<DropdownMenuLabel>();
    registry.register::<DropdownMenuSeparator>();
    registry.register::<DropdownMenuShortcut>();
    registry.register::<DropdownMenuGroup>();
    registry.register::<DropdownMenuContent>();
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
