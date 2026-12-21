//! A terminal-style desktop navigation menu with one shared viewport.

use std::rc::Rc;

use nsh_base::{SelectItem, toolbar};
use nsh_core::{geometry::Axis, keymap::When, prelude::*};

use crate::cn::cn;

const ROOT: &str = "relative flex max-w-full flex-row flex-wrap items-center gap-1 border \
    border-border bg-card p-1";
const LIST: &str = "flex flex-row flex-wrap items-center gap-1";
const ITEM: &str = "flex";
const TRIGGER: &str = "relative flex h-8 cursor-pointer items-center border-b-2 border-transparent \
    px-3 py-1.5 font-mono text-[13px] font-bold text-foreground \
    hover:bg-accent hover:text-accent-foreground \
    focus-visible:bg-accent focus-visible:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:text-muted-foreground";
const TRIGGER_OPEN: &str = "border-b-primary bg-accent text-accent-foreground hover:bg-accent hover:text-accent-foreground focus-visible:bg-accent focus-visible:text-accent-foreground";
const CONTENT: &str = "w-72 border border-border bg-popover p-1 font-mono text-popover-foreground";
const HEADING: &str = "px-2 py-1 font-mono text-[11px] font-bold \
    text-muted-foreground";
const PANEL: &str = "flex w-full flex-col gap-0.5";
const LINK: &str = "flex w-full cursor-pointer flex-row items-center px-2 py-1.5 font-mono \
    text-[13px] font-bold text-foreground hover:bg-accent hover:text-accent-foreground \
    focus-visible:bg-accent focus-visible:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:text-muted-foreground";

/// One top-level entry of a [`NavigationMenu`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct NavigationMenuEntry {
    /// Visible trigger label.
    pub label: SharedString,
    /// Links or actions under it.
    #[prop(default)]
    pub items: Vec<SelectItem>,
}

impl NavigationMenuEntry {
    /// An entry labelled `label` with `items`.
    pub fn new(
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = SelectItem>,
    ) -> Self {
        Self {
            label: label.into(),
            items: items.into_iter().collect(),
        }
    }
}

/// Props for [`NavigationMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuProps {
    /// Top-level entries.
    #[prop(default)]
    pub items: Prop<Vec<NavigationMenuEntry>>,
    /// Controlled open state. Without it the menu owns the value.
    pub open: Prop<Option<bool>>,
    /// Open initially while `open` is unset.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Spoken label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`NavigationMenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavigationMenuEvent {
    /// An entry's item was chosen.
    #[args(id)]
    Select(SharedString),
    /// The shared viewport opened or closed.
    #[args(open)]
    OpenChange(bool),
}

