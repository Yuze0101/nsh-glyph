//! Draggable edge drawers built on native sheet behavior.

use nsh_core::prelude::*;

#[cfg(test)]
use super::open::TRIGGER;
use super::open::{OpenContext, close, trigger, trigger_button};
use super::sheet::panel;
use crate::cn::cn;

const CONTENT: &str = "fixed z-50 flex h-auto flex-col rounded-none border border-border \
    bg-background p-4 font-mono text-foreground";
const HANDLE: &str = "mx-auto mb-2 h-1 w-16 bg-muted-foreground";
const HEADER: &str = "flex flex-col gap-1";
const FOOTER: &str = "mt-auto flex flex-row flex-wrap items-center justify-end gap-2 pt-2";
const TITLE: &str = "font-[family-name:Doto,monospace] text-lg font-bold tracking-tight";
const DESCRIPTION: &str = "text-[13px] leading-relaxed text-muted-foreground";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DrawerDirection {
    /// Across the top.
    Top,
    /// Down the right side.
    Right,
    /// Across the bottom.
    #[default]
    Bottom,
    /// Down the left side.
    Left,
}

impl DrawerDirection {
    fn placement(self) -> Placement {
        match self {
            DrawerDirection::Top => Placement::Top,
            DrawerDirection::Right => Placement::Right,
            DrawerDirection::Bottom => Placement::Bottom,
            DrawerDirection::Left => Placement::Left,
        }
    }

    fn classes(self) -> &'static str {
        match self {
            DrawerDirection::Top => "inset-x-0 top-0 max-h-[80%]",
            DrawerDirection::Right => "inset-y-0 right-0 w-3/4 sm:max-w-sm",
            DrawerDirection::Bottom => "inset-x-0 bottom-0 max-h-[80%]",
            DrawerDirection::Left => "inset-y-0 left-0 w-3/4 sm:max-w-sm",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional content that opens the drawer. Prefer a [`DrawerTrigger`]
    /// child; this slot remains for backward compatibility.
    pub trigger: Prop<Option<Slot>>,
    /// The [`DrawerTrigger`] and [`DrawerContent`] parts.
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrawerEvent {
    /// The requested open state.
    #[args(open)]
    OpenChange(bool),
}

/// A draggable modal panel that slides in from an edge.
#[component]
pub fn Drawer(props: DrawerProps, cx: Scope<DrawerEvent>) -> impl IntoElement {
    let state = OpenContext::new(props.open, props.default_open, move |open| {
        cx.emit(DrawerEvent::OpenChange(open))
    })
    .provide();
    view()
        .child(trigger(props.trigger, state))
        .child(props.children)
}

/// Props for [`DrawerTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerTriggerProps {
    /// Visible label.
    pub label: Prop<Option<SharedString>>,
    /// Spoken name, when the label is not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Blocks opening.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Additional content after the label.
    pub children: Prop<Children>,
}

/// The pressable that opens and closes a [`Drawer`].
#[component]
pub fn DrawerTrigger(props: DrawerTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let state = OpenContext::of("DrawerTrigger");
    trigger_button(
        state,
        props.label,
        props.accessibility_label,
        props.disabled,
        props.children,
    )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerContentProps {
    /// The edge of the screen.
    #[prop(default)]
    pub direction: Prop<DrawerDirection>,
    /// Additional classes for the drawer panel.
    pub class: Prop<Option<SharedString>>,
    /// Header, body and footer.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The edge panel inside a [`Drawer`].
#[component]
pub fn DrawerContent(props: DrawerContentProps) -> impl IntoElement {
    let state = OpenContext::of("DrawerContent");
    panel(
        state,
        move || props.direction.get().placement(),
        move || {
            let class = props.class.get();
            cn([
                CONTENT,
                props.direction.get().classes(),
                class.as_deref().unwrap_or(""),
            ])
        },
        true,
        props.children,
        move || {
            (props.direction.get() == DrawerDirection::Bottom).then(|| {
                view()
                    .app_class(Some(SharedString::from(HANDLE)))
                    .into_element()
            })
        },
        || None,
    )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerPartProps {
    /// Nested content.
    pub children: Prop<Children>,
}

/// The title and description area of a [`DrawerContent`].
#[component]
pub fn DrawerHeader(props: DrawerPartProps) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(HEADER)))
        .child(props.children)
}

/// The action row of a [`DrawerContent`].
#[component]
pub fn DrawerFooter(props: DrawerPartProps) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(FOOTER)))
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerTextProps {
    /// The text shown and registered with the drawer.
    pub text: Prop<SharedString>,
}

/// The title that names a [`Drawer`].
#[component]
pub fn DrawerTitle(props: DrawerTextProps) -> impl IntoElement {
    OpenContext::of("DrawerTitle").register_title(move || Some(props.text.get()));
    text(props.text).app_class(Some(SharedString::from(TITLE)))
}

/// Supporting text below a [`DrawerTitle`].
#[component]
pub fn DrawerDescription(props: DrawerTextProps) -> impl IntoElement {
    OpenContext::of("DrawerDescription").register_description(move || Some(props.text.get()));
    text(props.text).app_class(Some(SharedString::from(DESCRIPTION)))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerCloseProps {
    /// The app's element that closes the drawer.
    pub button: Prop<Option<Slot>>,
}

/// An app-provided element that closes a [`Drawer`].
#[component]
pub fn DrawerClose(props: DrawerCloseProps) -> impl IntoElement {
    view().child(close(props.button, "DrawerClose"))
}

impl DrawerContentElement {
    /// `.direction(DrawerDirection::Top)`.
    pub fn top(self) -> Self {
        self.direction(DrawerDirection::Top)
    }
    /// `.direction(DrawerDirection::Right)`.
    pub fn right(self) -> Self {
        self.direction(DrawerDirection::Right)
    }
    /// `.direction(DrawerDirection::Left)`.
    pub fn left(self) -> Self {
        self.direction(DrawerDirection::Left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut classes = vec![CONTENT, HANDLE, HEADER, FOOTER, TITLE, DESCRIPTION, TRIGGER];
        for direction in [
            DrawerDirection::Top,
            DrawerDirection::Right,
            DrawerDirection::Bottom,
            DrawerDirection::Left,
        ] {
            classes.push(direction.classes());
        }
        let all = classes.join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
