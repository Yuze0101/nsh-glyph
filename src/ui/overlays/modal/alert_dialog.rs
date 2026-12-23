//! Confirmation dialogs with alert-dialog semantics.

use nsh_core::prelude::*;

use super::dialog::modal;
#[cfg(test)]
use super::open::TRIGGER;
use super::open::{OpenContext, trigger, trigger_button};
use crate::cn::cn;
use crate::ui::foundation::style::sx;
use crate::{ButtonSize, ButtonVariant};

const CONTENT: &str = sx![
    "relative z-50 flex w-full flex-col gap-4",
    square,
    "border",
    line,
    canvas_bg,
    "p-5",
    mono,
    ink,
    "outline-none",
];
const HEADER: &str = "flex flex-col gap-1";
const FOOTER: &str = "flex flex-row flex-wrap items-center justify-end gap-2 pt-2";
const TITLE: &str = sx![display, "text-lg font-bold tracking-tight"];
const DESCRIPTION: &str = sx![body, "leading-relaxed", muted_ink];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AlertDialogSize {
    /// Standard confirmation width.
    #[default]
    Default,
    /// Compact confirmation.
    Sm,
}

impl AlertDialogSize {
    fn classes(self) -> &'static str {
        match self {
            AlertDialogSize::Default => "sm:max-w-lg",
            AlertDialogSize::Sm => "max-w-xs",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional custom content that opens it. Prefer an [`AlertDialogTrigger`]
    /// child.
    pub trigger: Prop<Option<Slot>>,
    /// The [`AlertDialogTrigger`] and [`AlertDialogContent`] parts.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertDialogEvent {
    /// The requested open state.
    #[args(open)]
    OpenChange(bool),
}

/// A modal that asks for an explicit confirmation.
#[component]
pub fn AlertDialog(props: AlertDialogProps, cx: Scope<AlertDialogEvent>) -> impl IntoElement {
    let state = OpenContext::new(props.open, props.default_open, move |open| {
        cx.emit(AlertDialogEvent::OpenChange(open))
    })
    .provide();
    view()
        .child(trigger(props.trigger, state))
        .child(props.children)
}

/// Props for [`AlertDialogTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogTriggerProps {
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

/// The pressable that opens an [`AlertDialog`] for an explicit confirmation.
#[component]
pub fn AlertDialogTrigger(props: AlertDialogTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let state = OpenContext::of("AlertDialogTrigger");
    trigger_button(
        state,
        props.label,
        props.accessibility_label,
        props.disabled,
        props.children,
    )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogContentProps {
    /// Standard or compact.
    #[prop(default)]
    pub size: Prop<AlertDialogSize>,
    /// Header, body and actions, made on each opening.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The hard-edged panel inside an [`AlertDialog`]. It draws the alert
/// overlay while the alert is open.
#[component]
pub fn AlertDialogContent(props: AlertDialogContentProps) -> impl IntoElement {
    let state = OpenContext::of("AlertDialogContent");
    modal(state, AccessibilityRole::AlertDialog, false, move || {
        view()
            .app_class(move || Some(cn([CONTENT, props.size.get().classes()])))
            .child(props.children)
            .into_element()
    })
}

/// Props for [`AlertDialogMedia`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogMediaProps {
    /// The icon or glyph.
    pub children: Prop<Children>,
}

/// The leading icon area of a confirmation.
#[component]
pub fn AlertDialogMedia(props: AlertDialogMediaProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from(sx![
            "flex size-10 shrink-0 items-center justify-center border",
            line,
            card_bg,
            mono,
            body,
            "font-bold",
            signal_ink,
        ])))
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogPartProps {
    /// Nested content.
    pub children: Prop<Children>,
}

/// The title and description area of an [`AlertDialogContent`].
#[component]
pub fn AlertDialogHeader(props: AlertDialogPartProps) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(HEADER)))
        .child(props.children)
}

/// The action row of an [`AlertDialogContent`].
#[component]
pub fn AlertDialogFooter(props: AlertDialogPartProps) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(FOOTER)))
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogTextProps {
    /// The text shown and registered with the modal.
    pub text: Prop<SharedString>,
}

/// The title that names an [`AlertDialog`].
#[component]
pub fn AlertDialogTitle(props: AlertDialogTextProps) -> impl IntoElement {
    OpenContext::of("AlertDialogTitle").register_title(move || Some(props.text.get()));
    text(props.text).app_class(Some(SharedString::from(TITLE)))
}

/// Supporting text below an [`AlertDialogTitle`].
#[component]
pub fn AlertDialogDescription(props: AlertDialogTextProps) -> impl IntoElement {
    OpenContext::of("AlertDialogDescription").register_description(move || Some(props.text.get()));
    text(props.text).app_class(Some(SharedString::from(DESCRIPTION)))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDialogActionProps {
    /// The button label.
    pub label: Prop<SharedString>,
    /// Optional visual variant.
    pub variant: Prop<Option<ButtonVariant>>,
    /// Button size.
    #[prop(default)]
    pub size: Prop<ButtonSize>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertDialogActionEvent {
    /// The action was pressed and the dialog closed.
    Press,
}

fn action_button(
    props: AlertDialogActionProps,
    cx: Scope<AlertDialogActionEvent>,
    fallback: ButtonVariant,
    part: &str,
) -> crate::ButtonElement {
    let state = OpenContext::of(part);
    crate::button(props.label.get_untracked())
        .variant(props.variant.get_untracked().unwrap_or(fallback))
        .size(props.size.get_untracked())
        .on_press(move || {
            cx.emit(AlertDialogActionEvent::Press);
            state.set(false);
        })
}

/// The confirming action of an [`AlertDialog`].
#[component]
pub fn AlertDialogAction(
    props: AlertDialogActionProps,
    cx: Scope<AlertDialogActionEvent>,
) -> impl IntoElement {
    action_button(props, cx, ButtonVariant::Default, "AlertDialogAction")
}

/// The cancel action of an [`AlertDialog`].
#[component]
pub fn AlertDialogCancel(
    props: AlertDialogActionProps,
    cx: Scope<AlertDialogActionEvent>,
) -> impl IntoElement {
    action_button(props, cx, ButtonVariant::Outline, "AlertDialogCancel")
}

impl AlertDialogContentElement {
    /// `.size(AlertDialogSize::Sm)`.
    pub fn sm(self) -> Self {
        self.size(AlertDialogSize::Sm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut classes = vec![CONTENT, HEADER, FOOTER, TITLE, DESCRIPTION, TRIGGER];
        classes.push(AlertDialogSize::Default.classes());
        classes.push(AlertDialogSize::Sm.classes());
        let all = classes.join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