/// A row of hover- and focus-open navigation menus sharing one viewport.
#[component]
pub fn NavigationMenu(
    props: NavigationMenuProps,
    cx: Scope<NavigationMenuEvent>,
) -> impl IntoElement {
    let items = props.items;
    let controlled = props.open;
    let own_open = signal(props.default_open.get_untracked());
    let shown = computed(move || controlled.get().unwrap_or_else(|| own_open.get()));
    let active_label = signal(None::<SharedString>);
    let visible_label = computed(move || {
        let entries = items.get();
        active_label
            .get()
            .filter(|label| entries.iter().any(|entry| entry.label == *label))
            .or_else(|| entries.first().map(|entry| entry.label.clone()))
    });
    let request_open: Rc<dyn Fn(bool)> = Rc::new(move |next| {
        if shown.get_untracked() == next {
            return;
        }
        if controlled.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(NavigationMenuEvent::OpenChange(next));
    });
    let select: Rc<dyn Fn(SharedString)> =
        Rc::new(move |id| cx.emit(NavigationMenuEvent::Select(id)));
    let anchor = element_ref();
    let first_link = element_ref();
    let last_link = element_ref();
    let bar_focused = signal(false);
    let active_trigger = stored(None::<ElementRef>);
    let label = props.accessibility_label;

    let close_and_refocus: Rc<dyn Fn()> = {
        let request_open = request_open.clone();
        Rc::new(move || {
            request_open(false);
            active_trigger.with(|trigger| {
                if let Some(trigger) = trigger {
                    trigger.focus();
                }
            });
        })
    };
    {
        let request_open = request_open.clone();
        effect(move || {
            if !shown.get() || !bar_focused.get() {
                return;
            }
            let first = first_link;
            let last = last_link;
            on_key_with(
                "down",
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| first.focus(),
            );
            on_key_with(
                "up",
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| last.focus(),
            );
            let tab_request = request_open.clone();
            on_key_with(
                "tab",
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| tab_request(false),
            );
        });
    }

    let triggers = {
        let request_open = request_open.clone();
        each(
            items,
            |entry| entry.label.clone(),
            move |entry, _| {
                let label = entry.get().label;
                let trigger_ref = element_ref();
                let open_label = label.clone();
                let open = computed(move || {
                    shown.get() && visible_label.get().as_ref() == Some(&open_label)
                });

                let focus_label = entry.get().label;
                let focus_request = request_open.clone();
                trigger_ref.on_focus_in(move || {
                    active_label.set(Some(focus_label.clone()));
                    active_trigger.with(|trigger| *trigger = Some(trigger_ref));
                    bar_focused.set(true);
                    focus_request(true);
                });
                trigger_ref.on_focus_out(move || bar_focused.set(false));

                let hover_label = entry.get().label;
                let hover_request = request_open.clone();
                let press_label = entry.get().label;
                let press_request = request_open.clone();
                view()
                    .app_class(Some(SharedString::from(ITEM)))
                    .element_ref(&trigger_ref)
                    .on_mouse_enter(move |_: &MouseEvent| {
                        active_label.set(Some(hover_label.clone()));
                        active_trigger.with(|trigger| *trigger = Some(trigger_ref));
                        hover_request(true);
                    })
                    .child(
                        nsh_base::button()
                            .accessibility_label(label.clone())
                            .expanded(move || Some(open.get()))
                            .has_popup(true)
                            .app_class(move || Some(trigger_classes(open.get())))
                            .on_press(move || {
                                active_label.set(Some(press_label.clone()));
                                active_trigger.with(|trigger| *trigger = Some(trigger_ref));
                                press_request(true);
                            })
                            .child(text(label)),
                    )
            },
        )
    };

    let viewport = {
        let request_open = request_open.clone();
        let close_and_refocus = close_and_refocus.clone();
        let select = select.clone();
        move || {
            let request_open = request_open.clone();
            let close_and_refocus = close_and_refocus.clone();
            let select = select.clone();
            let cancel = close_and_refocus.clone();
            overlay()
                .anchor_content(&anchor)
                .placement(Placement::Bottom)
                .align(Align::Start)
                .offset(px(4.0))
                .role(AccessibilityRole::Menu)
                .optional_label(move || visible_label.get())
                .app_class(Some(SharedString::from(CONTENT)))
                .on_press_outside(move |_: &Point<Points>| request_open(false))
                .on_cancel(move || cancel())
                .child(dynamic(move || {
                    let entries = items.get();
                    let active = visible_label.get();
                    let entry = active
                        .as_ref()
                        .and_then(|label| entries.iter().find(|entry| entry.label == *label))
                        .cloned()
                        .unwrap_or_default();
                    let count = entry.items.len();
                    let mut links = toolbar()
                        .axis(Axis::Vertical)
                        .app_class(Some(SharedString::from(PANEL)));
                    for (index, item) in entry.items.into_iter().enumerate() {
                        let id = item.value;
                        let title = item.title;
                        let close_and_refocus = close_and_refocus.clone();
                        let select = select.clone();
                        let mut link = nsh_base::button()
                            .role(AccessibilityRole::Menuitem)
                            .accessibility_label(title.clone())
                            .disabled(item.disabled)
                            .app_class(Some(SharedString::from(LINK)))
                            .on_press(move || {
                                select(id.clone());
                                close_and_refocus();
                            })
                            .child(text(title));
                        if index == 0 {
                            link = link.element_ref(&first_link);
                        }
                        if index + 1 == count {
                            link = link.element_ref(&last_link);
                        }
                        links = links.child(link);
                    }
                    view()
                        .flex_col()
                        .child(
                            text(format!(":: {}", entry.label))
                                .app_class(Some(SharedString::from(HEADING))),
                        )
                        .child(links)
                }))
        }
    };

    view()
        .element_ref(&anchor)
        .role(AccessibilityRole::Navigation)
        .optional_label(label)
        .app_class(Some(SharedString::from(ROOT)))
        .child(
            toolbar()
                .accessibility_label(label)
                .app_class(Some(SharedString::from(LIST)))
                .child(triggers),
        )
        .child(when(shown, viewport))
}

