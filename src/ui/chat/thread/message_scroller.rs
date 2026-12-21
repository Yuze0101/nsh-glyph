//! A native scroll transcript with follow state, jump-to-end and an imperative ref.

use std::rc::Rc;
use std::time::Duration;

use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "relative flex h-full min-h-0 w-full flex-col";
const VIEWPORT: &str = "min-h-0 flex-1";
const CONTENT_WRAP: &str = "relative flex w-full flex-col gap-3 p-3";
const CONTENT: &str = "flex w-full flex-col gap-3";
const JUMP: &str = "mt-2 self-end border border-border bg-card px-2 py-1 \
    font-mono text-[11px] font-bold text-foreground \
    hover:border-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const JUMP_ROW: &str = "flex flex-row items-center gap-1";
const JUMP_COUNT: &str =
    "shrink-0 font-mono text-[11px] font-bold tabular-nums text-accent-foreground";
const FLASH: &str = "pointer-events-none absolute bottom-0 left-0 right-0 h-[2px] bg-primary";

/// Props for [`MessageScroller`] and its parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MessageScrollerProps {
    /// Spoken label for the transcript.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Shows the jump-to-end control when the transcript is not following.
    #[prop(default = true)]
    pub show_scroll_to_bottom: Prop<bool>,
    /// Controlled following state; omitted, the scroller owns it.
    pub follow: Prop<Option<bool>>,
    /// How close to the end, in points, resumes following.
    #[prop(default = 32.0)]
    pub threshold: Prop<f32>,
    /// Scrolls to the end once the transcript first lays out.
    #[prop(default = true)]
    pub initial_scroll_at_end: Prop<bool>,
    /// Visible and spoken label of the default jump control.
    pub scroll_to_bottom_label: Prop<Option<SharedString>>,
    /// Custom content for the jump control, rendered inside the named button.
    pub render_jump: Prop<Option<Renderer<SharedString>>>,
    /// Optional unread count shown on the jump control while not following.
    #[prop(default)]
    pub new_message_count: Prop<u32>,
    /// Briefly highlights the latest edge after jumping back to the end.
    #[prop(default)]
    pub highlight_latest: Prop<bool>,
    /// Message rows.
    pub children: Prop<Children>,
}

/// Events emitted by [`MessageScroller`] and [`MessageScrollerProvider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageScrollerEvent {
    /// Following started or paused.
    #[args(follow)]
    FollowChange(bool),
}

/// The methods of a transcript ref.
pub struct MessageScrollerApi {
    controller: ScrollerController,
}

#[methods]
impl MessageScrollerApi {
    /// Scrolls to the newest content and resumes following.
    pub fn scroll_to_end(&self, animated: Option<bool>) {
        self.controller.scroll_to_end(animated.unwrap_or(false));
    }

    /// Whether new content is followed to the end.
    pub fn following(&self) -> bool {
        self.controller.following()
    }
}

#[derive(Clone)]
struct ScrollerController {
    follow: Prop<Option<bool>>,
    own_follow: Signal<bool>,
    threshold: Prop<f32>,
    highlight_latest: Prop<bool>,
    flash: Signal<u32>,
    scroller: ElementRef,
    changed: Rc<dyn Fn(bool)>,
}

impl ScrollerController {
    fn new(
        follow: Prop<Option<bool>>,
        initial_scroll_at_end: Prop<bool>,
        threshold: Prop<f32>,
        highlight_latest: Prop<bool>,
        changed: impl Fn(bool) + 'static,
    ) -> Self {
        let initial = follow
            .get_untracked()
            .unwrap_or_else(|| initial_scroll_at_end.get_untracked());
        Self {
            follow,
            own_follow: signal(initial),
            threshold,
            highlight_latest,
            flash: signal(0),
            scroller: element_ref(),
            changed: Rc::new(changed),
        }
    }

    fn provide(self) -> Self {
        provide_context(self.clone());
        self
    }

    fn following(&self) -> bool {
        self.follow.get().unwrap_or_else(|| self.own_follow.get())
    }

    fn set_following(&self, next: bool) {
        if self.following() == next {
            return;
        }
        if self.follow.get_untracked().is_none() {
            untracked(|| self.own_follow.set(next));
        }
        (self.changed)(next);
    }

    fn scroll_to_end(&self, animated: bool) {
        self.scroller.scroll_to_end(animated);
        self.set_following(true);
    }

