//! A compact, toolbar-backed application menubar.

use nsh_base::MenuEvent;
use nsh_core::prelude::*;

use super::common::{self, MenuItemVariant};

const ROOT: &str = "flex flex-row items-center gap-1 border border-border bg-card p-1";
const TITLE: &str = "px-3 py-1.5 font-mono text-[13px] font-bold text-foreground \
    hover:bg-accent hover:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    focus-visible:bg-accent focus-visible:text-accent-foreground \
    aria-expanded:bg-accent aria-expanded:text-accent-foreground";
const CHECKABLE: &str = "flex w-full cursor-default flex-row items-center gap-2 px-2 py-1.5 \
    font-mono text-[13px] font-bold hover:bg-accent hover:text-accent-foreground \
    focus:bg-accent focus:text-accent-foreground disabled:pointer-events-none \
    disabled:text-muted-foreground";

/// Props for [`Menubar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarProps {
    /// Spoken label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Menus.
    pub children: Prop<Children>,
}

/// The props of a nested menubar menu.
pub use super::submenu::SubmenuProps as MenubarSubProps;

/// A nested menu row inside a menubar.
#[component]
pub fn MenubarSub(
    props: MenubarSubProps,
    cx: Scope<super::submenu::SubmenuEvent>,
) -> impl IntoElement {
    super::submenu::submenu_element(props, move |open, reason| {
        cx.emit(super::submenu::SubmenuEvent::OpenChange(open, reason));
    })
}

/// A row of menu titles.
#[component]
pub fn Menubar(props: MenubarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::toolbar()
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from(ROOT)))
        .child(props.children)
}

/// Props for [`MenubarMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarMenuProps {
    /// Visible title.
    pub label: Prop<Option<SharedString>>,
    /// Controls open state.
    pub open: Prop<Option<bool>>,
    /// Open initially.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Classes added to the popup.
    pub content_class: Prop<Option<SharedString>>,
    /// Rows.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`MenubarMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenubarMenuEvent {
    /// The menu opened or closed.
    #[args(open)]
    OpenChange(bool),
}

/// One titled dropdown in the bar.
#[component]
pub fn MenubarMenu(props: MenubarMenuProps, cx: Scope<MenubarMenuEvent>) -> impl IntoElement {
    let label = props.label;
    let extra = props.content_class;
    nsh_base::menu()
        .open(props.open)
        .default_open(props.default_open)
        .popup_class(move || Some(common::content_class(extra.get().as_deref())))
        .on_open_change(move |event: &MenuEvent| {
            if let MenuEvent::OpenChange(open, _) = event {
                cx.emit(MenubarMenuEvent::OpenChange(*open));
            }
        })
        .trigger(
            view()
                .app_class(Some(SharedString::from(TITLE)))
                .child(dynamic(move || {
                    label.get().map(|value| text(value).into_element())
                })),
        )
        .child(common::items_view(props.children))
}

/// Props for [`MenubarItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarItemProps {
    /// Visible label.
    pub label: Prop<Option<SharedString>>,
    /// A destructive action.
    #[prop(default)]
    pub destructive: Prop<bool>,
    /// Leaves room for a selection mark.
    #[prop(default)]
    pub inset: Prop<bool>,
    /// Not selectable.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Trailing shortcut text.
    pub shortcut: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// Events emitted by [`MenubarItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenubarItemEvent {
    /// The row was chosen.
    Select,
}

/// One menubar action.
#[component]
pub fn MenubarItem(props: MenubarItemProps, cx: Scope<MenubarItemEvent>) -> impl IntoElement {
    let MenubarItemProps {
        label,
        destructive,
        inset,
        disabled,
        shortcut,
        children,
    } = props;
    let variant = if destructive.get_untracked() {
        MenuItemVariant::Destructive
    } else {
        MenuItemVariant::Default
    };
    common::menu_item_row(disabled, inset, variant)
        .on_select(move || cx.emit(MenubarItemEvent::Select))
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

/// Props for [`MenubarCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarCheckboxItemProps {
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

/// Events emitted by [`MenubarCheckboxItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenubarCheckboxItemEvent {
    /// The requested next value.
    #[args(checked)]
    CheckedChange(bool),
}

