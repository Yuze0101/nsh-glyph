//! A bounded queue of follow-up messages with take-back, delete and reorder.

use std::{rc::Rc, time::Duration};

use nsh_core::LiveRegion;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::drag_drop::{accepts, drag_payload, payload_id};
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::motion_active;

const QUEUE_KIND: &str = "queue-item";

const ROOT: &str = "flex w-full min-w-0 flex-col bg-card font-mono text-foreground";
const LIST: &str = "flex min-w-0 flex-col";
const EMPTY: &str = "px-3 py-3 font-mono text-[11px] text-muted-foreground";
const ROW: &str = "group flex min-h-7 min-w-0 flex-row items-center gap-2 \
    bg-transparent px-2.5 py-1.5 font-mono text-[13px] \
    hover:bg-accent hover:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    data-dragging:border-dashed data-dragging:border-primary \
    data-dragging:bg-secondary data-dragging:text-foreground";
const ROW_EDITING: &str = "border-l-2 border-l-primary bg-secondary";
const ROW_DRAG_OVER: &str = "border-t-2 border-t-primary";
const ROW_OFF: &str = "bg-muted text-muted-foreground";
const PROMPT: &str = "shrink-0 font-mono text-[13px] font-bold text-muted-foreground";
const STATUS: &str = "shrink-0 font-mono text-[13px] text-muted-foreground";
const STATUS_INSERTED: &str = "text-accent-foreground";
const TEXT: &str =
    "min-w-0 flex-1 cursor-text truncate text-left font-mono text-[13px] text-foreground";
const EDIT_BADGE: &str = "shrink-0 border border-primary px-1 font-mono text-[11px] \
    font-bold text-accent-foreground";
const NOTE: &str = "shrink-0 font-mono text-[11px] font-bold text-accent-foreground";
const INSERTED_NUMBER: &str = "shrink-0 border border-primary px-1 font-mono text-[11px] \
    font-bold tabular-nums text-accent-foreground";
const ACTIONS: &str = "flex shrink-0 flex-row items-center gap-1";
const ACTION: &str = "flex h-6 shrink-0 cursor-pointer items-center justify-center border-0 \
    bg-transparent px-1 font-mono text-[11px] text-muted-foreground \
    hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-transparent disabled:text-muted-foreground";
const FOOTER: &str = "flex min-w-0 flex-row flex-wrap items-center justify-between gap-2 \
    px-2.5 py-1.5 font-mono text-[11px] text-muted-foreground";
const FOOTER_NOTE: &str = "min-w-0 truncate";
const TOGGLE: &str = "cursor-pointer border-0 bg-transparent p-0 font-mono text-[11px] \
    font-bold text-foreground hover:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const DRAG_PREVIEW: &str = "flex w-fit flex-row items-center gap-2 border border-primary \
    bg-background px-2 py-1 font-mono text-[13px] font-bold text-foreground";
const DRAG_MARK: &str = "font-mono text-[11px] text-muted-foreground";

const DEFAULT_MAX_VISIBLE: u32 = 2;

/// One queued follow-up message.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct QueueItem {
    /// Stable identifier for events and reordering.
    pub id: SharedString,
    /// Message text returned to the composer on take-back.
    pub text: SharedString,
}

impl QueueItem {
    /// A queued message with a stable ID.
    pub fn new(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
        }
    }
}

