//! Controlled toast notifications.

use std::time::Duration;

use nsh_core::prelude::*;
use nsh_core::time::{Instant, now};

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const TOAST: &str = "flex w-full flex-row items-start gap-2 border border-border bg-popover p-3 \
    font-mono text-popover-foreground transition";
const CONTENT: &str = "flex min-w-0 flex-1 flex-col gap-1";
const TITLE: &str = "font-mono text-[13px] font-bold";
const DESCRIPTION: &str = "text-[13px] leading-relaxed text-muted-foreground";
const ACTION: &str = "ml-auto flex shrink-0 flex-row items-center gap-2";
const CLOSE: &str = "cursor-pointer focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";
const HOST: &str = "fixed z-50 flex w-80 flex-col gap-2";
const STARTING: &str = "opacity-0 translate-y-2";
const ENDING: &str = "opacity-0 translate-y-2";

/// Toast tone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ToastTone {
    /// Neutral.
    #[default]
    Default,
    /// Successful.
    Success,
    /// Informational.
    Info,
    /// Warning.
    Warning,
    /// Error.
    Danger,
}

impl ToastTone {
    pub(crate) fn icon(self) -> &'static str {
        match self {
            ToastTone::Default => "circle-info",
            ToastTone::Success => "check",
            ToastTone::Info => "circle-info",
            ToastTone::Warning => "warning-diamond",
            ToastTone::Danger => "square-alert",
        }
    }

    pub(crate) fn glyph(self) -> &'static str {
        match self {
            ToastTone::Default | ToastTone::Info => "[i]",
            ToastTone::Success => "[OK]",
            ToastTone::Warning => "[~]",
            ToastTone::Danger => "[!]",
        }
    }

    pub(crate) fn text_class(self) -> &'static str {
        match self {
            ToastTone::Default => "text-foreground",
            ToastTone::Success | ToastTone::Warning => "text-accent-foreground",
            ToastTone::Info => "text-muted-foreground",
            ToastTone::Danger => "text-destructive",
        }
    }

    pub(crate) fn classes(self) -> &'static str {
        match self {
            ToastTone::Default => "border-foreground",
            ToastTone::Success => "border-primary",
            ToastTone::Info => "border-foreground",
            ToastTone::Warning => "border-primary",
            ToastTone::Danger => "border-destructive",
        }
    }
}

pub(crate) fn tone_mark(tone: ToastTone) -> AnyElement {
    let class = SharedString::from(tone.text_class());
    if Dialect::current().has_pixel() {
        view()
            .app_class(Some(class))
            .child(pixel_icon_inline(
                tone.icon(),
                PixelIconSize::Sm,
                PixelIconTone::Inherit,
            ))
            .into_element()
    } else {
        text(tone.glyph()).app_class(Some(class)).into_element()
    }
}

/// Where toast hosts sit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ToastPlacement {
    /// Top left.
    TopLeft,
    /// Top center.
    TopCenter,
    /// Top right.
    TopRight,
    /// Bottom left.
    BottomLeft,
    /// Bottom center.
    BottomCenter,
    /// Bottom right.
    #[default]
    BottomRight,
}

impl ToastPlacement {
    pub(crate) fn anchor(self) -> nsh_base::Anchor {
        match self {
            ToastPlacement::TopLeft => nsh_base::Anchor::TopLeft,
            ToastPlacement::TopCenter => nsh_base::Anchor::TopCenter,
            ToastPlacement::TopRight => nsh_base::Anchor::TopRight,
            ToastPlacement::BottomLeft => nsh_base::Anchor::BottomLeft,
            ToastPlacement::BottomCenter => nsh_base::Anchor::BottomCenter,
            ToastPlacement::BottomRight => nsh_base::Anchor::BottomRight,
        }
    }

    pub(crate) fn classes(self) -> &'static str {
        match self {
            ToastPlacement::TopLeft => "top-4 left-4",
            ToastPlacement::TopCenter => "top-4 left-1/2 -translate-x-1/2",
            ToastPlacement::TopRight => "top-4 right-4",
            ToastPlacement::BottomLeft => "bottom-4 left-4",
            ToastPlacement::BottomCenter => "bottom-4 left-1/2 -translate-x-1/2",
            ToastPlacement::BottomRight => "bottom-4 right-4",
        }
    }

    pub(crate) fn is_top(self) -> bool {
        matches!(
            self,
            ToastPlacement::TopLeft | ToastPlacement::TopCenter | ToastPlacement::TopRight
        )
    }
}

/// Props for [`Toast`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToastProps {
    /// The title line.
    pub title: Prop<Option<SharedString>>,
    /// A detailed line.
    pub description: Prop<Option<SharedString>>,
    /// The semantic tone.
    #[prop(default)]
    pub tone: Prop<ToastTone>,
    /// Optional action content.
    pub action: Prop<Option<Slot>>,
    /// Shows the close control.
    #[prop(default = true)]
    pub closable: Prop<bool>,
    /// Milliseconds before a timeout event; `None` leaves timeout handling
    /// to the application.
    pub duration: Prop<Option<u64>>,
    /// Spoken label when the title and description are not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// Events emitted by [`Toast`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToastEvent {
    /// A swipe asked to dismiss it.
    DismissRequest,
    /// The close control was pressed.
    Close,
    /// The optional duration elapsed; remove or update the toast.
    Timeout,
}