fn trigger_classes(open: bool) -> SharedString {
    cn([TRIGGER, if open { TRIGGER_OPEN } else { "" }])
}

/// Props for [`NavigationMenuList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuListProps {
    /// Entries.
    pub children: Prop<Children>,
}

/// A presentational navigation row.
#[component]
pub fn NavigationMenuList(props: NavigationMenuListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Menubar)
        .app_class(Some(SharedString::from(LIST)))
        .child(props.children)
}

/// Props for [`NavigationMenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuItemProps {
    /// Entry content.
    pub children: Prop<Children>,
}

/// A presentational navigation entry.
#[component]
pub fn NavigationMenuItem(props: NavigationMenuItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(ITEM)))
        .child(props.children)
}

/// Props for [`NavigationMenuTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuTriggerProps {
    /// Visible label.
    pub label: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// A presentational navigation trigger.
#[component]
pub fn NavigationMenuTrigger(
    props: NavigationMenuTriggerProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let label = props.label;
    view()
        .role(AccessibilityRole::Button)
        .app_class(Some(SharedString::from(TRIGGER)))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// Props for [`NavigationMenuContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuContentProps {
    /// Links.
    pub children: Prop<Children>,
}

/// A presentational navigation surface.
#[component]
pub fn NavigationMenuContent(
    props: NavigationMenuContentProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Menu)
        .app_class(Some(SharedString::from(CONTENT)))
        .child(props.children)
}

/// Props for [`NavigationMenuLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationMenuLinkProps {
    /// Visible label.
    pub label: Prop<Option<SharedString>>,
    /// Destination.
    pub href: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// A presentational navigation link.
#[component]
pub fn NavigationMenuLink(props: NavigationMenuLinkProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    nsh_base::link()
        .href(props.href)
        .accessibility_label(move || label.get())
        .app_class(Some(SharedString::from(LINK)))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<NavigationMenu>();
    registry.register::<NavigationMenuList>();
    registry.register::<NavigationMenuItem>();
    registry.register::<NavigationMenuTrigger>();
    registry.register::<NavigationMenuContent>();
    registry.register::<NavigationMenuLink>();
}

#[cfg(test)]
mod tests {
    use super::super::common;
    use super::*;
    use crate::cn::cn;
    use nsh_core::element::Registry;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            common::all_classes().as_ref(),
            ROOT,
            LIST,
            ITEM,
            TRIGGER,
            TRIGGER_OPEN,
            CONTENT,
            HEADING,
            PANEL,
            LINK,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn navigation_menu_exports_its_complete_surface() {
        let mut registry = Registry::ui_set("nsh-glyph");
        register(&mut registry);
        let names: Vec<_> = registry
            .specs()
            .into_iter()
            .map(|spec| spec.export.clone())
            .collect();
        for name in [
            "NavigationMenu",
            "NavigationMenuList",
            "NavigationMenuItem",
            "NavigationMenuTrigger",
            "NavigationMenuContent",
            "NavigationMenuLink",
        ] {
            assert!(names.iter().any(|export| export == name), "{name} missing");
        }
        let menu = registry
            .specs()
            .into_iter()
            .find(|spec| spec.export == "NavigationMenu")
            .expect("NavigationMenu is registered");
        assert!(menu.props.iter().any(|prop| prop.name == "open"));
        assert!(menu.events.iter().any(|event| event.name == "openChange"));
        assert!(menu.events.iter().any(|event| event.name == "select"));
    }
}
