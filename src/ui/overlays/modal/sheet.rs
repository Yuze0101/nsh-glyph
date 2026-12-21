//! Edge sheets with native dismissal and focus behavior.

use nsh_core::prelude::*;

use super::dialog::{OVERLAY, close_button};
#[cfg(test)]
use super::open::TRIGGER;
use super::open::{OpenContext, close, trigger, trigger_button};
use crate::cn::cn;

const CONTENT: &str = "fixed z-50 flex flex-col gap-3 rounded-none border border-border \
    bg-background p-4 font-mono text-foreground";
const HEADER: &str = "flex flex-col gap-1 pr-8";
const FOOTER: &str = "mt-auto flex flex-row flex-wrap items-center justify-end gap-2 pt-2";
const TITLE: &str = "font-[family-name:Doto,monospace] text-lg font-bold tracking-tight";
const DESCRIPTION: &str = "text-[13px] leading-relaxed text-muted-foreground";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SheetSide {
    /// Across the top.
    Top,
    /// Down the right side.
    #[default]
    Right,
    /// Across the bottom.
    Bottom,
    /// Down the left side.
    Left,
}

impl SheetSide {
    pub(crate) fn placement(self) -> Placement {
        match self {
            SheetSide::Top => Placement::Top,
            SheetSide::Right => Placement::Right,
            SheetSide::Bottom => Placement::Bottom,
            SheetSide::Left => Placement::Left,
        }
    }

    fn classes(self) -> &'static str {
        match self {
            SheetSide::Right => "inset-y-0 right-0 h-full w-3/4 sm:max-w-sm",
            SheetSide::Left => "inset-y-0 left-0 h-full w-3/4 sm:max-w-sm",
            SheetSide::Top => "inset-x-0 top-0 h-auto",
            SheetSide::Bottom => "inset-x-0 bottom-0 h-auto",
        }
    }
}

pub(crate) fn panel(
    state: OpenContext,
    side: impl Fn() -> Placement + 'static,
    classes: impl Fn() -> SharedString + 'static,
    swipe: bool,
    content: Prop<Children>,
    before: impl Fn() -> Option<AnyElement> + 'static,
    after: impl Fn() -> Option<AnyElement> + 'static,
) -> AnyElement {
    let shown = state.clone();
    let title = state.title;
    nsh_base::sheet()
        .open(move || Some(shown.get()))
        .side(side)
        .close_on_swipe(swipe)
        .accessibility_label(move || title.get())
        .backdrop_class(Some(SharedString::from(OVERLAY)))
        .popup_class(move || Some(classes()))
        .on_open_change(move |event: &nsh_base::SheetEvent| {
            if let nsh_base::SheetEvent::OpenChange(open, _) = event {
                state.set(*open);
            }
        })
        .child(dynamic(before))
        .child(content)
        .child(dynamic(after))
        .into_element()
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional content that opens the sheet. Prefer a [`SheetTrigger`]
    /// child; this slot remains for backward compatibility.
    pub trigger: Prop<Option<Slot>>,
    /// The [`SheetTrigger`] and [`SheetContent`] parts.
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum SheetEvent {
    /// The requested open state.
    #[args(open)]
    OpenChange(bool),
}

/// A modal panel that slides in from an edge of the screen.
#[component]
pub fn Sheet(props: SheetProps, cx: Scope<SheetEvent>) -> impl IntoElement {
    let state = OpenContext::new(props.open, props.default_open, move |open| {
        cx.emit(SheetEvent::OpenChange(open))
    })
    .provide();
    view()
        .child(trigger(props.trigger, state))
        .child(props.children)
}

/// Props for [`SheetTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetTriggerProps {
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

/// The pressable that opens and closes a [`Sheet`].
#[component]
pub fn SheetTrigger(props: SheetTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let state = OpenContext::of("SheetTrigger");
    trigger_button(
        state,
        props.label,
        props.accessibility_label,
        props.disabled,
        props.children,
    )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetContentProps {
    /// The edge of the screen.
    #[prop(default)]
    pub side: Prop<SheetSide>,
    /// Shows the corner close button.
    #[prop(default = true)]
    pub show_close_button: Prop<bool>,
    /// Additional classes for the sheet panel.
    pub class: Prop<Option<SharedString>>,
    /// Header, body and footer.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The edge panel inside a [`Sheet`].
#[component]
pub fn SheetContent(props: SheetContentProps) -> impl IntoElement {
    let state = OpenContext::of("SheetContent");
    let closer = state.clone();
    panel(
        state,
        move || props.side.get().placement(),
        move || {
            let class = props.class.get();
            cn([
                CONTENT,
                props.side.get().classes(),
                class.as_deref().unwrap_or(""),
            ])
        },
        false,
        props.children,
        || None,
        move || {
            props
                .show_close_button
                .get()
                .then(|| close_button(closer.clone()).into_element())
        },
    )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetPartProps {
    /// Nested content.
    pub children: Prop<Children>,
}

/// The title and description area of a [`SheetContent`].
#[component]
pub fn SheetHeader(props: SheetPartProps) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(HEADER)))
        .child(props.children)
}

/// The action row of a [`SheetContent`].
#[component]
pub fn SheetFooter(props: SheetPartProps) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(FOOTER)))
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetTextProps {
    /// The text shown and registered with the sheet.
    pub text: Prop<SharedString>,
}

/// The title that names a [`Sheet`].
#[component]
pub fn SheetTitle(props: SheetTextProps) -> impl IntoElement {
    OpenContext::of("SheetTitle").register_title(move || Some(props.text.get()));
    text(props.text).app_class(Some(SharedString::from(TITLE)))
}

/// Supporting text below a [`SheetTitle`].
#[component]
pub fn SheetDescription(props: SheetTextProps) -> impl IntoElement {
    OpenContext::of("SheetDescription").register_description(move || Some(props.text.get()));
    text(props.text).app_class(Some(SharedString::from(DESCRIPTION)))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetCloseProps {
    /// The app's element that closes the sheet.
    pub button: Prop<Option<Slot>>,
}

/// An app-provided element that closes a [`Sheet`].
#[component]
pub fn SheetClose(props: SheetCloseProps) -> impl IntoElement {
    view().child(close(props.button, "SheetClose"))
}

impl SheetContentElement {
    /// `.side(SheetSide::Top)`.
    pub fn top(self) -> Self {
        self.side(SheetSide::Top)
    }
    /// `.side(SheetSide::Bottom)`.
    pub fn bottom(self) -> Self {
        self.side(SheetSide::Bottom)
    }
    /// `.side(SheetSide::Left)`.
    pub fn left(self) -> Self {
        self.side(SheetSide::Left)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut classes = vec![
            OVERLAY,
            CONTENT,
            HEADER,
            FOOTER,
            TITLE,
            DESCRIPTION,
            TRIGGER,
        ];
        for side in [
            SheetSide::Top,
            SheetSide::Right,
            SheetSide::Bottom,
            SheetSide::Left,
        ] {
            classes.push(side.classes());
        }
        let all = classes.join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