/// A controlled ASCII toast surface.
#[component]
pub fn Toast(props: ToastProps, cx: Scope<ToastEvent>) -> impl IntoElement {
    let title = props.title;
    let description = props.description;
    let action = props.action;
    let closable = props.closable;
    let duration = props.duration;
    let hovered = signal(false);
    let focused = signal(false);
    let paused = computed(move || hovered.get() || focused.get());
    let initial_ms = duration.get_untracked().filter(|ms| *ms > 0).unwrap_or(0);
    let remaining = signal(initial_ms);
    let started = stored(None::<Instant>);
    let last_ms = stored(initial_ms);
    let fired = stored(false);
    let toast_ref = element_ref();
    toast_ref.on_focus_in(move || focused.set(true));
    toast_ref.on_focus_out(move || focused.set(false));
    effect(move || {
        let ms = duration.get().filter(|ms| *ms > 0).unwrap_or(0);
        let previous_ms = last_ms.replace(ms);
        if previous_ms != ms {
            untracked(|| {
                remaining.set(ms);
                started.replace(None);
                fired.replace(false);
            });
        }
        if ms == 0 {
            return;
        }
        if paused.get() {
            if let Some(at) = started.get() {
                let elapsed = now().saturating_duration_since(at).as_millis() as u64;
                untracked(|| {
                    remaining.set(remaining.get_untracked().saturating_sub(elapsed));
                    started.replace(None);
                });
            }
            return;
        }
        let left = remaining.get();
        if left == 0 {
            if !fired.get() {
                untracked(|| fired.replace(true));
                cx.emit(ToastEvent::Timeout);
            }
            return;
        }
        if started.get().is_none() {
            untracked(|| started.replace(Some(now())));
        }
        let paused_for_task = paused;
        let task = set_timeout(Duration::from_millis(left), move || {
            if !paused_for_task.get() && !fired.get() {
                untracked(|| fired.replace(true));
                cx.emit(ToastEvent::Timeout);
            }
        });
        cleanup(move || task.cancel());
    });
    nsh_base::toast()
        .element_ref(&toast_ref)
        .transition_status(nsh_base::ToastTransitionStatus::Present)
        .starting_class(Some(SharedString::from(STARTING)))
        .ending_class(Some(SharedString::from(ENDING)))
        .accessibility_label(move || props.accessibility_label.get().or_else(|| title.get()))
        .on_dismiss_request(move || cx.emit(ToastEvent::DismissRequest))
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .app_class(move || Some(cn([TOAST, "transition", props.tone.get().classes()])))
        .child(dynamic(move || tone_mark(props.tone.get())))
        .child(
            view()
                .app_class(Some(SharedString::from(CONTENT)))
                .child(dynamic(move || {
                    title.get().map(|value| {
                        text(value)
                            .app_class(Some(SharedString::from(TITLE)))
                            .into_element()
                    })
                }))
                .child(dynamic(move || {
                    description.get().map(|value| {
                        text(value)
                            .app_class(Some(SharedString::from(DESCRIPTION)))
                            .into_element()
                    })
                }))
                .child(props.children),
        )
        .child(
            view()
                .app_class(Some(SharedString::from(ACTION)))
                .child(action.place(|action| action))
                .child(dynamic(move || {
                    closable.get().then(|| {
                        view()
                            .role(AccessibilityRole::Button)
                            .label("Close notification")
                            .cursor_pointer()
                            .app_class(Some(SharedString::from(CLOSE)))
                            .child(pixel_icon_inline(
                                "close",
                                PixelIconSize::Xs,
                                PixelIconTone::Muted,
                            ))
                            .on_press(move || cx.emit(ToastEvent::Close))
                            .into_element()
                    })
                })),
        )
}

/// Props for [`ToastHost`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToastHostProps {
    /// Corner placement.
    #[prop(default)]
    pub placement: Prop<ToastPlacement>,
    /// The toast children.
    pub children: Prop<Children>,
}

/// Events emitted by [`ToastHost`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToastHostEvent {
    /// The stack expanded or collapsed under the pointer.
    #[args(expanded)]
    ExpandedChange(bool),
    /// Escape or the back button asked to dismiss the stack.
    Cancel,
}

/// Positions a stack of controlled toasts.
#[component]
pub fn ToastHost(props: ToastHostProps, cx: Scope<ToastHostEvent>) -> impl IntoElement {
    let placement = props.placement.get_untracked();
    view()
        .app_class(Some(cn([HOST, placement.classes()])))
        .child(
            nsh_base::toast_stack()
                .placement(placement.anchor())
                .on_expanded_change(move |expanded: &bool| {
                    cx.emit(ToastHostEvent::ExpandedChange(*expanded))
                })
                .on_cancel(move || cx.emit(ToastHostEvent::Cancel))
                .child(props.children),
        )
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Toast>();
    registry.register::<ToastHost>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let tones = [
            ToastTone::Default,
            ToastTone::Success,
            ToastTone::Info,
            ToastTone::Warning,
            ToastTone::Danger,
        ];
        let placements = [
            ToastPlacement::TopLeft,
            ToastPlacement::TopCenter,
            ToastPlacement::TopRight,
            ToastPlacement::BottomLeft,
            ToastPlacement::BottomCenter,
            ToastPlacement::BottomRight,
        ];
        let mut unknown = Vec::new();
        for tone in tones {
            for classes in [
                cn([TOAST, tone.classes(), "transition"]),
                cn([
                    CONTENT,
                    TITLE,
                    DESCRIPTION,
                    ACTION,
                    CLOSE,
                    tone.text_class(),
                ]),
            ] {
                unknown.extend(crate::cn::unknown_classes(classes.as_ref()));
            }
        }
        for placement in placements {
            let classes = cn([HOST, placement.classes()]);
            unknown.extend(crate::cn::unknown_classes(classes.as_ref()));
        }
        unknown.extend(crate::cn::unknown_classes(STARTING));
        unknown.extend(crate::cn::unknown_classes(ENDING));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
