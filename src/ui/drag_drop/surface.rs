//! One native drag-and-drop surface on `nsh/core`'s drag primitives: a view
//! is a drag source while it has a `value`, and a drop destination while it
//! listens to `onDrop`.

use nsh_core::JsonValue;
use nsh_core::prelude::*;

use crate::cn::cn;

use super::accepts;

const SOURCE: &str = "flex flex-col";
const DRAGGABLE: &str = "cursor-grab data-dragging:cursor-grabbing \
    data-dragging:border-dashed data-dragging:border-primary \
    data-dragging:bg-secondary data-dragging:text-foreground";
const DISABLED: &str = "bg-muted text-muted-foreground";
const PREVIEW: &str = "flex w-fit flex-row items-center gap-2 border border-primary \
    bg-background px-2 py-1 font-mono text-[13px] font-bold text-foreground";
const PREVIEW_GRIP: &str = "font-mono text-[13px] text-muted-foreground";
const ZONE: &str = "relative flex min-h-24 w-full flex-col items-center justify-center gap-2 \
    border border-dashed p-4 font-mono \
    data-drag-over:border-primary data-drag-over:bg-secondary data-drag-over:text-foreground";
const IDLE: &str = "border-border bg-card text-foreground";
const OVER: &str = "border-primary bg-secondary text-foreground";
const HINT: &str = "font-mono text-[11px] font-bold text-muted-foreground";
const RELEASE: &str = "pointer-events-none absolute right-2 top-2 font-mono text-[11px] \
    font-bold text-accent-foreground";

/// Props for [`DragDrop`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DragDropProps {
    /// The JSON value the drag carries, such as `{ kind: "signal", id: "A" }`.
    /// A null value makes the view inert as a source.
    #[prop(default)]
    pub value: Prop<JsonValue>,
    /// The label of the chip that follows the pointer while dragging.
    /// Defaults to `Dragging`.
    pub preview: Prop<Option<SharedString>>,
    /// Takes only drags whose value is an object with this `kind`; unset
    /// takes every value.
    pub accept: Prop<Option<SharedString>>,
    /// Stops the view from being dragged and refuses drops.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Placeholder shown while a drop zone is empty. Defaults to `Drop here`.
    pub label: Prop<Option<SharedString>>,
    /// Spoken name for a drop zone.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The draggable content, or a drop zone's content.
    pub children: Prop<Children>,
}

/// Events emitted by [`DragDrop`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DragDropEvent {
    /// A drag accepted here was released over the view: the drag's JSON
    /// value and the pointer in it (`x`, `y` in a `width` by `height` box).
    #[args(value, x, y, width, height)]
    Drop(JsonValue, f32, f32, f32, f32),
}

/// A drag source with a `value`, a drop destination with `onDrop`, or both.
#[component]
pub fn DragDrop(props: DragDropProps, cx: Scope<DragDropEvent>) -> impl IntoElement {
    let is_drop = cx.has_listeners();
    let over = signal(false);
    let accept = props.accept;
    let disabled = props.disabled;

    let preview_label = props.preview;
    let preview = view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from(PREVIEW)))
        .child(text("⠿").app_class(Some(SharedString::from(PREVIEW_GRIP))))
        .child(text(move || {
            preview_label
                .get()
                .unwrap_or_else(|| SharedString::from("Dragging"))
        }));

    let disabled_now = disabled.get_untracked();
    let inert = matches!(props.value.get_untracked(), JsonValue::Null);
    let can_drag = !disabled_now && !inert;

    let mut root = view().app_class(move || {
        let disabled = disabled.get();
        if is_drop {
            Some(cn([
                ZONE,
                if disabled {
                    DISABLED
                } else if over.get() {
                    OVER
                } else {
                    IDLE
                },
            ]))
        } else {
            Some(cn([
                SOURCE,
                if can_drag { DRAGGABLE } else { "" },
                if disabled { DISABLED } else { "" },
            ]))
        }
    });
    if is_drop {
        root = root
            .role(AccessibilityRole::Group)
            .optional_label(props.accessibility_label)
            .can_drop(CanDrop::new(move |value: &DragValue| {
                !disabled.get_untracked() && accepts(value, accept.get_untracked().as_deref())
            }))
            .on_drag_enter(move |_: &DragEvent| over.set(true))
            .on_drag_over(move |_: &DragEvent| over.set(true))
            .on_drag_leave(move |_: &DragEvent| over.set(false))
            .on_drop(move |event: &DragEvent| {
                over.set(false);
                if disabled.get_untracked() {
                    return;
                }
                let value = event.value.json().cloned().unwrap_or(JsonValue::Null);
                cx.emit(DragDropEvent::Drop(
                    value,
                    event.position.x.0,
                    event.position.y.0,
                    event.size.width.0,
                    event.size.height.0,
                ));
            });
    }
    if can_drag {
        root = root
            .drag_value(move || DragValue::new(props.value.get()))
            .drag_preview(preview);
    }
    if is_drop {
        root = root.child(when(
            move || props.children.get().is_empty(),
            move || {
                text(move || {
                    let label = props
                        .label
                        .get()
                        .unwrap_or_else(|| SharedString::from("Drop here"));
                    format!("[ {} ]", label)
                })
                .app_class(Some(SharedString::from(HINT)))
            },
        ));
    }
    root.child(props.children).child(dynamic(move || {
        (is_drop && over.get())
            .then(|| text("▼ Release").app_class(Some(SharedString::from(RELEASE))))
    }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<DragDrop>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            super::SOURCE,
            super::DRAGGABLE,
            super::DISABLED,
            super::PREVIEW,
            super::PREVIEW_GRIP,
            super::ZONE,
            super::IDLE,
            super::OVER,
            super::HINT,
            super::RELEASE,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn disabled_and_release_use_readable_tokens() {
        assert!(!super::DISABLED.contains("opacity"));
        assert!(super::DISABLED.contains("text-muted-foreground"));
        assert!(super::RELEASE.contains("text-accent-foreground"));
        assert!(!super::RELEASE.contains("text-primary"));
    }
}