    fn flash_latest(&self) {
        if !self.highlight_latest.get_untracked() {
            return;
        }
        let next = self.flash.get_untracked().wrapping_add(1).max(1);
        untracked(|| self.flash.set(next));
        let flash = self.flash;
        set_timeout(Duration::from_millis(1200), move || {
            if flash.get_untracked() == next {
                untracked(|| flash.set(0));
            }
        });
    }

    fn threshold(&self) -> f32 {
        self.threshold.get_untracked().max(0.0)
    }
}

fn default_label(props: &MessageScrollerProps) -> SharedString {
    props
        .scroll_to_bottom_label
        .get()
        .unwrap_or_else(|| SharedString::from("Jump to latest"))
}

fn jump_control(
    props: MessageScrollerProps,
    controller: ScrollerController,
    overflowing: Signal<bool>,
) -> AnyElement {
    dynamic(move || {
        if !props.show_scroll_to_bottom.get() || controller.following() || !overflowing.get() {
            return None;
        }
        let label = default_label(&props);
        let count = props.new_message_count.get();
        let press = controller.clone();
        let content = if let Some(render) = props.render_jump.get() {
            render.render(label.clone(), label.clone()).into_element()
        } else {
            let mut row = view().app_class(Some(SharedString::from(JUMP_ROW)));
            if Dialect::current().has_pixel() {
                row = row.child(pixel_icon_inline(
                    "arrow-down",
                    PixelIconSize::Xs,
                    PixelIconTone::Inherit,
                ));
            } else {
                row = row.child(text("↓").accessibility_elements_hidden(true));
            }
            let mut row = row.child(text(label.clone()));
            if count > 0 {
                row = row.child(
                    text(format!("· {count} new")).app_class(Some(SharedString::from(JUMP_COUNT))),
                );
            }
            row.into_element()
        };
        let spoken = if count > 0 {
            SharedString::from(format!("{label}, {count} new messages"))
        } else {
            label.clone()
        };
        Some(
            view()
                .role(AccessibilityRole::Button)
                .label(spoken)
                .cursor_pointer()
                .app_class(Some(SharedString::from(JUMP)))
                .on_press(move || {
                    press.scroll_to_end(true);
                    press.flash_latest();
                })
                .child(content)
                .into_element(),
        )
    })
    .into_element()
}

fn viewport(
    props: MessageScrollerProps,
    controller: ScrollerController,
    overflowing: Signal<bool>,
) -> Scroll {
    let last_content_height = signal(-1.0_f32);
    let content_height = signal(0.0_f32);
    let viewport_height = signal(0.0_f32);
    let update_overflow = move || {
        let overflow =
            untracked(|| content_height.get_untracked() > viewport_height.get_untracked() + 0.5);
        untracked(|| overflowing.set(overflow));
    };
    let scroll_controller = controller.clone();
    let content_controller = scroll_controller.clone();
    let follow_controller = controller.clone();
    let end_controller = controller.clone();
    let flash_controller = controller.clone();
    let scroll_label = props.accessibility_label;
    scroll()
        .element_ref(&controller.scroller)
        .focusable(true)
        .app_class(Some(SharedString::from(VIEWPORT)))
        .label(move || scroll_label.get().unwrap_or_default())
        .on_layout(move |bounds: &Bounds<Points>| {
            let height = bounds.size.height.0;
            if (viewport_height.get_untracked() - height).abs() > 0.5 {
                untracked(|| viewport_height.set(height));
                update_overflow();
                if scroll_controller.following() && height > 0.0 {
                    scroll_controller.scroll_to_end(false);
                }
            }
        })
        .on_scroll(move |event: &ScrollEvent| {
            let distance =
                (event.content_size.height.0 - (event.offset.y.0 + event.size.height.0)).max(0.0);
            let at_end = distance <= follow_controller.threshold() + 0.5;
            follow_controller.set_following(at_end);
        })
        .on_key_down(move |event: &KeyEvent| {
            if !event.is_composing && event.key.as_str() == "End" {
                end_controller.scroll_to_end(false);
            }
        })
        .child(
            view()
                .app_class(Some(SharedString::from(CONTENT_WRAP)))
                .on_layout(move |bounds: &Bounds<Points>| {
                    let height = bounds.size.height.0;
                    if (last_content_height.get_untracked() - height).abs() <= 0.5 {
                        return;
                    }
                    untracked(|| {
                        last_content_height.set(height);
                        content_height.set(height);
                    });
                    update_overflow();
                    if height > 0.0 && content_controller.following() {
                        content_controller.scroll_to_end(false);
                    }
                })
                .child(props.children)
                .child(when(
                    move || flash_controller.flash.get() > 0,
                    move || {
                        view()
                            .accessibility_elements_hidden(true)
                            .app_class(Some(SharedString::from(FLASH)))
                    },
                )),
        )
}

