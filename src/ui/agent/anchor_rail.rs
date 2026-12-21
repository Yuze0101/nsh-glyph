//! A narrow transcript anchor rail for long-session navigation.

use std::{rc::Rc, time::Duration};

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;

const ROOT: &str = "absolute inset-y-0 z-10 flex w-3 flex-col items-center justify-center \
    gap-1.5 bg-transparent";
const POSITION_RIGHT: &str = "right-1";
const POSITION_LEFT: &str = "left-1";
const ITEM: &str = "flex h-4 w-3 shrink-0 cursor-pointer items-center justify-center border-0 \
    bg-transparent p-0 font-mono text-[11px] focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const CURRENT: &str = "font-mono text-[11px] font-bold text-accent-foreground";
const DONE: &str = "font-mono text-[11px] text-foreground";
const FAILED: &str = "font-mono text-[11px] font-bold text-destructive";
const CANCELLED: &str = "font-mono text-[11px] text-muted-foreground";
const FLASH: &str = "h-[2px] w-3 bg-primary";
const TOOLTIP: &str = "pointer-events-none absolute top-1/2 w-fit max-w-[220px] \
    -translate-y-1/2 whitespace-nowrap border border-border bg-card px-2 py-1 \
    font-mono text-[11px] text-foreground";
const TOOLTIP_RIGHT: &str = "right-4";
const TOOLTIP_LEFT: &str = "left-4";
const TOOLTIP_LABEL: &str = "font-bold";
const TOOLTIP_META: &str = "ml-1 text-muted-foreground";

/// State of one message anchor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AnchorStatus {
    /// Completed turn.
    #[default]
    Completed,
    /// Failed turn.
    Failed,
    /// Cancelled turn.
    Cancelled,
}

impl AnchorStatus {
    fn glyph(self) -> &'static str {
        match self {
            AnchorStatus::Completed => "○",
            AnchorStatus::Failed => "!",
            AnchorStatus::Cancelled => "/",
        }
    }

    fn spoken(self) -> &'static str {
        match self {
            AnchorStatus::Completed => "completed",
            AnchorStatus::Failed => "failed",
            AnchorStatus::Cancelled => "cancelled",
        }
    }

    fn class(self) -> &'static str {
        match self {
            AnchorStatus::Completed => DONE,
            AnchorStatus::Failed => FAILED,
            AnchorStatus::Cancelled => CANCELLED,
        }
    }
}

/// Edge the rail sits on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AnchorRailPosition {
    /// Left edge.
    Left,
    /// Right edge.
    #[default]
    Right,
}

impl AnchorRailPosition {
    fn edge(self) -> &'static str {
        match self {
            AnchorRailPosition::Left => POSITION_LEFT,
            AnchorRailPosition::Right => POSITION_RIGHT,
        }
    }

    fn tooltip(self) -> &'static str {
        match self {
            AnchorRailPosition::Left => TOOLTIP_LEFT,
            AnchorRailPosition::Right => TOOLTIP_RIGHT,
        }
    }
}

/// One user-message anchor on the rail.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct AnchorItem {
    /// Stable identifier reported by `onJump`.
    pub id: SharedString,
    /// First line of the user message.
    pub label: SharedString,
    /// Turn state.
    #[prop(default)]
    pub status: AnchorStatus,
    /// Marks the current turn.
    #[prop(default)]
    pub current: bool,
}

impl AnchorItem {
    /// A completed anchor.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            status: AnchorStatus::Completed,
            current: false,
        }
    }
}

/// Props for [`AnchorRail`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AnchorRailProps {
    /// Message anchors in transcript order.
    #[prop(default)]
    pub items: Prop<Vec<AnchorItem>>,
    /// Hides the rail for short sessions.
    #[prop(default = 3)]
    pub min_items: Prop<u32>,
    /// Which edge the rail sits on.
    #[prop(default)]
    pub position: Prop<AnchorRailPosition>,
}

/// Events emitted by [`AnchorRail`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AnchorRailEvent {
    /// Jump to the anchor with this id.
    #[args(id)]
    Jump(SharedString),
}