/// Props for [`QueueList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QueueListProps {
    /// Pending follow-up messages in queue order.
    #[prop(default)]
    pub items: Prop<Vec<QueueItem>>,
    /// The message currently being edited.
    pub editing: Prop<Option<SharedString>>,
    /// A message just inserted into the active turn.
    pub inserted: Prop<Option<SharedString>>,
    /// Messages inserted into the active turn, in insertion order.
    #[prop(default)]
    pub inserted_ids: Prop<Vec<SharedString>>,
    /// Controlled collapsed state.
    pub collapsed: Prop<Option<bool>>,
    /// Starts collapsed when uncontrolled.
    #[prop(default)]
    pub default_collapsed: Prop<bool>,
    /// Rows kept visible while collapsed.
    #[prop(default = DEFAULT_MAX_VISIBLE)]
    pub max_visible: Prop<u32>,
    /// Blocks edit, take-back, delete, reorder and expand controls.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Empty-state copy.
    pub empty_label: Prop<Option<SharedString>>,
    /// Take-back action copy.
    pub take_back_label: Prop<Option<SharedString>>,
    /// Delete action copy.
    pub delete_label: Prop<Option<SharedString>>,
    /// Footer status copy.
    pub footer_label: Prop<Option<SharedString>>,
    /// Confirmation shown briefly after a correction is inserted.
    pub inserted_label: Prop<Option<SharedString>>,
    /// Action label for taking back an inserted correction.
    pub withdraw_label: Prop<Option<SharedString>>,
    /// Spoken name for the queue.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`QueueList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QueueListEvent {
    /// A row was taken back into the composer.
    #[args(id, text)]
    TakeBack(SharedString, SharedString),
    /// A row was deleted without a confirmation step.
    #[args(id)]
    Remove(SharedString),
    /// The rows now have this order, from drag or keyboard reordering.
    #[args(order)]
    Reorder(Vec<SharedString>),
    /// The user asked to edit a row.
    #[args(id)]
    Edit(SharedString),
    /// Collapsed state changed.
    #[args(collapsed)]
    CollapseChange(bool),
    /// The user asked to withdraw an inserted correction.
    #[args(id)]
    Withdraw(SharedString),
}

fn reordered(ids: &[SharedString], from: usize, to: usize) -> Vec<SharedString> {
    let mut order = ids.to_vec();
    if from >= order.len() || to >= order.len() || from == to {
        return order;
    }
    let moved = order.remove(from);
    order.insert(to, moved);
    order
}