/// A scrollable transcript that follows new content until the user scrolls up.
#[component(methods = MessageScrollerApi)]
pub fn MessageScroller(
    props: MessageScrollerProps,
    cx: Scope<MessageScrollerEvent>,
) -> impl IntoElement {
    let controller = ScrollerController::new(
        props.follow,
        props.initial_scroll_at_end,
        props.threshold,
        props.highlight_latest,
        move |follow| cx.emit(MessageScrollerEvent::FollowChange(follow)),
    )
    .provide();
    cx.methods(MessageScrollerApi {
        controller: controller.clone(),
    });
    let overflowing = signal(false);
    view()
        .app_class(Some(SharedString::from(ROOT)))
        .child(viewport(props.clone(), controller.clone(), overflowing))
        .child(jump_control(props, controller, overflowing))
}

/// A grouping wrapper that owns shared transcript state for custom parts.
#[component(methods = MessageScrollerApi)]
pub fn MessageScrollerProvider(
    props: MessageScrollerProps,
    cx: Scope<MessageScrollerEvent>,
) -> impl IntoElement {
    let controller = ScrollerController::new(
        props.follow,
        props.initial_scroll_at_end,
        props.threshold,
        props.highlight_latest,
        move |follow| cx.emit(MessageScrollerEvent::FollowChange(follow)),
    )
    .provide();
    cx.methods(MessageScrollerApi { controller });
    view()
        .app_class(Some(SharedString::from(ROOT)))
        .child(props.children)
}

/// The native scrolling viewport of a transcript.
#[component]
pub fn MessageScrollerViewport(
    props: MessageScrollerProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let controller = use_context::<ScrollerController>().unwrap_or_else(|| {
        ScrollerController::new(
            props.follow,
            props.initial_scroll_at_end,
            props.threshold,
            props.highlight_latest,
            |_| {},
        )
        .provide()
    });
    let overflowing = signal(false);
    viewport(props, controller, overflowing)
}

/// The content track inside a transcript viewport.
#[component]
pub fn MessageScrollerContent(
    props: MessageScrollerProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(CONTENT)))
        .child(props.children)
}

/// One item in a custom transcript composition.
#[component]
pub fn MessageScrollerItem(props: MessageScrollerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view().child(props.children)
}

/// A custom jump control that scrolls the transcript to its end.
#[component]
pub fn MessageScrollerButton(props: MessageScrollerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let controller = use_context::<ScrollerController>();
    let label = props.scroll_to_bottom_label;
    let children = props.children;
    let count = props.new_message_count;
    view()
        .role(AccessibilityRole::Button)
        .cursor_pointer()
        .optional_label(move || {
            let text = label.get().or_else(|| {
                if children.get().is_empty() {
                    Some(SharedString::from("Jump to latest"))
                } else {
                    None
                }
            })?;
            if children.get().is_empty() && count.get() > 0 {
                Some(SharedString::from(format!(
                    "{text}, {} new messages",
                    count.get()
                )))
            } else {
                Some(text)
            }
        })
        .app_class(Some(SharedString::from(JUMP)))
        .on_press(move || {
            if let Some(controller) = &controller {
                controller.scroll_to_end(true);
                controller.flash_latest();
            }
        })
        .child(children)
        .child(dynamic(move || {
            if children.get().is_empty() {
                label.get().map(|value| {
                    let mut row = view()
                        .app_class(Some(SharedString::from(JUMP_ROW)))
                        .child(text(value));
                    let count = count.get();
                    if count > 0 {
                        row = row.child(
                            text(format!("· {count} new"))
                                .app_class(Some(SharedString::from(JUMP_COUNT))),
                        );
                    }
                    row.into_element()
                })
            } else {
                None
            }
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<MessageScroller>();
    registry.register::<MessageScrollerProvider>();
    registry.register::<MessageScrollerViewport>();
    registry.register::<MessageScrollerContent>();
    registry.register::<MessageScrollerItem>();
    registry.register::<MessageScrollerButton>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!(
            "{} {} {} {} {} {} {} {}",
            super::ROOT,
            super::VIEWPORT,
            super::CONTENT_WRAP,
            super::CONTENT,
            super::JUMP,
            super::JUMP_ROW,
            super::JUMP_COUNT,
            super::FLASH,
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