/// A thin absolute rail; hidden in terminals and for sessions under `minItems`.
#[component]
pub fn AnchorRail(props: AnchorRailProps, cx: Scope<AnchorRailEvent>) -> impl IntoElement {
    let active = signal(0usize);
    let hovered = signal(None::<SharedString>);
    let focused = signal(None::<SharedString>);
    let flash = signal(None::<SharedString>);
    let initial_current = props
        .items
        .get_untracked()
        .iter()
        .position(|item| item.current)
        .unwrap_or(0);
    untracked(|| active.set(initial_current));
    effect(move || {
        let items = props.items.get();
        if items.is_empty() {
            untracked(|| active.set(0));
        } else if let Some(current) = items.iter().position(|item| item.current) {
            untracked(|| active.set(current));
        } else if active.get_untracked() >= items.len() {
            untracked(|| active.set(items.len() - 1));
        }
    });
    let jump = Rc::new(move |index: usize| {
        let items = props.items.get_untracked();
        let Some(item) = items.get(index) else {
            return;
        };
        let id = item.id.clone();
        untracked(|| {
            active.set(index);
            flash.set(Some(id.clone()));
        });
        cx.emit(AnchorRailEvent::Jump(id.clone()));
        let flash_signal = flash;
        set_timeout(Duration::from_millis(1200), move || {
            if flash_signal.get_untracked().as_deref() == Some(id.as_str()) {
                untracked(|| flash_signal.set(None));
            }
        });
    });
    let jump_for_keys = jump.clone();
    let hidden = computed(move || {
        !Dialect::current().has_pixel()
            || props.items.get().len() < props.min_items.get().max(1) as usize
    });
    let position = props.position;
    view()
        .role(AccessibilityRole::Navigation)
        .label("Session anchors")
        .focusable(move || !hidden.get())
        .app_class(move || Some(cn([ROOT, position.get().edge()])))
        .style_when(move || hidden.get(), |style| style.hidden())
        .on_key_down(move |event: &KeyEvent| {
            if event.is_composing {
                return;
            }
            let len = props.items.get_untracked().len();
            if len == 0 {
                return;
            }
            let current = active.get_untracked().min(len - 1);
            let next = match event.key.as_str() {
                "[" | "ArrowUp" => Some((current + len - 1) % len),
                "]" | "ArrowDown" => Some((current + 1) % len),
                "Home" => Some(0),
                "End" => Some(len - 1),
                _ => None,
            };
            if let Some(next) = next {
                jump_for_keys(next);
            }
        })
        .child(dynamic(move || {
            let items = props.items.get();
            if items.len() < props.min_items.get().max(1) as usize {
                return None;
            }
            let flash_id = flash.get();
            let active_tip = hovered.get().or_else(|| focused.get());
            let mut column = view().flex_col().items_center().gap_1p5();
            for (index, item) in items.iter().enumerate() {
                let id = item.id.clone();
                let id_hover = id.clone();
                let id_focus = id.clone();
                let id_hover_leave = id.clone();
                let id_focus_leave = id.clone();
                let flashing = flash_id.as_deref() == Some(item.id.as_str());
                let is_current = item.current || active.get() == index;
                let status = item.status;
                let glyph_class = if is_current { CURRENT } else { status.class() };
                let glyph = if is_current { "●" } else { status.glyph() };
                let jump_item = jump.clone();
                let button = view()
                    .role(AccessibilityRole::Button)
                    .label(format!(
                        "{}, {}{}{}",
                        item.label,
                        status.spoken(),
                        if item.current { ", current" } else { "" },
                        if item.current && item.status == AnchorStatus::Failed {
                            ", failed"
                        } else {
                            ""
                        }
                    ))
                    .focusable(true)
                    .app_class(Some(SharedString::from(ITEM)))
                    .on_press(move |_: &()| jump_item(index))
                    .on_mouse_enter(move |_: &MouseEvent| {
                        untracked(|| hovered.set(Some(id_hover.clone())));
                    })
                    .on_mouse_leave(move |_: &MouseEvent| {
                        if hovered.get_untracked().as_deref() == Some(id_hover_leave.as_str()) {
                            untracked(|| hovered.set(None));
                        }
                    })
                    .on_focus(move || {
                        untracked(|| {
                            hovered.set(None);
                            focused.set(Some(id_focus.clone()));
                        });
                    })
                    .on_blur(move || {
                        if focused.get_untracked().as_deref() == Some(id_focus_leave.as_str()) {
                            untracked(|| focused.set(None));
                        }
                    });
                column = column.child(if flashing {
                    button
                        .accessibility_elements_hidden(false)
                        .child(view().app_class(Some(SharedString::from(FLASH))))
                } else {
                    button.child(
                        text(glyph)
                            .accessibility_elements_hidden(true)
                            .app_class(Some(SharedString::from(glyph_class))),
                    )
                });
            }
            if let Some(tip_id) = active_tip
                && let Some(item) = items.iter().find(|item| item.id == tip_id)
            {
                let meta = format!(
                    "{} · {}",
                    item.status.spoken(),
                    if item.current { "current" } else { "jump" }
                );
                column = column.child(
                    view()
                        .accessibility_elements_hidden(true)
                        .app_class(Some(cn([TOOLTIP, position.get().tooltip()])))
                        .child(
                            text(item.label.clone())
                                .app_class(Some(SharedString::from(TOOLTIP_LABEL))),
                        )
                        .child(text(meta).app_class(Some(SharedString::from(TOOLTIP_META)))),
                );
            }
            Some(column.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<AnchorRail>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_have_distinct_marks() {
        assert_eq!(AnchorStatus::Completed.glyph(), "○");
        assert_eq!(AnchorStatus::Failed.glyph(), "!");
        assert_eq!(AnchorStatus::Cancelled.glyph(), "/");
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            ROOT,
            POSITION_RIGHT,
            POSITION_LEFT,
            ITEM,
            CURRENT,
            DONE,
            FAILED,
            CANCELLED,
            FLASH,
            TOOLTIP,
            TOOLTIP_RIGHT,
            TOOLTIP_LEFT,
            TOOLTIP_LABEL,
            TOOLTIP_META,
            "gap-1.5",
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