/// A checkable menubar row.
#[component]
pub fn MenubarCheckboxItem(
    props: MenubarCheckboxItemProps,
    cx: Scope<MenubarCheckboxItemEvent>,
) -> impl IntoElement {
    let checked = props.checked;
    common::menu_item_row(props.disabled, Prop::new(false), MenuItemVariant::Default)
        .checked(move || Some(checked.get()))
        .app_class(Some(SharedString::from(CHECKABLE)))
        .on_select(move || {
            cx.emit(MenubarCheckboxItemEvent::CheckedChange(
                !checked.get_untracked(),
            ))
        })
        .indicator(dynamic(move || common::check_indicator(checked.get())))
        .child(dynamic(move || {
            props.label.get().map(|label| text(label).into_element())
        }))
        .child(props.children)
}

/// Props for [`MenubarRadioItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarRadioItemProps {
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

/// Events emitted by [`MenubarRadioItem`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenubarRadioItemEvent {
    /// This row was chosen.
    Select,
}

/// A radio-like menubar row.
#[component]
pub fn MenubarRadioItem(
    props: MenubarRadioItemProps,
    cx: Scope<MenubarRadioItemEvent>,
) -> impl IntoElement {
    let checked = props.checked;
    common::menu_item_row(props.disabled, Prop::new(false), MenuItemVariant::Default)
        .role(Some(AccessibilityRole::MenuItemRadio))
        .checked(move || Some(checked.get()))
        .app_class(Some(SharedString::from(CHECKABLE)))
        .on_select(move || cx.emit(MenubarRadioItemEvent::Select))
        .indicator(dynamic(move || common::radio_indicator(checked.get())))
        .child(dynamic(move || {
            props.label.get().map(|label| text(label).into_element())
        }))
        .child(props.children)
}

/// Props for [`MenubarLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarLabelProps {
    /// Label text.
    pub label: Prop<SharedString>,
}

/// A section heading inside a menu.
#[component]
pub fn MenubarLabel(props: MenubarLabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    text(props.label).app_class(Some(SharedString::from(
        "px-2 py-1.5 font-mono text-[11px] font-bold text-muted-foreground",
    )))
}

/// Props for [`MenubarSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarSeparatorProps {}

/// A line between groups.
#[component]
pub fn MenubarSeparator(_props: MenubarSeparatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    common::menu_separator_line()
}

/// Props for [`MenubarShortcut`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenubarShortcutProps {
    /// Keystroke text.
    pub keys: Prop<SharedString>,
}

/// Trailing shortcut text.
#[component]
pub fn MenubarShortcut(props: MenubarShortcutProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    common::menu_shortcut(props.keys)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Menubar>();
    registry.register::<MenubarSub>();
    registry.register::<MenubarMenu>();
    registry.register::<MenubarItem>();
    registry.register::<MenubarCheckboxItem>();
    registry.register::<MenubarRadioItem>();
    registry.register::<MenubarLabel>();
    registry.register::<MenubarSeparator>();
    registry.register::<MenubarShortcut>();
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
            ROOT,
            TITLE,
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
        assert!(names.contains(&"MenubarCheckboxItem".to_owned()));
        assert!(names.contains(&"MenubarRadioItem".to_owned()));
    }

    #[test]
    fn menubar_menu_exposes_controlled_open_state() {
        let mut registry = Registry::ui_set("nsh-glyph");
        register(&mut registry);
        let menu = registry
            .specs()
            .into_iter()
            .find(|spec| spec.export == "MenubarMenu")
            .expect("MenubarMenu is registered");
        assert!(menu.props.iter().any(|prop| prop.name == "open"));
        assert!(menu.events.iter().any(|event| event.name == "openChange"));
    }
}
