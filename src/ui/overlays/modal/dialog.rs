//! Hard-edged modal dialogs on `nsh/base`'s modal layer.
//!
//! NSH 0.9 themes have no dedicated overlay token. The backdrop therefore
//! uses the semantic `muted-foreground` token at half opacity: it remains a
//! readable neutral scrim in both light and dark themes without assuming the
//! backdrop is black.

use nsh_core::prelude::*;

use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

#[cfg(test)]
use super::open::TRIGGER;
use super::open::{OpenContext, close, trigger, trigger_button};
use crate::cn::cn;

pub(crate) const OVERLAY: &str = "fixed inset-0 z-50 bg-muted-foreground/50";
pub(crate) const CENTER: &str = "fixed inset-0 z-50 flex items-center justify-center p-4";
const CONTENT: &str = "relative z-50 flex w-full flex-col gap-4 rounded-none border \
    border-border bg-background p-6 font-mono text-foreground outline-none \
    max-h-full min-h-0 overflow-hidden sm:max-w-lg";
const CLOSE: &str = "absolute right-4 top-4 h-8 w-8 cursor-pointer items-center justify-center \
    border border-border bg-card font-mono text-[13px] font-semibold text-foreground \
    hover:border-foreground hover:bg-secondary hover:text-foreground active:translate-y-px \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const HEADER: &str = "flex shrink-0 flex-col gap-1 pr-10";
const FOOTER: &str = "flex shrink-0 flex-row flex-wrap items-center justify-end gap-2 pt-2";
const TITLE: &str = "font-[family-name:Doto,monospace] text-lg font-bold tracking-tight";
const DESCRIPTION: &str = "text-[13px] leading-relaxed text-muted-foreground";
const BODY_ROOT: &str = "flex min-h-0 w-full flex-none flex-col";
const BODY_SCROLL: &str = "min-h-0 w-full";
const BODY_CONTENT: &str = "flex w-full flex-col gap-3";
const BODY_CONTENT_GUTTER: &str = "pr-3";

/// Shows the modal overlay while `state` is open; `content` draws the card.
pub(crate) fn modal(
    state: OpenContext,
    role: AccessibilityRole,
    overlay_closes: bool,
    content: impl Fn() -> AnyElement + 'static,
) -> AnyElement {
    let shown = state.clone();
    when(
        move || shown.get(),
        move || {
            let title = state.title;
            let description = state.description;
            let cancel = state.clone();
            let press = state.clone();
            nsh_base::dialog()
                .role(role)
                .animation(ModalAnimation::Fade)
                .label(move || title.get().unwrap_or_default())
                .accessibility_description(move || description.get().unwrap_or_default())
                .on_cancel(move || cancel.set(false))
                .flex_1()
                .child(
                    view()
                        .app_class(Some(SharedString::from(OVERLAY)))
                        .focusable(false)
                        .on_press(move || {
                            if overlay_closes {
                                press.set(false);
                            }
                        }),
                )
                .child(
                    view()
                        .app_class(Some(SharedString::from(CENTER)))
                        .pointer_events(PointerEvents::BoxNone)
                        .child(content()),
                )
        },
    )
    .into_element()
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Optional content that toggles the dialog. Prefer a [`DialogTrigger`]
    /// child; this slot remains for backward compatibility.
    pub trigger: Prop<Option<Slot>>,
    /// The [`DialogTrigger`] and [`DialogContent`] parts.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// The requested open state.
    #[args(open)]
    OpenChange(bool),
}

/// A modal dialog with native focus containment and Escape dismissal.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let state = OpenContext::new(props.open, props.default_open, move |open| {
        cx.emit(DialogEvent::OpenChange(open))
    })
    .provide();
    view()
        .child(trigger(props.trigger, state))
        .child(props.children)
}

/// Props for [`DialogTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogTriggerProps {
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