/// A follow-up queue with take-back, delete, collapse and order controls.
#[component]
pub fn QueueList(props: QueueListProps, cx: Scope<QueueListEvent>) -> impl IntoElement {
    let own_collapsed = signal(props.default_collapsed.get_untracked());
    let collapsed = computed(move || props.collapsed.get().unwrap_or_else(|| own_collapsed.get()));
    let drag_target = signal(None::<SharedString>);
    let initial_inserted = if !motion_active(true) {
        Vec::new()
    } else {
        let mut ids = Vec::new();
        if let Some(id) = props.inserted.get_untracked() {
            ids.push(id);
        }
        for id in props.inserted_ids.get_untracked() {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    };
    let shown_inserted = signal(initial_inserted);
    let requested_inserted = computed(move || {
        let mut ids = Vec::new();
        if let Some(id) = props.inserted.get() {
            ids.push(id);
        }
        for id in props.inserted_ids.get() {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    });

    effect(move || {
        let ids = requested_inserted.get();
        if ids.is_empty() || !motion_active(true) {
            untracked(|| shown_inserted.set(Vec::new()));
            return;
        }
        untracked(|| shown_inserted.set(ids.clone()));
        let task = set_timeout(Duration::from_millis(2000), move || {
            let mut current = shown_inserted.get_untracked();
            current.retain(|id| !ids.contains(id));
            untracked(|| shown_inserted.set(current));
        });
        cleanup(move || task.cancel());
    });

    let limit = computed(move || props.max_visible.get().max(1) as usize);
    let visible = computed(move || {
        let items = props.items.get();
        let hidden = collapsed.get();
        let take = limit.get();
        items
            .into_iter()
            .enumerate()
            .take_while(|(index, _)| !hidden || *index < take)
            .collect()
    });

    view()
        .role(AccessibilityRole::List)
        .optional_label(props.accessibility_label)
        .app_class(Some(SharedString::from(ROOT)))
        .child(dynamic(move || {
            let items = props.items.get();
            if items.is_empty() {
                let empty = props
                    .empty_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("No queued messages"));
                return Some(
                    text(format!(":: {empty}"))
                        .app_class(Some(SharedString::from(EMPTY)))
                        .into_element(),
                );
            }
            None
        }))
        .child(view().app_class(Some(SharedString::from(LIST))).child(each(
            visible,
            |item| item.1.id.clone(),
            move |entry, _| {
                let index = entry.with(|entry| entry.0);
                let item = entry.with(|entry| entry.1.clone());
                let id = item.id.clone();
                let id_for_text = id.clone();
                let id_for_remove = id.clone();
                let id_for_take = id.clone();
                let id_for_key = id.clone();
                let id_for_hover = id.clone();
                let id_for_over = id.clone();
                let id_for_leave = id.clone();
                let id_for_position = id.clone();
                let position: Rc<dyn Fn() -> usize> = Rc::new(move || {
                    props
                        .items
                        .get()
                        .iter()
                        .position(|item| item.id == id_for_position)
                        .unwrap_or(index)
                });
                let text_value = item.text.clone();
                let editing = props.editing.get().as_deref() == Some(item.id.as_str());
                let inserted_index = shown_inserted
                    .get()
                    .iter()
                    .position(|id| id.as_str() == item.id.as_str());
                let inserted = inserted_index.is_some();
                let dragging_over = drag_target.get().as_deref() == Some(item.id.as_str());
                let disabled = props.disabled.get() || props.editing.get().is_some();
                let preview = view()
                    .accessibility_elements_hidden(true)
                    .app_class(Some(SharedString::from(DRAG_PREVIEW)))
                    .child(text("⠿").app_class(Some(SharedString::from(DRAG_MARK))))
                    .child(text(item.text.clone()));

                let position_for_reorder = position.clone();
                let reorder_to = move |to: usize| {
                    let current = props.items.get_untracked();
                    let ids: Vec<SharedString> =
                        current.iter().map(|item| item.id.clone()).collect();
                    let from = position_for_reorder();
                    if to >= ids.len() || from >= ids.len() || to == from {
                        return;
                    }
                    let order = reordered(&ids, from, to);
                    if order != ids {
                        cx.emit(QueueListEvent::Reorder(order));
                    }
                };
                let position_for_row = position.clone();
                let position_for_drop = position.clone();
                let mut row = view()
                    .role(AccessibilityRole::Group)
                    .label(move || {
                        SharedString::from(format!("Queued message {}", position_for_row() + 1))
                    })
                    .app_class(move || {
                        Some(cn([
                            ROW,
                            if editing { ROW_EDITING } else { "" },
                            if dragging_over { ROW_DRAG_OVER } else { "" },
                            if disabled { ROW_OFF } else { "" },
                            if inserted { "flex-wrap" } else { "" },
                        ]))
                    })
                    .focusable(move || !disabled)
                    .on_key_down({
                        let position = position.clone();
                        move |event: &KeyEvent| {
                            if event.is_composing || event.repeat {
                                return;
                            }
                            let current = position();
                            if event.modifiers.alt
                                && !event.modifiers.ctrl
                                && !event.modifiers.cmd
                                && event.key.as_str() == "ArrowUp"
                            {
                                reorder_to(current.saturating_sub(1));
                            } else if event.modifiers.alt
                                && !event.modifiers.ctrl
                                && !event.modifiers.cmd
                                && event.key.as_str() == "ArrowDown"
                            {
                                reorder_to(current + 1);
                            } else if (event.key.as_str() == "Delete"
                                || event.key.as_str() == "Backspace")
                                && !untracked(|| props.disabled.get())
                                && untracked(|| props.editing.get()).is_none()
                            {
                                cx.emit(QueueListEvent::Remove(id_for_key.clone()));
                            }
                        }
                    })
                    .can_drop(CanDrop::new(move |value: &DragValue| {
                        if untracked(|| props.disabled.get())
                            || untracked(|| props.editing.get()).is_some()
                            || !accepts(value, Some(QUEUE_KIND))
                        {
                            return false;
                        }
                        let Some(dragged) = payload_id(value) else {
                            return false;
                        };
                        dragged != untracked(|| item.id.clone())
                            && props
                                .items
                                .get_untracked()
                                .iter()
                                .any(|value| value.id == dragged)
                    }))
                    .on_drag_enter(move |_: &DragEvent| {
                        drag_target.set(Some(id_for_hover.clone()));
                    })
                    .on_drag_over(move |_: &DragEvent| {
                        drag_target.set(Some(id_for_over.clone()));
                    })
                    .on_drag_leave(move |_: &DragEvent| {
                        if drag_target.get_untracked().as_deref() == Some(id_for_leave.as_str()) {
                            drag_target.set(None);
                        }
                    })
                    .on_drop(move |event: &DragEvent| {
                        untracked(|| drag_target.set(None));
                        if untracked(|| props.disabled.get())
                            || untracked(|| props.editing.get()).is_some()
                        {
                            return;
                        }
                        let Some(dragged) = payload_id(&event.value) else {
                            return;
                        };
                        let current = props.items.get_untracked();
                        let Some(from) = current.iter().position(|value| value.id == dragged)
                        else {
                            return;
                        };
                        let target = position_for_drop();
                        let before = event.position.y.0 < event.size.height.0 / 2.0;
                        let mut to = if before { target } else { target + 1 };
                        if to > from {
                            to -= 1;
                        }
                        to = to.min(current.len().saturating_sub(1));
                        let ids: Vec<SharedString> =
                            current.iter().map(|value| value.id.clone()).collect();
                        let order = reordered(&ids, from, to);
                        if order != ids {
                            cx.emit(QueueListEvent::Reorder(order));
                        }
                    });
                if Dialect::current().has_pointer() {
                    row = row
                        .drag_value(move || DragValue::new(drag_payload(QUEUE_KIND, id.as_str())))
                        .drag_preview(preview);
                }
                row = row
                    .child(text(">").app_class(Some(SharedString::from(PROMPT))))
                    .child(dynamic(move || {
                        inserted_index.map(|index| {
                            text(format!("{}", index + 1))
                                .app_class(Some(SharedString::from(INSERTED_NUMBER)))
                                .into_element()
                        })
                    }))
                    .child(
                        view()
                            .accessibility_elements_hidden(true)
                            .app_class(move || {
                                Some(SharedString::from(if inserted {
                                    STATUS_INSERTED
                                } else {
                                    STATUS
                                }))
                            })
                            .child(text(if inserted { "●" } else { "○" })),
                    )
                    .child({
                        let position_for_edit = position.clone();
                        view()
                            .role(AccessibilityRole::Button)
                            .label(move || {
                                SharedString::from(format!(
                                    "Edit queued message {}",
                                    position_for_edit() + 1
                                ))
                            })
                            .focusable(!disabled)
                            .app_class(Some(SharedString::from(TEXT)))
                            .on_press(move |_: &()| {
                                if !untracked(|| props.disabled.get()) {
                                    cx.emit(QueueListEvent::Edit(id_for_text.clone()));
                                }
                            })
                            .child(text(text_value.clone()))
                    });
                if inserted {
                    let label = props
                        .inserted_label
                        .get()
                        .unwrap_or_else(|| SharedString::from("Inserted in this turn"));
                    row = row.child(
                        text(format!("● {label}"))
                            .accessibility_live_region(|| LiveRegion::Polite)
                            .label(move || {
                                SharedString::from(format!("{label} — inserted in this turn"))
                            })
                            .app_class(Some(SharedString::from(NOTE))),
                    );
                }
                if editing {
                    row = row.child(text("[EDIT]").app_class(Some(SharedString::from(EDIT_BADGE))));
                }
                let take_label = props
                    .take_back_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("↑ Take back"));
                let delete_label = props
                    .delete_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("× Delete"));
                let take_label_text = take_label.clone();
                let delete_label_text = delete_label.clone();
                let withdraw_label = props
                    .withdraw_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Withdraw"));
                let withdraw_id = id_for_remove.clone();
                row.child(
                    view()
                        .app_class(Some(SharedString::from(ACTIONS)))
                        .child(dynamic(move || {
                            let index = inserted_index?;
                            let label = withdraw_label.clone();
                            let id_for_press = withdraw_id.clone();
                            Some(
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label(format!("{} inserted correction {}", label, index + 1))
                                    .disabled(disabled)
                                    .focusable(!disabled)
                                    .app_class(Some(SharedString::from(ACTION)))
                                    .on_press(move |_: &()| {
                                        if !untracked(|| props.disabled.get())
                                            && untracked(|| props.editing.get()).is_none()
                                        {
                                            cx.emit(QueueListEvent::Withdraw(id_for_press.clone()));
                                        }
                                    })
                                    .child(text(label))
                                    .into_element(),
                            )
                        }))
                        .child({
                            let position_for_take = position.clone();
                            let take_label = take_label.clone();
                            view()
                                .role(AccessibilityRole::Button)
                                .label(move || {
                                    SharedString::from(format!(
                                        "{} queued message {}",
                                        take_label,
                                        position_for_take() + 1
                                    ))
                                })
                                .disabled(disabled)
                                .focusable(!disabled)
                                .app_class(Some(SharedString::from(ACTION)))
                                .on_press(move |_: &()| {
                                    if !untracked(|| props.disabled.get())
                                        && untracked(|| props.editing.get()).is_none()
                                    {
                                        cx.emit(QueueListEvent::TakeBack(
                                            id_for_take.clone(),
                                            text_value.clone(),
                                        ));
                                    }
                                })
                                .child(text(take_label_text))
                        })
                        .child({
                            let position_for_delete = position.clone();
                            let delete_label = delete_label.clone();
                            view()
                                .role(AccessibilityRole::Button)
                                .label(move || {
                                    SharedString::from(format!(
                                        "{} queued message {}",
                                        delete_label,
                                        position_for_delete() + 1
                                    ))
                                })
                                .disabled(disabled)
                                .focusable(!disabled)
                                .app_class(Some(SharedString::from(ACTION)))
                                .on_press(move |_: &()| {
                                    if !untracked(|| props.disabled.get())
                                        && untracked(|| props.editing.get()).is_none()
                                    {
                                        cx.emit(QueueListEvent::Remove(id_for_remove.clone()));
                                    }
                                })
                                .child(text(delete_label_text))
                        }),
                )
            },
        )))
        .child(dynamic(move || {
            let items = props.items.get();
            if items.is_empty() {
                return None;
            }
            let hidden = collapsed.get();
            let take = limit.get();
            let extra = items.len().saturating_sub(take);
            let disabled = props.disabled.get();
            let footer_label = props
                .footer_label
                .get()
                .unwrap_or_else(|| SharedString::from("Sends after this turn"));
            let mut footer = view().app_class(Some(SharedString::from(FOOTER))).child(
                text(format!(":: {footer_label}")).app_class(Some(SharedString::from(FOOTER_NOTE))),
            );
            if extra > 0 {
                let toggle_label = if hidden {
                    format!("{extra} more · expand")
                } else {
                    format!("Collapse · show {take}")
                };
                footer = footer.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(toggle_label.clone())
                        .disabled(disabled)
                        .focusable(!disabled)
                        .accessibility_state(move || AccessibilityState {
                            expanded: Some(!collapsed.get()),
                            ..AccessibilityState::default()
                        })
                        .app_class(Some(SharedString::from(TOGGLE)))
                        .on_press(move |_: &()| {
                            if untracked(|| props.disabled.get()) {
                                return;
                            }
                            let next = !collapsed.get_untracked();
                            if props.collapsed.get_untracked().is_none() {
                                untracked(|| own_collapsed.set(next));
                            }
                            cx.emit(QueueListEvent::CollapseChange(next));
                        })
                        .child(text(toggle_label)),
                );
            }
            Some(footer.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<QueueList>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reordering_preserves_the_other_rows() {
        let ids: Vec<SharedString> = ["a", "b", "c"]
            .into_iter()
            .map(SharedString::from)
            .collect();
        let order = reordered(&ids, 0, 2);
        assert_eq!(
            order.iter().map(AsRef::as_ref).collect::<Vec<_>>(),
            ["b", "c", "a"]
        );
    }

    #[test]
    fn invalid_reorder_is_identity() {
        let ids: Vec<SharedString> = ["a", "b"].into_iter().map(SharedString::from).collect();
        assert_eq!(reordered(&ids, 1, 1), ids);
        assert_eq!(reordered(&ids, 9, 0), ids);
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            LIST,
            EMPTY,
            ROW,
            ROW_EDITING,
            ROW_DRAG_OVER,
            ROW_OFF,
            PROMPT,
            STATUS,
            STATUS_INSERTED,
            TEXT,
            EDIT_BADGE,
            NOTE,
            INSERTED_NUMBER,
            ACTIONS,
            ACTION,
            FOOTER,
            FOOTER_NOTE,
            TOGGLE,
            DRAG_PREVIEW,
            DRAG_MARK,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