/// The pressable that opens and closes a [`Dialog`].
#[component]
pub fn DialogTrigger(props: DialogTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let state = OpenContext::of("DialogTrigger");
    trigger_button(
        state,
        props.label,
        props.accessibility_label,
        props.disabled,
        props.children,
    )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogContentProps {
    /// Shows the corner close button.
    #[prop(default = true)]
    pub show_close_button: Prop<bool>,
    /// Header, body and footer, made on each opening.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

pub(crate) fn close_button(state: OpenContext) -> View {
    view()
        .role(AccessibilityRole::Button)
        .label("Close")
        .cursor_pointer()
        .app_class(Some(SharedString::from(CLOSE)))
        .on_press(move || state.set(false))
        .child(pixel_icon_inline(
            "close",
            PixelIconSize::Sm,
            PixelIconTone::Inherit,
        ))
}

/// The hard-edged panel inside a [`Dialog`]. It draws the dialog overlay
/// while the dialog is open.
#[component]
pub fn DialogContent(props: DialogContentProps) -> impl IntoElement {
    let state = OpenContext::of("DialogContent");
    let closer = state.clone();
    modal(state, AccessibilityRole::Dialog, true, move || {
        let closer = closer.clone();
        view()
            .app_class(Some(SharedString::from(CONTENT)))
            .child(props.children)
            .child(when(
                move || props.show_close_button.get(),
                move || close_button(closer.clone()),
            ))
            .into_element()
    })
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogPartProps {
    /// Nested content.
    pub children: Prop<Children>,
}

/// The maximum height of a scrollable [`DialogBody`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DialogBodySize {
    /// 160 points.
    Sm,
    /// 320 points.
    #[default]
    Md,
    /// 480 points.
    Lg,
}

impl DialogBodySize {
    fn points(self) -> f32 {
        match self {
            DialogBodySize::Sm => 160.0,
            DialogBodySize::Md => 320.0,
            DialogBodySize::Lg => 480.0,
        }
    }
}

/// Props for [`DialogBody`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogBodyProps {
    /// The tallest the body grows before scrolling.
    #[prop(default)]
    pub size: Prop<DialogBodySize>,
    /// Reserves trailing padding for a scrollbar.
    #[prop(default = true)]
    pub gutter: Prop<bool>,
    /// Spoken name for the scrollable region.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Scrollable content between the header and footer.
    pub children: Prop<Children>,
}

/// The title and description area of a [`DialogContent`].
#[component]
pub fn DialogHeader(props: DialogPartProps) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(HEADER)))
        .child(props.children)
}

/// The action row of a [`DialogContent`].
#[component]
pub fn DialogFooter(props: DialogPartProps) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(FOOTER)))
        .child(props.children)
}

/// The bounded, scrollable middle of a [`DialogContent`].
#[component]
pub fn DialogBody(props: DialogBodyProps) -> impl IntoElement {
    let size = props.size;
    view().app_class(Some(SharedString::from(BODY_ROOT))).child(
        scroll()
            .app_class(Some(SharedString::from(BODY_SCROLL)))
            .style_with(move |style| style.max_h(px(size.get().points())))
            .optional_label(props.accessibility_label)
            .child(
                view()
                    .app_class(move || {
                        Some(cn([
                            BODY_CONTENT,
                            if props.gutter.get() {
                                BODY_CONTENT_GUTTER
                            } else {
                                ""
                            },
                        ]))
                    })
                    .child(props.children),
            ),
    )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogTextProps {
    /// The text shown and registered with the modal.
    pub text: Prop<SharedString>,
}

/// The title that names a [`Dialog`].
#[component]
pub fn DialogTitle(props: DialogTextProps) -> impl IntoElement {
    OpenContext::of("DialogTitle").register_title(move || Some(props.text.get()));
    text(props.text).app_class(Some(SharedString::from(TITLE)))
}

/// Supporting text below a [`DialogTitle`].
#[component]
pub fn DialogDescription(props: DialogTextProps) -> impl IntoElement {
    OpenContext::of("DialogDescription").register_description(move || Some(props.text.get()));
    text(props.text).app_class(Some(SharedString::from(DESCRIPTION)))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogCloseProps {
    /// The app's element that closes the dialog.
    pub button: Prop<Option<Slot>>,
}

/// An app-provided element that closes a [`Dialog`].
#[component]
pub fn DialogClose(props: DialogCloseProps) -> impl IntoElement {
    view().child(close(props.button, "DialogClose"))
}

#[cfg(test)]
pub(crate) fn all_classes() -> SharedString {
    cn([
        OVERLAY,
        CENTER,
        CONTENT,
        CLOSE,
        HEADER,
        FOOTER,
        TITLE,
        DESCRIPTION,
        BODY_ROOT,
        BODY_SCROLL,
        BODY_CONTENT,
        BODY_CONTENT_GUTTER,
        TRIGGER,
    ])
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(super::all_classes().as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
